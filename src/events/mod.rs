use crate::{Data, Error};
use poise::serenity_prelude as serenity;

pub async fn on_event(
    _ctx: &serenity::Context,
    event: &serenity::FullEvent,
    _framework: poise::FrameworkContext<'_, Data, Error>,
    _data: &Data,
) -> Result<(), Error> {
    match event {
        serenity::FullEvent::Message { new_message } => {
            println!("Recieved message: {}", new_message.content);
        }
        serenity::FullEvent::PresenceUpdate { .. } => println!("Presence Update"),
        _ => {}
    }
    Ok(())
}
