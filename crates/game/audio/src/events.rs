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
    playback_settings: PlaybackSettings,
    #[getset(set_with = "pub")]
    extra_settings: AudioSettingsExt,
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
            playback_settings: Default::default(),
            extra_settings: Default::default(),
        }
    }
}

#[derive(Component, Default, Debug, Clone, Copy)]
pub struct AudioSettingsExt {
    /// Override the pause setting for this audio channel
    /// `None` means use the default pause setting for the channel
    pub pause_setting_override: Option<bool>,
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
    let playback_settings = PlaybackSettings {
        volume: event.playback_settings.volume * Volume::Linear(levels.get(event.channel)),
        ..event.playback_settings
    };

    let audio_entity = commands
        .spawn((
            AudioPlayer::new(audio_handle),
            AudioResourceMarker::new(event.audio.clone()),
            playback_settings,
            event.extra_settings,
            event.channel,
        ))
        .id();

    commands.entity(event.entity).add_child(audio_entity);

    Ok(())
}
