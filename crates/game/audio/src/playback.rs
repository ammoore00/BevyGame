use crate::events::AudioSettingsExt;
use crate::levels::AudioChannel;
use assets::resource::AudioResource;
use bevy::ecs::component::Mutable;
use bevy::prelude::*;
use common::Pause;
use data::loc::ResourceLocation;
use getset::Getters;

pub(super) fn plugin(app: &mut App) {
    // Use `Pause::Paused` to pause only when the full game is paused, and not when only the simulation is paused.
    // TODO: Maybe add support for per-audio control of pause behavior like the existing override?
    app.add_systems(
        OnEnter(Pause::Paused),
        (
            update_pause_state::<AudioSink, true>,
            update_pause_state::<SpatialAudioSink, true>,
        ),
    );
    app.add_systems(
        OnExit(Pause::Paused),
        (
            update_pause_state::<AudioSink, false>,
            update_pause_state::<SpatialAudioSink, false>,
        ),
    );
}

#[derive(Component, Debug, Clone, derive_new::new, Getters)]
pub struct AudioResourceMarker {
    #[getset(get = "pub")]
    audio: ResourceLocation<AudioResource>,
}

fn update_pause_state<T, const PAUSE: bool>(
    query: Query<(&mut T, &AudioChannel, &AudioSettingsExt)>,
) where
    T: AudioSinkPlayback + Component<Mutability = Mutable>,
{
    for (audio_sink, channel, settings_ext) in query {
        // If there is an override, use that
        // Otherwise, fall back to the channel default
        let should_pause = settings_ext
            .pause_setting_override
            .unwrap_or_else(|| channel.should_pause());
        
        if !should_pause {
            continue;
        }
        
        // Pause or unpause the audio, as appropriate
        if PAUSE {
            audio_sink.pause();
        } else {
            audio_sink.play();
        }
    }
}
