use bevy::prelude::*;
use common::{GameUpdateSystems, MainCamera, marker};
use render::ScreenShake;
use runtime::prelude::Player;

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

#[derive(Component)]
struct ScreenShakeTracker {}

fn on_screen_shake(_event: On<ScreenShake>) {}

fn update_screen_shake(mut tracker: Single<&mut ScreenShakeTracker>) {

}

fn apply_screen_shake(mut camera: Single<&mut Transform, With<Camera2d>>) {}
