use crate::WriteError;
use crate::character::{
    AttackSetData, AttackVisualsData, CharacterData, CharacterVisualsData,
    animation_set_with_image, create_character, particle_set,
};
use crate::defs::characters::basic_attack;
use crate::particle::{ParticleData, ParticleImageData};
use assets::codec::{
    ActionStateCodec, CapsuleCodec, CharacterVisualsCodec, ColliderDataCodec, DistinctCodec,
    FixedIntervalCodec, FrameDataCodec, ParticleDurationCodec, ParticleImageCodec,
    ParticleSettingsCodec,
};
use std::collections::HashMap;

pub fn generate_test_npc() -> Result<(), WriteError> {
    let mut animation_map = HashMap::new();

    // Standard animations

    let fixed = |num_frames: usize, interval: u64| {
        FrameDataCodec::FixedInterval(FixedIntervalCodec::new(num_frames, interval))
    };

    let idle = animation_set_with_image("test/idle", "player/idle", 64, 64, fixed(12, 150));
    animation_map.insert(ActionStateCodec::Idle, idle.into());

    let walking = animation_set_with_image("test/walking", "player/walking", 64, 64, fixed(8, 50));
    animation_map.insert(ActionStateCodec::Walking, walking.into());

    let running = animation_set_with_image("test/running", "player/running", 64, 64, fixed(8, 50));
    animation_map.insert(ActionStateCodec::Running, running.into());

    let sprinting =
        animation_set_with_image("test/sprinting", "player/running", 64, 64, fixed(8, 35));
    animation_map.insert(ActionStateCodec::Sprinting, sprinting.into());

    let dodging = animation_set_with_image("test/rolling", "player/rolling", 48, 48, fixed(11, 35));
    animation_map.insert(ActionStateCodec::Dodging, dodging.into());

    // Attacks

    let mut attacks = Vec::new();

    let basic_attack_loc = "test/basic_attack";

    let basic_attack = basic_attack(basic_attack_loc, true);
    attacks.push(basic_attack);
    
    let mut intervals = vec![50; 7];
    intervals[1] = 200;

    let basic_attack_animation = animation_set_with_image(
        basic_attack_loc,
        "player/basic_attack",
        96,
        96,
        FrameDataCodec::Distinct(DistinctCodec::new(intervals.clone())),
    );

    let basic_attack_particle = particle_set(
        "characters/player/basic_attack",
        ParticleSettingsCodec {
            render_over: true,
            duration: ParticleDurationCodec::SyncToAnimation,
        },
        animation_set_with_image(
            "test/basic_attack/particle",
            "player/basic_attack_particle",
            96,
            96,
            FrameDataCodec::Distinct(DistinctCodec::new(intervals)),
        ),
    );

    let basic_attack_visuals = AttackVisualsData::new(basic_attack_animation)
        .with_particles(basic_attack_particle);

    let mut attack_animation_map = HashMap::new();
    attack_animation_map.insert(basic_attack_loc.parse().unwrap(), basic_attack_visuals);

    let attack_set = AttackSetData::new(basic_attack_loc, attacks);

    // Finish

    let collider = ColliderDataCodec::Capsule(CapsuleCodec::Vertical {
        height: 1.25,
        radius: 0.25,
    });

    let animation_list = CharacterVisualsData::new(animation_map, attack_animation_map);

    let data = CharacterData::new("test", collider)
        .with_animations(animation_list)
        .with_attack_set(attack_set);
    // No AI params means use default

    create_character(data)?;

    Ok(())
}
