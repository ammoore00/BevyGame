use assets::resource::characters::{AttackResource, CharacterVisualsDefinition, CharacterAnimationSet, AttackVisuals};
use bevy::prelude::*;
use common::Facing;
use data::loc::ResourceLocation;
use getset::Getters;
use std::any::TypeId;
use std::collections::HashMap;

#[derive(Component, Debug, Clone)]
pub struct CharacterAnimationTracker {
    pub _default_animation: CharacterAnimationSet,
    pub current_animation: CharacterAnimationSet,
    pub last_facing: Option<Facing>,
}

impl CharacterAnimationTracker {
    pub fn new(default: CharacterAnimationSet) -> Self {
        Self {
            current_animation: default.clone(),
            _default_animation: default,
            last_facing: None,
        }
    }
}

#[derive(Component, Debug, Clone, Getters)]
pub struct CharacterVisuals {
    #[getset(get = "pub")]
    animations: HashMap<TypeId, CharacterAnimationSet>,
    #[getset(get = "pub")]
    attacks: HashMap<ResourceLocation<AttackResource>, AttackVisuals>,
}
impl CharacterVisuals {
    pub fn new(animation_list: CharacterVisualsDefinition) -> Self {
        Self {
            animations: animation_list.animations,
            attacks: animation_list.attacks,
        }
    }
}
