use crate::db::Database;
use crate::behavior::{BotBehavior, BoxFuture};
use crate::behaviors::default::DefaultBehavior;
use crate::behaviors::echo::EchoBot;
use crate::behaviors::counter::CounterBot;
use crate::behaviors::nobot::NoBot;
use teloxide::prelude::*;
use teloxide::types::{InlineKeyboardButton, InlineKeyboardMarkup, MessageId};
use std::sync::{Arc, Mutex};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use anyhow::Result;

pub struct AppState {
    pub db: Arc<Mutex<Database>>,
    pub listening_for_owner: bool,
}

pub struct BotManager {
    state: Arc<Mutex<AppState>>,
    bot_handle: Arc<Mutex<Option<tokio::task::JoinHandle<()>>>>,
    behaviors: Arc<HashMap<String, Box<dyn BotBehavior>>>,
}

impl BotManager {
    pub fn new<P: AsRef<Path>>(db_path: P) -> Result<Self> {
        let db = Arc::new(Mutex::new(Database::new(db_path)?));
        let state = Arc::new(Mutex::new(AppState {
            db,
            listening_for_owner: false,
        }));
        
        let mut behaviors: HashMap<String, Box<dyn BotBehavior>> = HashMap::new();
        let default = DefaultBehavior;
        behaviors.insert(default.name(), Box::new(default));
        let echo = EchoBot;
        behaviors.insert(echo.name(), Box::new(echo));
        let counter = CounterBot;
        behaviors.insert(counter.name(), Box::new(counter));
        let nobot = NoBot;
        behaviors.insert(nobot.name(), Box::new(nobot));

        Ok(Self {
            state,
            bot_handle: Arc::new(Mutex::new(None)),
            behaviors: Arc::new(behaviors),
        })
    }

    pub fn set_token(&self, token: &str) -> Result<()> {
        let state = self.state.lock().unwrap();
        let db = state.db.lock().unwrap();
        db.set_setting("bot_token", token)?;
        Ok(())
    }

    pub fn start(&self) -> Result<()> {
        let token = {
            let state = self.state.lock().unwrap();
            let db = state.db.lock().unwrap();
            db.get_setting("bot_token")?
        };

        if let Some(token) = token {
            let bot = Bot::new(token);
            let state_clone = self.state.clone();
            let behaviors_clone = self.behaviors.clone();

            let handle = tokio::spawn(async move {
                log::info!("Bot started");
                
                let state_for_msg = state_clone.clone();
                let behaviors_for_msg = behaviors_clone.clone();
                
                let state_for_cb = state_clone.clone();
                let behaviors_for_cb = behaviors_clone.clone();

                let handler = dptree::entry()
                    .branch(Update::filter_message().endpoint(move |bot: Bot, msg: Message| {
                        let state = state_for_msg.clone();
                        let behaviors = behaviors_for_msg.clone();
                        async move {
                            // 1. Check owner listening
                            let should_add_owner = {
                                let state_guard = state.lock().unwrap();
                                state_guard.listening_for_owner
                            };

                            if should_add_owner {
                                if let Some(user) = msg.from() {
                                    {
                                        let mut state_guard = state.lock().unwrap();
                                        {
                                            let db = state_guard.db.lock().unwrap();
                                            db.add_owner(user.id.0 as i64)?;
                                        }
                                        state_guard.listening_for_owner = false;
                                    }
                                    bot.send_message(msg.chat.id, "Owner added successfully.").await?;
                                    return Ok::<(), anyhow::Error>(());
                                }
                            }

                            // 2. Resolve current bot for user
                            let user_id = msg.from().map(|u| u.id.0 as i64).unwrap_or(0);
                            let current_bot_name = {
                                let state_guard = state.lock().unwrap();
                                let db = state_guard.db.lock().unwrap();
                                db.get_user_bot(user_id)?.unwrap_or("NoBot".to_string())
                            };

                            // Check if enabled
                            let is_enabled = {
                                let state_guard = state.lock().unwrap();
                                let db = state_guard.db.lock().unwrap();
                                db.is_bot_enabled(&current_bot_name)?
                            };

                            let effective_bot_name = if is_enabled {
                                current_bot_name
                            } else {
                                "NoBot".to_string()
                            };

                            // 3. Check default commands
                            if let Some(text) = msg.text() {
                                match text {
                                    "Launch" | "/launch" => {
                                        if let Some(behavior) = behaviors.get(&effective_bot_name) {
                                            let db_arc = {
                                                let state_guard = state.lock().unwrap();
                                                state_guard.db.clone()
                                            };
                                            behavior.launch(bot, msg, db_arc).await?;
                                        }
                                        return Ok(());
                                    }
                                    "Help" | "/help" => {
                                        if let Some(behavior) = behaviors.get(&effective_bot_name) {
                                            bot.send_message(msg.chat.id, behavior.help()).await?;
                                        }
                                        return Ok(());
                                    }
                                    "Swap" | "/swap" => {
                                        // List ENABLED bots
                                        let mut buttons = Vec::new();
                                        for name in behaviors.keys() {
                                            if name == "NoBot" { continue; }
                                            let enabled = {
                                                let state_guard = state.lock().unwrap();
                                                let db = state_guard.db.lock().unwrap();
                                                db.is_bot_enabled(name)?
                                            };
                                            if enabled {
                                                buttons.push(vec![InlineKeyboardButton::callback(name.clone(), format!("swap:{}", name))]);
                                            }
                                        }
                                        let keyboard = InlineKeyboardMarkup::new(buttons);

                                        bot.send_message(msg.chat.id, "Select a bot to swap to:")
                                            .reply_markup(keyboard)
                                            .await?;
                                        return Ok(());
                                    }
                                    _ => {}
                                }
                            }

                            // 4. Delegate to behavior
                            if let Some(behavior) = behaviors.get(&effective_bot_name) {
                                let db_arc = {
                                    let state_guard = state.lock().unwrap();
                                    state_guard.db.clone()
                                };
                                behavior.handle_message(bot, msg, db_arc).await?;
                            }

                            Ok(())
                        }
                    }))
                    .branch(Update::filter_callback_query().endpoint(move |bot: Bot, q: CallbackQuery| {
                        let state = state_for_cb.clone();
                        let behaviors = behaviors_for_cb.clone();
                        async move {
                            if let Some(data) = q.data {
                                if data.starts_with("swap:") {
                                    let target_bot = &data[5..];
                                    if behaviors.contains_key(target_bot) {
                                        let user_id = q.from.id.0 as i64;
                                        {
                                            let state_guard = state.lock().unwrap();
                                            let db = state_guard.db.lock().unwrap();
                                            db.set_user_bot(user_id, target_bot)?;
                                        }
                                        
                                        if let Some(msg) = q.message {
                                            bot.edit_message_text(msg.chat.id, msg.id, format!("Swapped to {}.", target_bot)).await?;
                                        }
                                    } else {
                                        bot.answer_callback_query(q.id).text("Bot not found.").await?;
                                    }
                                }
                            }
                            Ok::<(), anyhow::Error>(())
                        }
                    }));

                Dispatcher::builder(bot, handler)
                    .enable_ctrlc_handler()
                    .build()
                    .dispatch()
                    .await;
            });

            let mut bot_handle = self.bot_handle.lock().unwrap();
            *bot_handle = Some(handle);
        }
        Ok(())
    }

    pub fn stop(&self) -> Result<()> {
        let mut bot_handle = self.bot_handle.lock().unwrap();
        if let Some(handle) = bot_handle.take() {
            handle.abort();
        }
        Ok(())
    }

    pub fn list_bots(&self) -> Vec<String> {
        self.behaviors.keys().cloned().collect()
    }

    pub fn select_bot(&self, _name: &str) -> Result<()> {
        Ok(())
    }

    pub fn enable_bot(&self, name: &str) -> Result<()> {
        let state = self.state.lock().unwrap();
        let db = state.db.lock().unwrap();
        db.set_bot_enabled(name, true)?;
        Ok(())
    }

    pub fn disable_bot(&self, name: &str) -> Result<()> {
        let state = self.state.lock().unwrap();
        let db = state.db.lock().unwrap();
        db.set_bot_enabled(name, false)?;
        Ok(())
    }

    pub fn dump_database(&self, path: PathBuf) -> Result<()> {
        let state = self.state.lock().unwrap();
        let db = state.db.lock().unwrap();
        db.backup(path)?;
        Ok(())
    }

    pub fn import_database(&self, path: PathBuf) -> Result<()> {
        let state = self.state.lock().unwrap();
        let mut db = state.db.lock().unwrap();
        db.restore(path)?;
        Ok(())
    }

    pub fn clear_owners(&self) -> Result<()> {
        let state = self.state.lock().unwrap();
        let db = state.db.lock().unwrap();
        db.clear_owners()?;
        Ok(())
    }

    pub fn listen_for_owner(&self) -> Result<()> {
        let mut state = self.state.lock().unwrap();
        state.listening_for_owner = true;
        Ok(())
    }
}
