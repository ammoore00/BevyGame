mod levels;

use bevy::prelude::*;

pub use levels::{AudioCategory, AudioLevel, AudioLevels};

pub struct AudioPlugin;
impl Plugin for AudioPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(levels::plugin);
    }
}
