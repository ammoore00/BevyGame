use crate::characters::npc::ai::movement::AiMovementIntent;
use crate::characters::npc::ai::pathfinding::pathfinder_scene;
use crate::characters::npc::ai::state::state_scene;
use bevy::prelude::*;
use common::{GameUpdateSystems, Facing, LevelLoadedSystems, PausableSystems, WorldCoords};

mod movement;
// TODO: Remove this pub
pub mod pathfinding;
pub mod state;

pub(super) fn plugin(app: &mut App) {
    app.add_plugins((movement::plugin, pathfinding::plugin, state::plugin));

    app.configure_sets(
        Update,
        (
            AiSystems::PreUpdate.in_set(GameUpdateSystems::PreUpdate),
            (AiSystems::Sense, AiSystems::Calculate)
                .chain()
                .in_set(GameUpdateSystems::Update),
            (AiSystems::Execute, AiSystems::Cleanup)
                .chain()
                .in_set(GameUpdateSystems::Respond),
        )
            .in_set(PausableSystems)
            .in_set(LevelLoadedSystems),
    );
}

pub(super) fn ai_scene(pos: Vec3) -> impl Scene {
    bsn! {
        @pathfinder_scene()
        @state_scene()
        NpcHome { pos }
        AiMovementIntent
    }
}

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum AiSystems {
    /// Update data like timers before calculations are performed
    PreUpdate,
    /// Gather data about the world
    Sense,
    /// Calculate AI goals and intent
    Calculate,
    /// Execute intent
    Execute,
    /// Clean up state
    Cleanup,
}

#[derive(Component, Debug, Clone, Copy, Default)]
struct NpcHome {
    pos: WorldCoords,
    _facing: Facing,
}
