use dotenvy::dotenv;
use serenity::{client::ClientBuilder, model::gateway::GatewayIntents};
use std::env;

pub struct Config {
    pub key: String,
}

impl Config {
    pub fn load() -> Self {
        dotenv().ok();

        Self {
            key: env::var("DISCORD_TOKEN").expect("Missing token"),
        }
    }
}

#[tokio::main]
async fn main() {
    let config = Config::load();
    let intents = GatewayIntents::non_privileged();
    let mut client = ClientBuilder::new(config.key, intents)
        .await
        .expect("failed to build client");
    client.start().await.expect("client error");
}
