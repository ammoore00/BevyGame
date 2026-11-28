use crate::GameplaySystems;
use bevy::prelude::*;
use std::any::TypeId;
use std::collections::HashSet;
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
    #[default]
    Unpaused,
    Paused,
}

/// A system set for systems that shouldn't run while the game is paused.
#[derive(SystemSet, Copy, Clone, Eq, PartialEq, Hash, Debug)]
pub struct PausableSystems;

#[derive(Resource, Debug, Default)]
struct PauseRequests {
    requests: HashSet<TypeId>,
}
impl PauseRequests {
    fn insert(&mut self, id: TypeId) {
        self.requests.insert(id);
    }

    fn remove(&mut self, id: TypeId) {
        self.requests.remove(&id);
    }
}

fn update_pause(requests: Res<PauseRequests>, mut pause: ResMut<NextState<Pause>>) {
    if requests.requests.is_empty() {
        pause.set(Pause::Unpaused);
    } else {
        pause.set(Pause::Paused);
    }
}

pub trait PauseRequester: Send + Sync + 'static {
    fn debug_name() -> &'static str;
}

#[derive(Event, Debug)]
pub struct RequestPause(TypeId);
impl RequestPause {
    pub fn new<T: PauseRequester>() -> Self {
        Self(TypeId::of::<T>())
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
    requests.insert(event.0);
}

fn on_release_pause(event: On<ReleasePause>, mut requests: ResMut<PauseRequests>) {
    requests.remove(event.0);
}
