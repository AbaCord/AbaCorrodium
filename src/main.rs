use dotenvy::dotenv;
use serenity::{
    all::EventHandler,
    async_trait,
    client::{ClientBuilder, Context},
    model::{
        channel::Message,
        gateway::{GatewayIntents, Presence, Ready},
    },
    utils::MessageBuilder,
};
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

struct Handler;

#[async_trait]
impl EventHandler for Handler {
    async fn message(&self, ctx: Context, msg: Message) {
        println!("Recieved message: {}", msg.content);
        if msg.content == "!ping" {
            let response = MessageBuilder::new().push("PONG").build();

            if let Err(why) = msg.channel_id.say(&ctx.http, &response).await {
                println!("Error sending message: {why:?}");
            }
        }
    }
    async fn presence_update(&self, _ctx: Context, _new_data: Presence) {
        println!("Presence Update");
    }

    async fn ready(&self, _: Context, ready: Ready) {
        println!("{} is connected!", ready.user.name);
    }
}

#[tokio::main]
async fn main() {
    let config = Config::load();
    let intents =
        GatewayIntents::GUILDS | GatewayIntents::GUILD_MESSAGES | GatewayIntents::MESSAGE_CONTENT;
    let mut client = ClientBuilder::new(config.key, intents)
        .event_handler(Handler)
        .await
        .expect("failed to build client");

    if let Err(why) = client.start().await {
        println!("Client error: {why:?}");
    }
}
