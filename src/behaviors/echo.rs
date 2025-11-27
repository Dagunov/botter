use crate::behavior::{BotBehavior, BoxFuture};
use crate::db::Database;
use teloxide::prelude::*;
use std::sync::{Arc, Mutex};

pub struct EchoBot;

impl BotBehavior for EchoBot {
    fn name(&self) -> String {
        "EchoBot".to_string()
    }

    fn help(&self) -> String {
        "I repeat everything you say.".to_string()
    }

    fn handle_message(&self, bot: Bot, msg: Message, _db: Arc<Mutex<Database>>) -> BoxFuture<anyhow::Result<()>> {
        Box::pin(async move {
            if let Some(text) = msg.text() {
                bot.send_message(msg.chat.id, text).await?;
            }
            Ok(())
        })
    }

    fn launch(&self, bot: Bot, msg: Message, _db: Arc<Mutex<Database>>) -> BoxFuture<anyhow::Result<()>> {
        Box::pin(async move {
            bot.send_message(msg.chat.id, "EchoBot launched! Send me a message.").await?;
            Ok(())
        })
    }
}
