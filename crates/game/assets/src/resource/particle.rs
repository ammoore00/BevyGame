use crate::codec::{
    ParticleCodec, ParticleDurationCodec, ParticleImageCodec, ParticleSettingsCodec,
};
use crate::loader::{LoaderJobManager, RonAssetLoader};
use crate::resource::AnimationResource;
use bevy::prelude::*;
use data::prelude::*;
use std::time::Duration;
use getset::{CopyGetters, Getters};

pub(super) fn plugin(app: &mut App) {
    app.init_asset::<ParticleDefinition>();
    app.init_asset_loader::<RonAssetLoader<ParticleCodec, ParticleDefinition>>();
    app.add_registry_with_discovery::<ParticleResource>();

    app.add_registry_with_discovery::<ParticleSpriteResource>();
}

#[resource_kind(path = "particles", asset_kind = ParticleDefinition)]
pub struct ParticleResource;

#[resource_kind(path = "images/particles", asset_kind = Image, file_type = ResourceFileType::Image)]
pub struct ParticleSpriteResource;

#[derive(Asset, Debug, Clone, TypePath, Getters, CopyGetters)]
pub struct ParticleDefinition {
    #[getset(get_copy = "pub")]
    settings: ParticleSettings,
    #[getset(get = "pub")]
    image: ParticleImage,
}
impl From<ParticleCodec> for ParticleDefinition {
    fn from(codec: ParticleCodec) -> Self {
        Self {
            settings: codec.settings.into(),
            image: codec.image.into(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, TypePath, CopyGetters)]
pub struct ParticleSettings {
    /// Whether the particle should always be rendered on top of other objects
    ///
    /// `true`: Render on top of other objects
    /// `false`: use the accurate projection of the particle's coordinates when rendering
    // TODO: Implement
    #[getset(get_copy = "pub")]
    render_over: bool,
    
    /// How long the particle should last
    #[getset(get_copy = "pub")]
    duration: ParticleDuration,
    
    // TODO: Support for moving particles, maybe physics collision
}
impl From<ParticleSettingsCodec> for ParticleSettings {
    fn from(codec: ParticleSettingsCodec) -> Self {
        Self {
            render_over: codec.render_over,
            duration: codec.duration.into(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, TypePath)]
pub enum ParticleDuration {
    /// The particle will last as long as the animation it is attached to
    ///
    /// If the particle is static instead of animated, this will error on construction
    SyncToAnimation,
    /// The particle will last for a specific duration
    Duration(Duration),
    /// The particle will last for a random duration between the two given durations
    Range(Duration, Duration),
}
impl From<ParticleDurationCodec> for ParticleDuration {
    fn from(codec: ParticleDurationCodec) -> Self {
        match codec {
            ParticleDurationCodec::SyncToAnimation => Self::SyncToAnimation,
            ParticleDurationCodec::Duration(duration) => {
                Self::Duration(Duration::from_millis(duration))
            }
            ParticleDurationCodec::Range(min, max) => {
                Self::Range(Duration::from_millis(min), Duration::from_millis(max))
            }
        }
    }
}

#[derive(Debug, Clone, TypePath)]
pub enum ParticleImage {
    Static(ResourceLocation<ParticleSpriteResource>),
    // TODO: Support for atlas sprites
    Animated(ResourceLocation<AnimationResource>),
}
impl From<ParticleImageCodec> for ParticleImage {
    fn from(codec: ParticleImageCodec) -> Self {
        match codec {
            ParticleImageCodec::Static(sprite) => Self::Static(sprite),
            ParticleImageCodec::Animated(animation) => Self::Animated(animation),
        }
    }
}
