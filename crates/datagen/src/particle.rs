use crate::{WriteError, write_data};
use assets::codec::{ParticleCodec, ParticleImageCodec, ParticleSettingsCodec};
use assets::resource::ParticleResource;
use data::loc::ResourceLocation;

pub fn create_particle(particle: ParticleData) -> Result<(), WriteError> {
    let loc = particle.loc.clone();
    let codec = ParticleCodec::from(particle);
    println!("Writing particle data to: {}", loc.as_path().display());
    write_data(loc, &codec)
}

#[derive(Debug, Clone)]
pub struct ParticleData {
    pub loc: ResourceLocation<ParticleResource>,
    pub settings: ParticleSettingsCodec,
    pub image: ParticleImageCodec,
}
impl ParticleData {
    pub fn new(loc: &str, settings: ParticleSettingsCodec, image: ParticleImageCodec) -> Self {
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
            image: value.image,
        }
    }
}
