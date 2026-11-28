---
sessionId: session-261127-180636-yy2n
---

# Audit Reference

### Scope
This is a current-state reference for the owner's implementation, not a prescription to change code. Paths below are relative to `crates/game/`. The desired future behavior includes gameplay-only, manually paused-only, loaded-level and active-simulation gates, with manual pause independent from overlapping owned external suspension requests; a hitstop helper is out of scope.

### Current gates and ordering
- `common/src/game_states.rs`: `GameplaySystems` runs only in `GameState::Gameplay`, configured independently for `Update` and `FixedUpdate`.
- `common/src/app.rs`: `PausableSystems` runs only in `Pause::Unpaused` in both schedules. `Pause::Paused` represents the pause menu; `Pause::ForcePaused(Box<Pause>)` also represents external suspension and stores a prior pause state. There is no dedicated manually-paused-only set.
- `runtime/src/level/mod.rs`: `LevelLoadedSystems` runs only when `LevelSpawnState::Finished`, independently of gameplay and pause, in both schedules. Level construction uses `OnEnter` systems and reset/spawn observers rather than this set.
- `common/src/app.rs`: `GameInputSystems` is separately gated by `InputBlocked(false)`; `block_input` computes the next state from `InputBlocker` markers. `AppSystems` chains `PreUpdate`, `TickTimers`, `RecordInput`, `ProcessInput`, `Update`, `Respond` in both schedules. These phase labels are distinct from Bevy's `PreUpdate` schedule.
- `physics/src/states.rs`: the fixed physics pipeline is chained under gameplay, pausable, `AppSystems::Update`, and separate `PhysicsLoaded(true)`. The `PhysicsLevelLoadedEvent` observer updates this state; `runtime/src/level/mod.rs` signals it on reset and level completion. Readiness is not identical by construction to membership in `LevelLoadedSystems`.

### Known registrations
- `controls/src/lib.rs`: `PlayerControlSystems` combines gameplay, pausable, level-loaded, input-enabled and `AppSystems::RecordInput` in `Update`.
- `runtime/src/characters/npc/ai/mod.rs`: the chained `AiSystems` phases combine gameplay, pausable, level-loaded and `AppSystems::Update` in `Update`.
- `runtime/src/characters/attack.rs`: attack keyframes use gameplay, pausable and `TickTimers` in `FixedUpdate`; collision-hit processing is in `DetectorCollisionResponse` and inherits the physics pipeline configuration. Attack observers are separately registered.
- `runtime/src/characters/stamina.rs`: stamina timers and regeneration use gameplay and pausable, with distinct `TickTimers` and `Update` phases; the stamina event observer is separate.
- `runtime/src/characters/animation/update.rs`: character animation selection uses gameplay, pausable and `Respond`. `runtime/src/particle.rs`: particle lifetime updates use gameplay and pausable; its spawn observer is separate.
- `runtime/src/characters/mod.rs`: character initialization is gameplay-only; dead-entity cleanup runs in Bevy `PreUpdate` without these gates. Death is handled by an observer.
- `app/src/menus/hud.rs`: HUD updates use gameplay and `Respond`, not pause or loaded-level gates. `app/src/screens/gameplay.rs`: pause/menu controls use gameplay conditions and state transitions; exit and menu-entry hooks also manage pause.
- `render_api/src/animation/tracking.rs`: animation tracking runs in `AnimationSystems::Tracking` without the gameplay/pause sets; play/stop handlers are observers. Check presentation use before treating the entire generic animation pipeline as simulation.

### Areas to revisit
- `debug/src/command_window/window.rs` saves and restores `ForcePaused` state for the console; nested save/restore can interact poorly with other pause owners. Review close and gameplay-exit cleanup when introducing independent requests.
- The current sets do not imply one another: repeated memberships in controls and AI are necessary today. Decide composition without accidentally stopping loading, HUD, pause controls, or external release logic.
- Classify systems not explicitly using these sets, including timers, generic animation, `PreUpdate` cleanup, and observers. An observer is triggered independently and does not automatically inherit the triggering system's sets; determine whether each trigger path requires a guard.
- Check the separate physics readiness transition, fixed-tick ordering, and `NextState` timing around load, reset, pause and exit. Input blocking is a separate concern and should not be conflated with simulation pause.
- This inventory captures known registrations and review points, not proof that every transitive system or observer has been classified.

# Delivery Steps

### Step 1: Document current gates and registrations
The reference identifies existing schedule gates, ordering and their known users.
- Record `common`, runtime level readiness and physics state conditions, including schedule scope and independent input blocking.
- List representative controls, AI, combat, UI, animation and particle registrations with their present memberships.

### Step 2: Document implementation review points
The reference highlights current ambiguities and locations the owner should revisit.
- Describe manual versus forced pause and console ownership concerns.
- Flag observers, ungated systems, loading and readiness transitions, fixed schedules and shared presentation for individual classification.
- Leave implementation, tests and architectural decisions to the owner; make no source changes.