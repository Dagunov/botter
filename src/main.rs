use bot_manager::BotManager;
use std::path::PathBuf;
use std::io::{self, Write};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    env_logger::init();
    
    let db_path = PathBuf::from("bot.db");
    let manager = BotManager::new(db_path)?;
    
    println!("Bot Manager initialized.");
    println!("Commands: set_token, start, stop, listen_for_owner, enable_bot, disable_bot, list_bots, exit");

    loop {
        print!("> ");
        io::stdout().flush()?;
        
        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        let input = input.trim();
        
        let parts: Vec<&str> = input.split_whitespace().collect();
        if parts.is_empty() {
            continue;
        }
        
        match parts[0] {
            "set_token" => {
                if parts.len() < 2 {
                    println!("Usage: set_token <token>");
                    continue;
                }
                manager.set_token(parts[1])?;
                println!("Token set successfully.");
            }
            "start" => {
                manager.start()?;
                println!("Bot started.");
            }
            "stop" => {
                manager.stop()?;
                println!("Bot stopped.");
            }
            "listen_for_owner" => {
                manager.listen_for_owner()?;
                println!("Listening for owner. Send a message to the bot to add yourself as owner.");
            }
            "enable_bot" => {
                if parts.len() < 2 {
                    println!("Usage: enable_bot <bot_name>");
                    continue;
                }
                manager.enable_bot(parts[1])?;
                println!("Bot {} enabled.", parts[1]);
            }
            "disable_bot" => {
                if parts.len() < 2 {
                    println!("Usage: disable_bot <bot_name>");
                    continue;
                }
                manager.disable_bot(parts[1])?;
                println!("Bot {} disabled.", parts[1]);
            }
            "list_bots" => {
                let bots = manager.list_bots();
                println!("Available bots: {:?}", bots);
            }
            "exit" => {
                break;
            }
            _ => {
                println!("Unknown command. Available: set_token, start, stop, listen_for_owner, enable_bot, disable_bot, list_bots, exit");
            }
        }
    }

    Ok(())
}
