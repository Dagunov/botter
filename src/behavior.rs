use crate::db::Database;
use teloxide::prelude::*;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};

pub type BoxFuture<T> = Pin<Box<dyn Future<Output = T> + Send>>;

pub trait BotBehavior: Send + Sync {
    fn name(&self) -> String;
    fn help(&self) -> String;
    fn handle_message(&self, bot: Bot, msg: Message, db: Arc<Mutex<Database>>) -> BoxFuture<anyhow::Result<()>>;
    fn launch(&self, bot: Bot, msg: Message, db: Arc<Mutex<Database>>) -> BoxFuture<anyhow::Result<()>>;
}
