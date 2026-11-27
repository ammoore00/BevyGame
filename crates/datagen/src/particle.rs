use crate::animation::{AnimationData, create_animation};
use crate::{WriteError, write_data};
use assets::codec::{ParticleCodec, ParticleImageCodec, ParticleSettingsCodec};
use assets::resource::{AnimationResource, ParticleResource, ParticleSpriteResource};
use data::loc::ResourceLocation;

pub fn create_particle(particle: ParticleData) -> Result<(), WriteError> {
    let loc = particle.loc.clone();

    // Write referenced animations
    if let ParticleImageData::Animated { data, .. } = &particle.image {
        create_animation(data.clone())?;
    }

    let codec = ParticleCodec::from(particle);
    println!("Writing particle data to: {}", loc.as_path().display());
    write_data(loc, &codec)
}

#[derive(Debug, Clone)]
pub struct ParticleData {
    pub loc: ResourceLocation<ParticleResource>,
    pub settings: ParticleSettingsCodec,
    pub image: ParticleImageData,
}
impl ParticleData {
    pub fn new(loc: &str, settings: ParticleSettingsCodec, image: ParticleImageData) -> Self {
        Self {
            loc: loc.parse().unwrap(),
            settings,
            image,
        }
    }
}
impl From<ParticleData> for ParticleCodec {
    fn from(value: ParticleData) -> Self {
        Self {
            format: ParticleCodec::LATEST_FORMAT,
            settings: value.settings,
            image: value.image.into(),
        }
    }
}

#[derive(Debug, Clone)]
pub enum ParticleImageData {
    Static(ResourceLocation<ParticleSpriteResource>),
    Animated {
        loc: ResourceLocation<AnimationResource>,
        data: AnimationData,
    },
}
impl From<ParticleImageData> for ParticleImageCodec {
    fn from(value: ParticleImageData) -> Self {
        match value {
            ParticleImageData::Static(loc) => Self::Static(loc),
            ParticleImageData::Animated { loc, .. } => Self::Animated(loc),
        }
    }
}
