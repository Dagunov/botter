use crate::behavior::{BotBehavior, BoxFuture};
use crate::db::Database;
use teloxide::prelude::*;
use std::sync::{Arc, Mutex};

pub struct CounterBot;

impl BotBehavior for CounterBot {
    fn name(&self) -> String {
        "CounterBot".to_string()
    }

    fn help(&self) -> String {
        "I count your messages.".to_string()
    }

    fn handle_message(&self, bot: Bot, msg: Message, db: Arc<Mutex<Database>>) -> BoxFuture<anyhow::Result<()>> {
        Box::pin(async move {
            let count_key = format!("count:{}", msg.chat.id);
            let count = {
                let db_guard = db.lock().unwrap();
                let current = db_guard.get_bot_data("CounterBot", &count_key)?.unwrap_or("0".to_string());
                let mut count: i32 = current.parse().unwrap_or(0);
                count += 1;
                db_guard.set_bot_data("CounterBot", &count_key, &count.to_string())?;
                count
            };
            
            bot.send_message(msg.chat.id, format!("Count: {}", count)).await?;
            Ok(())
        })
    }

    fn launch(&self, bot: Bot, msg: Message, _db: Arc<Mutex<Database>>) -> BoxFuture<anyhow::Result<()>> {
        Box::pin(async move {
            bot.send_message(msg.chat.id, "CounterBot launched! I will count your messages.").await?;
            Ok(())
        })
    }
}
