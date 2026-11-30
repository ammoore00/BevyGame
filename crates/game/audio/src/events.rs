use crate::levels::AudioChannel;
use crate::playback::AudioResourceMarker;
use crate::prelude::AudioLevels;
use assets::resource::AudioResource;
use bevy::audio::Volume;
use bevy::prelude::*;
use data::prelude::{ResourceLocation, SystemRegistry};
use getset::WithSetters;

pub(super) fn plugin(app: &mut App) {
    app.add_observer(on_play_audio);
}

#[derive(EntityEvent, WithSetters)]
pub struct PlayAudio {
    entity: Entity,
    audio: ResourceLocation<AudioResource>,
    channel: AudioChannel,
    #[getset(set_with = "pub")]
    settings: PlaybackSettings,
}
impl PlayAudio {
    pub fn new(
        entity: Entity,
        audio: ResourceLocation<AudioResource>,
        channel: AudioChannel,
    ) -> Self {
        Self {
            entity,
            audio,
            channel,
            settings: Default::default(),
        }
    }

    pub fn new_with_settings(
        entity: Entity,
        audio: ResourceLocation<AudioResource>,
        channel: AudioChannel,
        settings: PlaybackSettings,
    ) -> Self {
        Self {
            entity,
            audio,
            channel,
            settings,
        }
    }
}

fn on_play_audio(
    event: On<PlayAudio>,
    audio_context: SystemRegistry<AudioResource>,
    levels: Res<AudioLevels>,
    mut commands: Commands,
) -> Result<()> {
    let audio_handle = audio_context
        .get_handle(&event.audio)
        .ok_or_else(|| BevyError::error(format!("Unknown audio resource: {}", event.audio)))?;

    // Sync playback volume to the current channel volume
    // Bevy GlobalVolume resource handles master volume
    let settings = PlaybackSettings {
        volume: event.settings.volume * Volume::Linear(levels.get(event.channel)),
        ..event.settings
    };

    let audio_entity = commands
        .spawn((
            AudioPlayer::new(audio_handle),
            AudioResourceMarker::new(event.audio.clone()),
            settings,
            event.channel,
        ))
        .id();

    commands.entity(event.entity).add_child(audio_entity);

    Ok(())
}
