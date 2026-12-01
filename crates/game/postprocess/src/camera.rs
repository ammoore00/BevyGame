use bevy::prelude::*;
use common::{GameUpdateSystems, MainCamera, marker};
use render::ScreenShake;
use runtime::prelude::Player;
use std::time::Duration;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Startup, (camera.spawn(), camera_target.spawn()));

    app.add_systems(
        FixedUpdate,
        (
            update_camera_target,
            camera_follow_target,
            apply_screen_shake,
        )
            .chain()
            .in_set(GameUpdateSystems::Respond),
    );

    app.add_observer(on_screen_shake);
}

fn camera() -> impl Scene {
    bsn! {
        #Camera
        MainCamera
        Camera2d
        Projection::Orthographic(OrthographicProjection {
            near: -10000000.0,
            far: 10000000.0,
            ..OrthographicProjection::default_2d()
        })
        ScreenShakeManager
    }
}

fn camera_target() -> impl Scene {
    bsn! {
        #CameraTarget
        CameraTarget
        Transform
    }
}

marker!(CameraTarget);

/// Update the camera target to follow the player
fn update_camera_target(
    player_transform: Single<&mut Transform, (With<Player>, Without<CameraTarget>)>,
    mut camera_target: Single<&mut Transform, With<CameraTarget>>,
) {
    camera_target.translation = player_transform.translation * Vec3::new(1.0, 1.0, 0.0);
}

/// Update the camera position to match the camera target position
fn camera_follow_target(
    camera_target: Single<&mut Transform, (With<CameraTarget>, Without<Camera2d>)>,
    mut camera: Single<&mut Transform, With<Camera2d>>,
) {
    camera.translation = camera_target.translation;
}

#[derive(Component, Debug, Clone, Default)]
struct ScreenShakeManager {
    active_events: Vec<ScreenShakeTracker>,
}
impl ScreenShakeManager {
    fn tick(&mut self, time: &Time) {
        self.active_events.iter_mut().for_each(|ev| {
            ev.tick(time);
        });

        self.active_events.retain(|ev| !ev.is_finished());
    }

    fn get_amplitude(&self) -> Option<f32> {
        self.active_events
            .iter()
            .map(|ev| ev.get_amplitude())
            .reduce(f32::max)
    }
    
    fn add(&mut self, event: ScreenShake) {
        self.active_events.push(ScreenShakeTracker::new(event));
    }
}

#[derive(Debug, Clone)]
struct ScreenShakeTracker {
    /// Strength for the current shake event
    strength: f32,

    /// The timer for the decay of the shake.
    decay_timer: Timer,

    /// The timer for the hold of the shake (hold means keep the shake at the initial strength before letting it decay).
    hold_timer: Option<Timer>,
}
impl ScreenShakeTracker {
    const TIME_CONSTANT: Duration = Duration::from_millis(50);

    fn new(event: ScreenShake) -> Self {
        let hold_timer = (event.hold_duration > Duration::ZERO)
            .then_some(Timer::new(event.hold_duration, TimerMode::Once));

        Self {
            strength: event.strength.max(0.0),
            decay_timer: Self::decay_timer(),
            hold_timer,
        }
    }

    /// Tick the hold timer if it exists, otherwise tick the decay timer.
    fn tick(&mut self, time: &Time) {
        // Tick the hold timer if it exists
        let hold_finished = self.hold_timer.as_mut().is_some_and(|hold_timer| {
            hold_timer.tick(time.delta());
            hold_timer.is_finished()
        });

        // If there is no hold timer, tick the decay timer
        if self.hold_timer.is_none() {
            self.decay_timer.tick(time.delta());
        }
        
        // If the hold timer finished, remove the hold timer
        // Do this after the decay timer check so that we don't double count the frame
        if hold_finished {
            self.hold_timer = None;
        }
    }

    fn is_finished(&self) -> bool {
        self.decay_timer.is_finished()
    }

    fn get_amplitude(&self) -> f32 {
        // Decay timer does not tick during the hold timer, so we don't need to check for that separately
        let t = self.decay_timer.elapsed_secs();
        let tau = Self::TIME_CONSTANT.as_secs_f32();
        self.strength * (-t / tau).exp()
    }

    fn decay_timer() -> Timer {
        Timer::new(Self::TIME_CONSTANT * 5, TimerMode::Once)
    }
}
impl From<ScreenShake> for ScreenShakeTracker {
    fn from(event: ScreenShake) -> Self {
        Self::new(event)
    }
}

fn on_screen_shake(
    event: On<ScreenShake>,
    mut manager: Single<&mut ScreenShakeManager>,
) {
    manager.add(event.clone());
}

fn apply_screen_shake(
    mut manager: Single<&mut ScreenShakeManager>,
    mut camera: Single<&mut Transform, With<Camera2d>>,
    time: Res<Time>,
) {
    manager.tick(&time);
    let Some(amplitude) = manager.get_amplitude() else {
        // If there is no screen shake, then do nothing
        return;
    };

    // TODO
}
