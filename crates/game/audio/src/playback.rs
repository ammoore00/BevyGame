use crate::levels::AudioChannel;
use assets::resource::AudioResource;
use bevy::ecs::component::Mutable;
use bevy::prelude::*;
use common::Pause;
use data::loc::ResourceLocation;
use getset::Getters;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        OnEnter(Pause::Paused),
        (
            update_pause_state::<AudioSink, true>,
            update_pause_state::<SpatialAudioSink, true>,
        ),
    );

    app.add_systems(
        OnEnter(Pause::Unpaused),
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

fn update_pause_state<T, const PAUSE: bool>(query: Query<(&mut T, &AudioChannel)>)
where
    T: AudioSinkPlayback + Component<Mutability = Mutable>,
{
    for (audio_sink, channel) in query {
        if !channel.should_pause() {
            continue;
        }

        if PAUSE {
            audio_sink.pause();
        } else {
            audio_sink.play();
        }
    }
}
