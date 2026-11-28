pub mod input;
pub mod level;
pub mod pause;

use crate::GameState;
use bevy::prelude::*;

pub(super) fn plugin(app: &mut App) {
    app.add_plugins((pause::plugin, input::plugin, level::plugin));

    let gameplay_config = || GameplaySystems.run_if(in_state(GameState::Gameplay));

    app.configure_sets(Update, gameplay_config());
    app.configure_sets(FixedUpdate, gameplay_config());

    // Main game loop systems
    let main_system_config = || {
        (
            GameUpdateSystems::PreUpdate,
            GameUpdateSystems::TickTimers,
            GameUpdateSystems::RecordInput,
            GameUpdateSystems::ProcessInput,
            GameUpdateSystems::Update,
            GameUpdateSystems::Respond,
        )
            .chain()
            .in_set(GameplaySystems)
    };

    app.configure_sets(Update, main_system_config());
    app.configure_sets(FixedUpdate, main_system_config());
}

/// Systems which should run during gameplay
#[derive(SystemSet, Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub struct GameplaySystems;

/// High-level groupings of systems for the app in the `Update` schedule.
/// When adding a new variant, make sure to order it in the `configure_sets`
/// call above.
#[derive(SystemSet, Debug, Clone, Copy, Eq, PartialEq, Hash, PartialOrd, Ord)]
pub enum GameUpdateSystems {
    /// Systems that should run before the game logic.
    PreUpdate,
    /// Tick timers.
    TickTimers,
    /// Record player input.
    RecordInput,
    /// Process input, for things like input buffering.
    ProcessInput,
    /// Do everything else (consider splitting this into further variants).
    Update,
    /// Respond to changes in update
    Respond,
}
