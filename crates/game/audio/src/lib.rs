pub mod events;
pub mod levels;
pub mod playback;

use bevy::prelude::*;

pub mod prelude {
    pub use crate::{
        events::PlayAudio,
        levels::{AudioChannel, AudioLevels},
    };
}

pub struct AudioPlugin;
impl Plugin for AudioPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((events::plugin, levels::plugin, playback::plugin));
    }
}
