use crate::GameplaySystems;
use bevy::prelude::*;
use std::any::TypeId;
use std::collections::HashMap;
use std::fmt::Debug;

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<PauseRequests>();

    app.init_state::<Pause>();

    let pause_system_config = || {
        PausableSystems
            .in_set(GameplaySystems)
            .run_if(in_state(Pause::Unpaused))
    };
    app.configure_sets(Update, pause_system_config());
    app.configure_sets(FixedUpdate, pause_system_config());
    
    let full_pause_system_config = || {
        PausableSystems
            .in_set(GameplaySystems)
            .run_if(not(in_state(Pause::Paused)))
    };
    app.configure_sets(Update, full_pause_system_config());
    app.configure_sets(FixedUpdate, full_pause_system_config());

    app.add_systems(
        Update,
        update_pause.run_if(resource_changed::<PauseRequests>),
    );

    app.add_observer(on_request_pause);
    app.add_observer(on_release_pause);
}

/// Whether the game is paused.
#[derive(States, Clone, Eq, PartialEq, Hash, Debug, Default)]
pub enum Pause {
    /// No pause.
    #[default]
    Unpaused,
    /// The simulation is paused, but things like SFX and postprocessing continue.
    SimulationPaused,
    /// The game is fully paused.
    Paused,
}

/// A system set for systems that shouldn't run while the game is paused.
#[derive(SystemSet, Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub struct PausableSystems;

/// A system set for systems that should pause when the game is paused, but not when only the simulation is paused.
#[derive(SystemSet, Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub struct FullPauseSystems;

#[derive(Resource, Debug, Default)]
struct PauseRequests {
    requests: HashMap<TypeId, PauseKind>,
}
impl PauseRequests {
    fn insert(&mut self, id: TypeId, kind: PauseKind) {
        self.requests.insert(id, kind);
    }

    fn remove(&mut self, id: TypeId) {
        self.requests.remove(&id);
    }
}

fn update_pause(requests: Res<PauseRequests>, mut pause: ResMut<NextState<Pause>>) {
    if requests.requests.is_empty() {
        pause.set(Pause::Unpaused);
    } else if requests
        .requests
        .values()
        .any(|&kind| kind == PauseKind::Full)
    {
        pause.set(Pause::Paused);
    } else {
        pause.set(Pause::SimulationPaused);
    }
}

pub trait PauseRequester: Send + Sync + 'static {
    fn debug_name() -> &'static str;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum PauseKind {
    Simulation,
    Full,
}

#[derive(Event, Debug)]
pub struct RequestPause(TypeId, PauseKind);
impl RequestPause {
    pub fn new<T: PauseRequester>() -> Self {
        Self(TypeId::of::<T>(), PauseKind::Full)
    }

    pub fn new_simulation<T: PauseRequester>() -> Self {
        Self(TypeId::of::<T>(), PauseKind::Simulation)
    }
}
#[derive(Event, Debug)]
pub struct ReleasePause(TypeId);
impl ReleasePause {
    pub fn new<T: PauseRequester>() -> Self {
        Self(TypeId::of::<T>())
    }
}

fn on_request_pause(event: On<RequestPause>, mut requests: ResMut<PauseRequests>) {
    requests.insert(event.0, event.1);
}

fn on_release_pause(event: On<ReleasePause>, mut requests: ResMut<PauseRequests>) {
    requests.remove(event.0);
}
