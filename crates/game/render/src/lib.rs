pub mod animation;

pub use bevy::prelude::*;

pub struct RenderBackendPlugin;
impl Plugin for RenderBackendPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(animation::plugin);
    }
}

pub use screen_shake::ScreenShake;

mod screen_shake {
    use bevy::prelude::*;
    use std::time::Duration;

    #[derive(Event, Debug, Clone, Copy)]
    pub struct ScreenShake {
        /// Initial strength to apply as a multiplier.
        /// This should be a positive value, and will be clamped to 0.0 if a negative value is provided.
        pub strength: f32,
        
        /// Duration to hold the shake before it decays.
        pub hold_duration: Duration,
    }
    impl ScreenShake {
        const DEFAULT: Self = Self {
            strength: 1.0,
            hold_duration: Duration::ZERO,
        };
    }
    impl Default for ScreenShake {
        fn default() -> Self {
            Self::DEFAULT
        }
    }
}
