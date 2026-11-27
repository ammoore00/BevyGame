use crate::codec::ActionStateCodec;
use crate::maybe::Maybe;
use crate::resource::characters::AttackResource;
use crate::resource::{AnimationResource, ParticleResource};
use bevy::prelude::TypePath;
use common::Facing;
use data::loc::ResourceLocation;
use enum_map::EnumMap;
use maybe_fields::maybe_fields;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Default, Debug, Clone, Serialize, Deserialize, TypePath, derive_new::new)]
pub struct CharacterVisualsCodec {
    pub animations: HashMap<ActionStateCodec, CharacterAnimationSetCodec>,
    pub attacks: HashMap<ResourceLocation<AttackResource>, AttackVisualsCodec>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TypePath)]
pub struct CharacterAnimationSetCodec(
    #[serde(with = "crate::serde_helpers::enum_map")]
    pub  EnumMap<Facing, ResourceLocation<AnimationResource>>,
);

#[derive(Debug, Clone, Serialize, Deserialize, TypePath)]
pub struct CharacterParticleSetCodec(
    #[serde(with = "crate::serde_helpers::enum_map")]
    pub  EnumMap<Facing, ResourceLocation<ParticleResource>>,
);

#[maybe_fields]
#[derive(Debug, Clone, Serialize, Deserialize, TypePath)]
pub struct AttackVisualsCodec {
    pub animations: CharacterAnimationSetCodec,
    pub particles: Maybe<CharacterParticleSetCodec>,
}
