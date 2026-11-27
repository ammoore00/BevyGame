use assets::resource::{
    AnimationResource, ParticleDefinition, ParticleDuration, ParticleImage, ParticleResource, ParticleSpriteResource,
};
use bevy::prelude::*;
use common::{GameplaySystems, PausableSystems, WorldCoords, WorldPosition};
use data::prelude::{ResourceLocation, SystemRegistry};
use rand::{RngExt, rng};
use render_api::animation::{AnimationSettings, PlayAnimation};
use std::time::Duration;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        update_particles
            .in_set(GameplaySystems)
            .in_set(PausableSystems),
    );

    app.add_observer(on_particle_spawn_event);
}

fn update_particles(
    particle_query: Query<(Entity, &mut Particle)>,
    time: Res<Time>,
    mut commands: Commands,
) {
    for (entity, mut data) in particle_query {
        data.timer.tick(time.delta());

        if data.timer.just_finished() {
            commands.entity(entity).despawn();
        }
    }
}

#[derive(Component, Debug, Clone)]
pub struct Particle {
    timer: Timer,
}
impl Particle {
    fn new(
        definition: &ParticleDefinition,
        animation_context: &SystemRegistry<AnimationResource>,
    ) -> Self {
        const FALLBACK_DURATION: Duration = Duration::from_millis(100);

        let duration = match definition.settings().duration() {
            // If the particle is set to sync to the animation
            ParticleDuration::SyncToAnimation => match definition.image() {
                // If it is not animated, then fall back to a default value with an error
                ParticleImage::Static(_) => FALLBACK_DURATION,
                // If it is animated, get that animation's data
                ParticleImage::Animated(animation_loc) => {
                    let result = animation_context
                        .get_asset(animation_loc)
                        .ok_or_else(|| {
                            BevyError::error(format!(
                                "Failed to get animation resource {}",
                                animation_loc
                            ))
                        })
                        .and_then(|animation| {
                            animation.as_resolved().ok_or_else(|| {
                                BevyError::error(format!(
                                    "Animation was not resolved: {}",
                                    animation_loc
                                ))
                            })
                        });

                    match result {
                        // If the animation was successfully retrieved, then use it
                        Ok(animation) => animation.frame_data().total_duration(),
                        // Otherwise, fall back to a default value with an error
                        Err(err) => {
                            error!(
                                "Cannot sync particle duration to animation for particle: {}",
                                err
                            );
                            FALLBACK_DURATION
                        }
                    }
                }
            },
            ParticleDuration::Duration(duration) => duration,
            ParticleDuration::Range(min, max) => rng().random_range(min..=max),
        };

        let timer = Timer::new(duration, TimerMode::Once);

        Self { timer }
    }
}

#[derive(Event, Clone, Debug, derive_new::new)]
pub struct SpawnParticle {
    /// Location of the particle resource
    loc: ResourceLocation<ParticleResource>,

    /// Where to spawn the particle
    coords: ParticleCoords,
}

#[derive(Debug, Clone, Copy)]
pub enum ParticleCoords {
    Absolute(WorldCoords),
    Relative {
        parent: Entity,
        // TODO Figure out how to make relative coordinates actually work
    },
}

fn on_particle_spawn_event(
    event: On<SpawnParticle>,
    particle_context: SystemRegistry<ParticleResource>,
    sprite_context: SystemRegistry<ParticleSpriteResource>,
    animation_context: SystemRegistry<AnimationResource>,
    mut commands: Commands,
) {
    let Some(particle) = particle_context.get_asset(&event.loc) else {
        error!("Failed to get particle resource {}", event.loc);
        return;
    };

    let particle_component = Particle::new(particle, &animation_context);
    let entity = commands.spawn(particle_component).id();

    match event.coords {
        ParticleCoords::Absolute(coords) => {
            commands.entity(entity).insert(WorldPosition(coords));
        }
        ParticleCoords::Relative { parent } => {
            commands.entity(parent).add_child(entity);
        }
    }

    match particle.image() {
        ParticleImage::Static(loc) => {
            let Some(sprite) = sprite_context.get_handle(&loc) else {
                error!("Failed to get particle sprite resource {}", loc);
                commands.entity(entity).despawn();
                return;
            };

            let sprite = Sprite::from_image(sprite);
            commands.entity(entity).insert(sprite);
        }
        ParticleImage::Animated(loc) => {
            let Some(animation) = animation_context.get_asset(&loc) else {
                error!("Failed to get particle animation resource {}", loc);
                commands.entity(entity).despawn();
                return;
            };

            let Some(animation) = animation.as_resolved() else {
                error!("Animation is not resolved! {}", loc);
                commands.entity(entity).despawn();
                return;
            };

            let sprite = animation.make_sprite();
            commands.entity(entity).insert(sprite);

            commands.trigger(PlayAnimation {
                entity,
                animation: loc.clone(),
                settings: AnimationSettings::default_gameplay(),
            });
        }
    }
}
