use crate::characters::state::{ActionStateTracker};
use bevy::prelude::*;
use common::{GameUpdateSystems, Facing, PausableSystems};
use physics::MovementController;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, update_facing_from_movement
        .in_set(PausableSystems)
        .in_set(GameUpdateSystems::Respond));
}

fn update_facing_from_movement(query: Query<(&ActionStateTracker, &MovementController, &mut Facing)>) {
    for (tracker, controller, mut facing) in query {
        if !tracker.is_movement() {
            continue;
        }
        
        let ground_movement = controller.intent.xz();
        
        if ground_movement.length() > 1e-6 {
            *facing = Facing::from(ground_movement);
        }
    }
}
