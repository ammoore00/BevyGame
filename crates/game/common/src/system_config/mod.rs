pub mod pause;

use crate::GameState;
use bevy::app::{App, FixedUpdate, Update};
use bevy::prelude::{IntoScheduleConfigs, SystemSet, in_state};

pub(super) fn plugin(app: &mut App) {
    app.add_plugins((pause::plugin,));
    
    app.configure_sets(
        Update,
        GameplaySystems.run_if(in_state(GameState::Gameplay)),
    );
    app.configure_sets(
        FixedUpdate,
        GameplaySystems.run_if(in_state(GameState::Gameplay)),
    );
}

/// Systems which should run during gameplay
#[derive(SystemSet, Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub struct GameplaySystems;
