pub mod animation;
mod character;
mod collider;
mod particle;
mod room;
mod sprite;
mod tile;
mod translation;

pub use crate::codec::{
    animation::{AnimationCodec, DistinctCodec, FixedIntervalCodec, FrameDataCodec},
    character::{
        ActionStateCodec, AllowedStatesCodec, CharacterCodec,
        ai::{AiCodec, AiHearingCodec, AiSensesCodec, AiSightCodec},
        visuals::{CharacterVisualsCodec, CharacterAnimationSetCodec, CharacterParticleSetCodec, AttackVisualsCodec},
        attack::{AttackCodec, AttackSetCodec, HitboxCodec, KeyFrameCodec},
        health::{
            DamageKind, DamageModifierCodec, DamageModifierKind, DamageModifierList, HealthCodec,
            HealthEventKind, ModifierTier,
        },
    },
    collider::{CapsuleCodec, ColliderCodec, ColliderDataCodec},
    particle::{
        ParticleCodec, ParticleDurationCodec, ParticleImageCodec,
        ParticleSettingsCodec,
    },
    room::RoomCodec,
    sprite::TextureAtlasCodec,
    tile::TileCodec,
    translation::{TranslationCodec, TranslationList},
};
