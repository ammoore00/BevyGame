use bevy::audio::Volume;
use bevy::ecs::component::Mutable;
use bevy::prelude::*;
use enum_map::{Enum, EnumMap};
use strum_macros::EnumCount;

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<AudioLevels>();

    app.add_systems(
        Update,
        (
            sync_global_volume,
            (apply_volume::<AudioSink>, apply_volume::<SpatialAudioSink>),
        )
            .chain()
            .run_if(resource_changed::<GlobalVolume>.or_else(resource_changed::<AudioLevels>)),
    );
}

/// Sync Bevy GlobalVolume resource with AudioLevels master volume configured by the user.
fn sync_global_volume(levels: Res<AudioLevels>, mut global_volume: ResMut<GlobalVolume>) {
    global_volume.volume = Volume::Linear(levels.get_master());
}

/// Update the volume of already-playing audio entities.
fn apply_volume<T>(
    levels: Res<AudioLevels>,
    global_volume: Res<GlobalVolume>,
    mut audio_query: Query<(&mut T, &AudioChannel, &PlaybackSettings)>,
) where
    T: AudioSinkPlayback + Component<Mutability = Mutable>,
{
    for (mut sink, channel, settings) in &mut audio_query {
        sink.set_volume(
            global_volume.volume * settings.volume * Volume::Linear(levels.get(*channel)),
        );
    }
}

#[derive(Resource, Debug, Clone, Copy)]
pub struct AudioLevels {
    master: f32,
    categories: EnumMap<AudioChannel, f32>,
}
impl AudioLevels {
    const DEFAULT_LEVEL: f32 = 1.0;
    const DEFAULT_MASTER: f32 = 1.0;
    
    // TODO: Should these functions return a Volume object directly?
    
    pub fn get(&self, category: AudioChannel) -> f32 {
        self.categories[category]
    }

    pub fn set(&mut self, category: AudioChannel, value: impl Into<f32>) {
        self.categories[category] = value.into();
    }

    pub fn get_master(&self) -> f32 {
        self.master
    }

    pub fn set_master(&mut self, value: impl Into<f32>) {
        self.master = value.into();
    }
}
impl Default for AudioLevels {
    fn default() -> Self {
        Self {
            master: Self::DEFAULT_MASTER,
            categories: EnumMap::from_fn(|_| Self::DEFAULT_LEVEL),
        }
    }
}

#[derive(Component, Enum, Debug, Clone, Copy, EnumCount)]
pub enum AudioChannel {
    Music,
    SoundEffects,
    Ui,
}
impl AudioChannel {
    /// Whether this channel should pause when the game is paused.
    pub(crate) fn should_pause(&self) -> bool {
        match self {
            AudioChannel::Music => false,
            AudioChannel::SoundEffects => true,
            AudioChannel::Ui => false,
        }
    }
}
