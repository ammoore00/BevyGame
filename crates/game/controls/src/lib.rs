#![feature(adt_const_params)]
#![feature(min_adt_const_params)]

use bevy::prelude::*;
use common::GameInputSystems;
use input::{InputReader, LastInputMode};

mod action;
mod aim;
mod buffer;
mod movement;

pub use buffer::{BufferedInput, InputBuffer};

pub struct ControlsPlugin;
impl Plugin for ControlsPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            aim::plugin,
            buffer::plugin,
            movement::plugin,
            action::plugin,
        ));

        app.configure_sets(Update, PlayerControlSystems.in_set(GameInputSystems));
    }
}

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
struct PlayerControlSystems;

fn last_input_gamepad(input_reader: InputReader) -> bool {
    **input_reader.last_input_mode() == LastInputMode::Gamepad
}

fn last_input_keyboard(input_reader: InputReader) -> bool {
    **input_reader.last_input_mode() == LastInputMode::MouseAndKeyboard
}
