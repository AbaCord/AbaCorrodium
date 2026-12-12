mod voicechannel;

use crate::{Data, Error};
use poise::serenity_prelude as serenity;

pub async fn on_event(
    ctx: &serenity::Context,
    event: &serenity::FullEvent,
    _framework: poise::FrameworkContext<'_, Data, Error>,
    _data: &Data,
) -> Result<(), Error> {
    match event {
        serenity::FullEvent::Message { new_message } => {
            println!("Recieved message: {}", new_message.content);
        }
        serenity::FullEvent::VoiceStateUpdate { old: _, new } => {
            voicechannel::dispatch(ctx, new).await?;
        }
        _ => {}
    }
    Ok(())
}
