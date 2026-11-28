use bevy::prelude::*;

mod character;
mod coords;
mod game_states;
pub mod macros;
mod system_config;

#[cfg(feature = "dev")]
pub mod dev_tools;

pub use crate::{
    character::{Facing, offset_position_to_facing},
    coords::{
        SCREEN_Z_SCALE, ScreenCoords, TILE_HEIGHT, TILE_WIDTH, TileCoords, TilePosition,
        WorldCoords, WorldPosition, convert_world_to_screen_coords, rotate_screen_space_to_facing,
        rotate_screen_space_to_movement,
    },
    game_states::GameState,
    system_config::{
        GameUpdateSystems, GameplaySystems,
        input::{GameInputSystems, InputBlocker},
        level::{LevelLoaded, LevelLoadedSystems},
        pause::{PausableSystems, Pause, PauseRequester, ReleasePause, RequestPause},
    },
};

pub struct CommonPlugin;
impl Plugin for CommonPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((coords::plugin, game_states::plugin, system_config::plugin));

        app.insert_resource(Scale(6.0));
    }
}

#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct Scale(pub f32);

marker!(pub MainCamera);
