use crate::GameplaySystems;
use bevy::prelude::*;

pub(super) fn plugin(app: &mut App) {
    app.init_state::<LevelLoaded>();

    let level_loaded_config = || {
        LevelLoadedSystems
            .run_if(in_state(LevelLoaded(true)))
            .in_set(GameplaySystems)
    };
    
    app.configure_sets(Update, level_loaded_config());
    app.configure_sets(FixedUpdate, level_loaded_config());
}

/// Systems which require the level to be loaded.
#[derive(SystemSet, Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub struct LevelLoadedSystems;

/// State which tracks whether the level is loaded.
/// This should be set by the level system.
#[derive(States, Clone, Eq, PartialEq, Hash, Debug, Default)]
pub struct LevelLoaded(pub bool);
