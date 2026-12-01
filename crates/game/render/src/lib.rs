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
        pub strength: f32,
        
        /// Duration to hold the shake before it decays.
        pub hold_duration: Duration,
        
        /// Decay rate of the shake.
        /// 
        /// This represents the time constant Tau of the exponential decay function.
        /// Shake decays completely after 5 Tau.
        pub decay_time_constant: Duration,
        
        // TODO: Frequency? Maybe too fine-grained for the caller to care about. Perhaps use an enum with pre-set values.
    }
    impl ScreenShake {
        const DEFAULT: Self = Self {
            strength: 1.0,
            hold_duration: Duration::ZERO,
            decay_time_constant: Duration::from_millis(50),
        };
    }
    impl Default for ScreenShake {
        fn default() -> Self {
            Self::DEFAULT
        }
    }
}
