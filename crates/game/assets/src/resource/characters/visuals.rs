use crate::codec::{
    AttackVisualsCodec, CharacterAnimationSetCodec, CharacterParticleSetCodec,
    CharacterVisualsCodec,
};
use crate::resource::characters::AttackResource;
use crate::resource::{AnimationData, AnimationResource, ParticleResource};
use bevy::asset::Handle;
use bevy::prelude::TypePath;
use common::Facing;
use data::loc::ResourceLocation;
use data::prelude::SystemRegistry;
use enum_map::EnumMap;
use getset::Getters;
use std::any::TypeId;
use std::collections::HashMap;

#[derive(Debug, Clone, TypePath)]
pub struct CharacterVisualsDefinition {
    pub animations: HashMap<TypeId, CharacterAnimationSet>,
    pub attacks: HashMap<ResourceLocation<AttackResource>, AttackVisuals>,
}
impl From<CharacterVisualsCodec> for CharacterVisualsDefinition {
    fn from(value: CharacterVisualsCodec) -> Self {
        let standard_animations = value
            .animations
            .into_iter()
            .map(|(k, v)| (k.into_type_id(), v.into()))
            .collect();
        let attack_animations = value
            .attacks
            .into_iter()
            .map(|(k, v)| (k, v.into()))
            .collect();

        Self {
            animations: standard_animations,
            attacks: attack_animations,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CharacterAnimationSet(EnumMap<Facing, ResourceLocation<AnimationResource>>);
impl CharacterAnimationSet {
    pub fn get(&self, facing: Facing) -> &ResourceLocation<AnimationResource> {
        &self.0[facing]
    }
}
impl From<CharacterAnimationSetCodec> for CharacterAnimationSet {
    fn from(codec: CharacterAnimationSetCodec) -> Self {
        Self(codec.0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CharacterParticleSet(EnumMap<Facing, ResourceLocation<ParticleResource>>);
impl CharacterParticleSet {
    pub fn get(&self, facing: Facing) -> &ResourceLocation<ParticleResource> {
        &self.0[facing]
    }
}
impl From<CharacterParticleSetCodec> for CharacterParticleSet {
    fn from(codec: CharacterParticleSetCodec) -> Self {
        Self(codec.0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Getters)]
pub struct AttackVisuals {
    #[getset(get = "pub")]
    animations: CharacterAnimationSet,
    #[getset(get = "pub")]
    particles: Option<CharacterParticleSet>,
}
impl From<AttackVisualsCodec> for AttackVisuals {
    fn from(codec: AttackVisualsCodec) -> Self {
        Self {
            animations: codec.animations.into(),
            particles: codec.particles.into_inner().map(|p| p.into()),
        }
    }
}
