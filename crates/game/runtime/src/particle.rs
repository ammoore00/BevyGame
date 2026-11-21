use assets::resource::{
    AnimationResource, ParticleImage, ParticleResource, ParticleSpriteResource,
};
use bevy::prelude::*;
use common::{WorldCoords, WorldPosition, marker};
use data::prelude::{ResourceLocation, SystemRegistry};
use render_api::animation::{AnimationSettings, PlayAnimation};

pub(super) fn plugin(app: &mut App) {
    app.add_observer(on_particle_spawn_event);
}

marker!(Particle);

#[derive(Event, Clone, Debug)]
pub struct ParticleSpawnEvent {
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
    event: On<ParticleSpawnEvent>,
    particle_context: SystemRegistry<ParticleResource>,
    sprite_context: SystemRegistry<ParticleSpriteResource>,
    animation_context: SystemRegistry<AnimationResource>,
    mut commands: Commands,
) {
    let Some(particle) = particle_context.get_asset(&event.loc) else {
        error!("Failed to get particle resource {}", event.loc);
        return;
    };

    let entity = commands.spawn(Particle).id();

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
