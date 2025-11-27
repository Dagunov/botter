use crate::behavior::{BotBehavior, BoxFuture};
use crate::db::Database;
use teloxide::prelude::*;
use std::sync::{Arc, Mutex};

pub struct NoBot;

impl BotBehavior for NoBot {
    fn name(&self) -> String {
        "NoBot".to_string()
    }

    fn help(&self) -> String {
        "No bot selected.".to_string()
    }

    fn handle_message(&self, bot: Bot, msg: Message, _db: Arc<Mutex<Database>>) -> BoxFuture<anyhow::Result<()>> {
        Box::pin(async move {
            bot.send_message(msg.chat.id, "No bot selected. Use /swap to select a bot.").await?;
            Ok(())
        })
    }

    fn launch(&self, bot: Bot, msg: Message, _db: Arc<Mutex<Database>>) -> BoxFuture<anyhow::Result<()>> {
        Box::pin(async move {
            bot.send_message(msg.chat.id, "No bot selected.").await?;
            Ok(())
        })
    }
}
