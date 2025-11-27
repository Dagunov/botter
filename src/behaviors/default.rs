use crate::behavior::{BotBehavior, BoxFuture};
use crate::db::Database;
use teloxide::prelude::*;
use std::sync::{Arc, Mutex};

pub struct DefaultBehavior;

impl BotBehavior for DefaultBehavior {
    fn name(&self) -> String {
        "Default".to_string()
    }

    fn help(&self) -> String {
        "This is the default behavior.".to_string()
    }

    fn handle_message(&self, bot: Bot, msg: Message, _db: Arc<Mutex<Database>>) -> BoxFuture<anyhow::Result<()>> {
        Box::pin(async move {
            bot.send_message(msg.chat.id, "Hello from default behavior!").await?;
            Ok(())
        })
    }

    fn launch(&self, bot: Bot, msg: Message, _db: Arc<Mutex<Database>>) -> BoxFuture<anyhow::Result<()>> {
        Box::pin(async move {
            bot.send_message(msg.chat.id, "Default behavior launched.").await?;
            Ok(())
        })
    }
}
