use bevy::prelude::*;
use common::{GameUpdateSystems, GameplaySystems, LevelLoadedSystems, PausableSystems};

pub(crate) fn plugin(app: &mut App) {
    let physics_update_systems = (
        (
            PhysicsPipeline::DetectCollisions,
            PhysicsPipeline::ApplyIntent,
            PhysicsPipeline::ReactToForces,
        )
            .chain(),
        DetectorCollisionResponse.after(PhysicsPipeline::DetectCollisions),
    )
        .in_set(GameUpdateSystems::Update);

    let physics_response_systems = (
        PhysicsPipeline::RespondToCollisions,
        PhysicsPipeline::UpdatePositions,
    )
        .chain()
        .in_set(GameUpdateSystems::Respond);

    app.configure_sets(
        FixedUpdate,
        (physics_update_systems, physics_response_systems)
            .run_if(in_state(PhysicsLoaded(true)))
            .in_set(PausableSystems)
            .in_set(LevelLoadedSystems),
    );

    app.init_state::<PhysicsLoaded>();

    app.add_observer(on_level_loaded);
}

#[derive(SystemSet, Debug, Hash, PartialEq, Eq, Clone, Copy)]
pub enum PhysicsPipeline {
    DetectCollisions,
    ApplyIntent,
    ReactToForces,
    RespondToCollisions,
    UpdatePositions,
}

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DetectorCollisionResponse;

#[derive(Event, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PhysicsLevelLoadedEvent(pub bool);

#[derive(States, Default, Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct PhysicsLoaded(bool);

fn on_level_loaded(
    event: On<PhysicsLevelLoadedEvent>,
    mut state: ResMut<NextState<PhysicsLoaded>>,
) {
    state.set(PhysicsLoaded(event.0));
}
