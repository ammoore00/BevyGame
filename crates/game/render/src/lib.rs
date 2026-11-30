pub mod animation;

use std::time::Duration;
pub use bevy::prelude::*;

pub struct RenderBackendPlugin;
impl Plugin for RenderBackendPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(animation::plugin);
    }
}

#[derive(Event, Debug, Clone, Copy)]
pub struct ScreenShake {
    pub strength: f32,
    pub duration: Duration,
}
impl ScreenShake {
    const DEFAULT: Self = Self {
        strength: 1.0,
        duration: Duration::from_millis(100),
    };
}
impl Default for ScreenShake {
    fn default() -> Self {
        Self::DEFAULT
    }
}
