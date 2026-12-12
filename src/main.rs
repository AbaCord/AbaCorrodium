mod commands;
mod events;

use crate::commands::ping::*;
use crate::events::on_event;
use dotenvy::dotenv;
use poise::serenity_prelude as serenity;
use serenity::{ActivityData, OnlineStatus};
use std::env;

pub struct Data;
pub type Error = Box<dyn std::error::Error + Send + Sync>;
pub type Context<'a> = poise::Context<'a, Data, Error>;

#[tokio::main]
async fn main() {
    dotenv().ok();
    let key = env::var("DISCORD_TOKEN").expect("Missing token");

    let intents = serenity::GatewayIntents::GUILDS
        | serenity::GatewayIntents::GUILD_MESSAGES
        | serenity::GatewayIntents::MESSAGE_CONTENT
        | serenity::GatewayIntents::GUILD_VOICE_STATES;

    let framework = poise::Framework::builder()
        .options(poise::FrameworkOptions {
            commands: vec![ping()],
            prefix_options: poise::PrefixFrameworkOptions {
                prefix: Some("~".into()),
                ..Default::default()
            },
            event_handler: |ctx, event, framework, data| {
                Box::pin(on_event(ctx, event, framework, data))
            },
            ..Default::default()
        })
        .setup(|_ctx, ready, _framework| {
            Box::pin(async move {
                println!("{} is connected!", ready.user.name);
                Ok(Data)
            })
        })
        .build();

    let mut client = serenity::ClientBuilder::new(key, intents)
        .framework(framework)
        .activity(ActivityData::playing("🗣️Join VC!"))
        .status(OnlineStatus::Online)
        .await
        .expect("failed to build client");

    if let Err(why) = client.start().await {
        println!("Client error: {why:?}");
    }
}
