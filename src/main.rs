mod bot;
mod cmd;
mod log;

use dotenv::var;
use serenity::all::{ClientBuilder, GatewayIntents};

use bot::trol::Trol;

#[tokio::main]
async fn main() -> Result<(), String> {
    // Start client.
    let token = var("TOKEN").map_err(|e| e.to_string())?;
    let intents =
        GatewayIntents::GUILD_MESSAGES | GatewayIntents::MESSAGE_CONTENT | GatewayIntents::GUILDS;
    let mut client = ClientBuilder::new(&token, intents)
        .event_handler(Trol)
        .await
        .map_err(|e| e.to_string())?;

    client.start().await.map_err(|e| e.to_string())
}
