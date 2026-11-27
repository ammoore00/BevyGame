use crate::resource::{AnimationResource, ParticleSpriteResource};
use bevy::prelude::*;
use data::loc::ResourceLocation;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, TypePath)]
pub struct ParticleCodec {
    pub format: u8,
    pub settings: ParticleSettingsCodec,
    pub image: ParticleImageCodec,
}
impl ParticleCodec {
    pub const LATEST_FORMAT: u8 = 1;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TypePath)]
pub struct ParticleSettingsCodec {
    pub render_over: bool,
    pub duration: ParticleDurationCodec,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TypePath)]
pub enum ParticleDurationCodec {
    SyncToAnimation,
    Duration(u64),
    Range(u64, u64),
}

#[derive(Debug, Clone, Serialize, Deserialize, TypePath)]
pub enum ParticleImageCodec {
    Static(ResourceLocation<ParticleSpriteResource>),
    Animated(ResourceLocation<AnimationResource>),
}
