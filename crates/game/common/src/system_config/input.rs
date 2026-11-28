use crate::{marker, GameUpdateSystems, LevelLoadedSystems, PausableSystems};
use bevy::prelude::*;

pub(super) fn plugin(app: &mut App) {
    app.init_state::<InputBlocked>();

    let game_input_config = || {
        GameInputSystems
            .run_if(in_state(InputBlocked(false)))
            .in_set(LevelLoadedSystems)
            .in_set(PausableSystems)
            .in_set(GameUpdateSystems::RecordInput)
    };

    app.configure_sets(Update, game_input_config());
    app.configure_sets(FixedUpdate, game_input_config());
    app.add_systems(Update, block_input.in_set(GameUpdateSystems::PreUpdate));
}

/// State which tracks whether inputs should be passed along to the game
/// This is primarily used to block inputs while menus are open.
#[derive(States, Clone, Eq, PartialEq, Hash, Debug, Default)]
pub struct InputBlocked(bool);

/// Systems which should run while game input is being accepted
#[derive(SystemSet, Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub struct GameInputSystems;

marker!(pub InputBlocker);

fn block_input(query: Query<&InputBlocker>, mut state: ResMut<NextState<InputBlocked>>) {
    if !query.is_empty() {
        state.set(InputBlocked(true));
    } else {
        state.set(InputBlocked(false));
    }
}
