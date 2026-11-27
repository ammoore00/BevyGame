use bevy::prelude::*;

mod ai;
mod attack;
mod character;
mod visuals;

pub use {
    ai::{
        AiBehaviorParams, AiHearingParams, AiParams, AiRegistry, AiResource, AiSenseParams,
        AiSightParams,
    },
    attack::{
        AttackContext, AttackDefinition, AttackProgress, AttackRegistry, AttackResource, AttackSet,
        AttackSetRegistry, AttackSetResource, ExclusionGroup, KeyFrame,
    },
    character::{
        CharacterData, CharacterRegistry, CharacterResource, CharacterSpriteRegistry,
        CharacterSpriteResource,
    },
    visuals::{AttackVisuals, CharacterAnimationSet, CharacterParticleSet, CharacterVisualsDefinition},
};

pub(super) fn plugin(app: &mut App) {
    app.add_plugins((ai::plugin, attack::plugin, character::plugin));
}
