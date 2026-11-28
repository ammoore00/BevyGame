// Support configuring Bevy lints within code.
#![cfg_attr(bevy_lint, feature(register_tool), register_tool(bevy))]
// Disable console on Windows for non-dev builds.
#![cfg_attr(not(feature = "dev"), windows_subsystem = "windows")]

#[cfg(feature = "dev")]
use bevy::feathers::FeathersPlugins;
use bevy::input_focus::directional_navigation::DirectionalNavigationPlugin;
use bevy::window::ExitCondition;
use bevy::{asset::AssetMetaCheck, prelude::*};
use ::audio::AudioPlugin;
use controls::ControlsPlugin;
use debug::DebugPlugin;
use input::InputPlugin;
use render::RenderPlugin;
use runtime::RuntimePlugin;
use settings::GameSettingsPlugin;
use widgets::WidgetsPlugin;

mod asset_tracking;
mod audio;
#[cfg(feature = "dev")]
mod dev_tools;
mod menus;
mod screens;

pub struct AppPlugin;

impl Plugin for AppPlugin {
    fn build(&self, app: &mut App) {
        // Add Bevy plugins.
        app.add_plugins((
            DefaultPlugins
                .set(AssetPlugin {
                    // Wasm builds will check for meta files (that don't exist) if this isn't set.
                    // This causes errors and even panics on web build on itch.
                    // See https://github.com/bevyengine/bevy_github_ci_template/issues/48.
                    meta_check: AssetMetaCheck::Never,
                    ..default()
                })
                .set(WindowPlugin {
                    // Intercept window close for other plugins to clean up on app exit
                    exit_condition: ExitCondition::DontExit,
                    primary_window: Window {
                        title: "Bevy Game 2d".to_string(),
                        fit_canvas_to_parent: true,
                        ..default()
                    }
                    .into(),
                    ..default()
                })
                .set(ImagePlugin::default_nearest()),
            DirectionalNavigationPlugin,
        ));

        // Add other plugins.
        app.add_plugins((
            AudioPlugin,
            ControlsPlugin,
            GameSettingsPlugin,
            InputPlugin,
            RenderPlugin,
            RuntimePlugin,
            WidgetsPlugin,
            asset_tracking::plugin,
            audio::plugin,
            menus::plugin,
            screens::plugin,
        ));

        app.insert_resource(Time::<Fixed>::from_hz(240.0));

        #[cfg(feature = "dev")]
        {
            info!("Dev tools enabled");
            app.add_plugins((FeathersPlugins, DebugPlugin, dev_tools::plugin));
        }
    }
}
