use poise::serenity_prelude::{
    ChannelId, ChannelType, Context, CreateChannel, GuildId, model::voice::VoiceState,
};
use std::collections::HashSet;

// Temp, should make command...
const CATEGORY_ID: ChannelId = ChannelId::new(1580965513314574430);
const CHANNEL_ID: ChannelId = ChannelId::new(1405666199026794697);

pub async fn dispatch(ctx: &Context, state: &VoiceState) -> Result<(), crate::Error> {
    println!("Dispatched!");
    let Some(guild_id) = state.guild_id else {
        println!("No Guild!");
        return Ok(());
    };
    let Some(id) = state.channel_id else {
        cleanup(ctx, guild_id).await?;
        return Ok(());
    };
    if id == CHANNEL_ID {
        new_channel(ctx, state, guild_id).await?;
        return Ok(());
    }
    Ok(())
}

async fn cleanup(ctx: &Context, guild_id: GuildId) -> Result<(), crate::Error> {
    let empty: Vec<ChannelId> = {
        let Some(guild) = ctx.cache.guild(guild_id) else {
            return Ok(());
        };

        let occupied: HashSet<ChannelId> = guild
            .voice_states
            .values()
            .filter_map(|vs| vs.channel_id)
            .collect();

        guild
            .channels
            .values()
            .filter(|c| {
                c.parent_id == Some(CATEGORY_ID)
                    && c.kind == ChannelType::Voice
                    && c.id != CHANNEL_ID
                    && !occupied.contains(&c.id)
            })
            .map(|c| c.id)
            .collect()
    };

    for id in empty {
        if let Err(e) = id.delete(ctx).await {
            eprintln!("failed to delete {id}: {e}");
        }
    }
    Ok(())
}

async fn new_channel(
    ctx: &Context,
    state: &VoiceState,
    guild_id: GuildId,
) -> Result<(), crate::Error> {
    let original = CHANNEL_ID.to_channel(ctx).await?.guild();
    let name = match state.member.as_ref() {
        Some(member) => format!("{}'s channel", member.display_name()),
        None => "New channel".to_string(),
    };

    let mut builder = CreateChannel::new(name).kind(ChannelType::Voice);
    if let Some(original) = original {
        if let Some(category) = original.parent_id {
            builder = builder.category(category);
        }
        builder = builder.position(original.position + 1);
    }

    let new_channel = guild_id.create_channel(ctx, builder).await?;
    guild_id
        .move_member(ctx, state.user_id, new_channel.id)
        .await?;

    cleanup(ctx, guild_id).await?;
    Ok(())
}
