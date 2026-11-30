mod camera;

use bevy::prelude::*;
use render::RenderBackendPlugin;

pub struct PostprocessPlugin;
impl Plugin for PostprocessPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(RenderBackendPlugin);
        app.add_plugins(camera::plugin);
    }
}
