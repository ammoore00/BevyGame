use crate::codec::{ColliderCodec, HealthEventKind};
use crate::maybe::Maybe;
use crate::resource::characters::AttackResource;
use bevy::prelude::*;
use data::prelude::*;
use maybe_fields::maybe_fields;
use serde::{Deserialize, Serialize};
use crate::resource::ParticleResource;

#[maybe_fields]
#[derive(Debug, Clone, Serialize, Deserialize, TypePath)]
pub struct AttackCodec {
    pub format: u8,
    /// The duration of the attack in milliseconds
    pub duration: u64,
    /// The stamina cost of the attack
    pub stamina_cost: u32,
    /// The list of key frames of the attack, which define the hitboxes and damage for the attack
    pub key_frames: Vec<KeyFrameCodec>,
    /// The particle to spawn when this attack is triggered
    // TODO: Add support for multiple particles, particles during the attack, etc
    pub particle: Maybe<ResourceLocation<ParticleResource>>,
}

impl AttackCodec {
    pub const LATEST_FORMAT: u8 = 1;
}

impl Default for AttackCodec {
    fn default() -> Self {
        AttackCodec {
            format: AttackCodec::LATEST_FORMAT,
            duration: 150,
            stamina_cost: 0,
            key_frames: Vec::new(),
            particle: None.into(),
        }
    }
}

#[maybe_fields]
#[derive(Debug, Clone, Serialize, Deserialize, TypePath)]
pub struct KeyFrameCodec {
    /// The time in milliseconds from the start of the attack to begin this key frame
    pub start_time: u64,
    /// The time in milliseconds from the start of the attack to end this key frame
    pub end_time: u64,
    /// The hitbox for this key frame
    pub hitbox: HitboxCodec,

    /// The health event (e.g. damage) to trigger when this key frame is hit
    pub health_event: HealthEventKind,
    /// Attacks by default trigger i-frames on hit. Set this to true to disable these i-frames
    pub disable_on_hit_iframes: Maybe<bool>,

    /// The exclusion group for this key frame. Only one event from an exclusion group can be triggered on a single entity,
    /// allowing for, for example, layered hitboxes that won't all deal damage if multiple hit.
    pub exclusion_group: Maybe<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TypePath)]
pub enum HitboxCodec {
    Static {
        collider: ColliderCodec,
        offset: Vec3,
    },
    Interpolated {
        collider_start: ColliderCodec,
        collider_end: ColliderCodec,
        offset_start: Vec3,
        offset_end: Vec3,
    },
    Swept {
        // TODO
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, TypePath)]
pub struct AttackSetCodec {
    pub format: u8,
    pub attacks: Vec<ResourceLocation<AttackResource>>,
}
