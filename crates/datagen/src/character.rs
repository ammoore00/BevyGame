use crate::animation::{AnimationData, create_animation};
use crate::particle::{ParticleData, ParticleImageData, create_particle};
use crate::{WriteError, write_data};
use assets::DefaultOption;
use assets::codec::{
    ActionStateCodec, AllowedStatesCodec, AttackCodec, AttackSetCodec, AttackVisualsCodec,
    CharacterAnimationSetCodec, CharacterCodec, CharacterParticleSetCodec, CharacterVisualsCodec,
    ColliderCodec, ColliderDataCodec, FrameDataCodec, HealthCodec, KeyFrameCodec,
    ParticleSettingsCodec,
};
use assets::resource::characters::{
    AiResource, AttackResource, AttackSetResource, CharacterResource,
};
use common::Facing;
use data::prelude::*;
use enum_map::{EnumMap, enum_map};
use getset::WithSetters;
use std::collections::HashMap;
use std::sync::LazyLock;

pub fn create_character(character_data: CharacterData) -> Result<(), WriteError> {
    let attack_set = character_data.attack_set.clone();

    if let Some(attack_set) = attack_set {
        // Write attack set data to disk
        let loc = attack_set.loc.clone();
        let codec = AttackSetCodec::from(attack_set.clone());
        println!("Writing attack set data to: {}", loc.as_path().display());
        write_data(loc, &codec)?;

        // Write all referenced attacks to disk
        for attack_data in &attack_set.attacks {
            let loc = attack_data.loc.clone();
            let codec = AttackCodec::from(attack_data.clone());
            println!("Writing attack data to: {}", loc.as_path().display());
            write_data(loc, &codec)?;
        }
    }

    // Write animations and particles to disk
    for (_, animation_set) in character_data.animations.standard_animations.iter() {
        create_animation_set(animation_set)?;
    }

    for (_, attack_visuals) in character_data.animations.attack_animations.iter() {
        create_animation_set(&attack_visuals.animations)?;

        if let Some(ref particle_set) = attack_visuals.particles {
            create_particle_set(particle_set)?;
        }
    }

    // Write the characters data to disk
    let loc = character_data.loc.clone();
    let codec = CharacterCodec::from(character_data);
    println!("Writing character data to: {}", loc.as_path().display());
    write_data(loc, &codec)
}

#[derive(getset::WithSetters)]
pub struct CharacterData {
    loc: ResourceLocation<CharacterResource>,

    collider: ColliderDataCodec,
    health_params: HealthCodec,
    #[getset(set_with)]
    allowed_states: AllowedStatesCodec,
    #[getset(set_with = "pub")]
    animations: CharacterVisualsData,

    attack_set: Option<AttackSetData>,

    ai_params: DefaultOption<ResourceLocation<AiResource>>,
}
impl CharacterData {
    pub fn new(loc: &str, collider: ColliderDataCodec) -> Self {
        Self {
            loc: loc.parse().unwrap(),

            collider,
            health_params: HealthCodec::default(),
            allowed_states: AllowedStatesCodec::default(),
            animations: CharacterVisualsData::default(),

            attack_set: None,

            ai_params: DefaultOption::Default,
        }
    }

    pub fn with_attack_set(self, attack_set: AttackSetData) -> Self {
        Self {
            attack_set: Some(attack_set),
            ..self
        }
    }

    pub fn with_ai_params(self, ai_params: Option<ResourceLocation<AiResource>>) -> Self {
        Self {
            ai_params: ai_params.into(),
            ..self
        }
    }
}
impl From<CharacterData> for CharacterCodec {
    fn from(value: CharacterData) -> Self {
        let attack_set = value.attack_set.map(|attack_set| attack_set.loc);

        let collider = ColliderCodec {
            format: LATEST_COLLIDER_FORMAT,
            collider: value.collider,
        };

        Self {
            format: LATEST_CHARACTER_FORMAT,

            collider,
            health_params: value.health_params,
            allowed_states: Some(value.allowed_states).into(),
            animations: value.animations.into(),

            attack_set: attack_set.into(),

            ai_params: value.ai_params,
        }
    }
}

fn create_animation_set(animation_set: &CharacterAnimationSetData) -> Result<(), WriteError> {
    for data in animation_set.data.values() {
        create_animation(data.clone())?;
    }
    Ok(())
}

fn create_particle_set(particle_set: &CharacterParticleSetData) -> Result<(), WriteError> {
    for data in particle_set.data.values() {
        create_particle(data.clone())?;
    }
    Ok(())
}

#[derive(Default, Debug, Clone, derive_new::new)]
pub struct CharacterVisualsData {
    pub standard_animations: HashMap<ActionStateCodec, CharacterAnimationSetData>,
    pub attack_animations: HashMap<ResourceLocation<AttackResource>, AttackVisualsData>,
}
impl From<CharacterVisualsData> for CharacterVisualsCodec {
    fn from(value: CharacterVisualsData) -> Self {
        Self {
            animations: value
                .standard_animations
                .into_iter()
                .map(|(k, v)| (k.into(), v.into()))
                .collect(),
            attacks: value
                .attack_animations
                .into_iter()
                .map(|(k, v)| (k.into(), v.into()))
                .collect(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct CharacterAnimationSetData {
    pub locs: EnumMap<Facing, String>,
    pub data: EnumMap<Facing, AnimationData>,
}
impl From<CharacterAnimationSetData> for CharacterAnimationSetCodec {
    fn from(value: CharacterAnimationSetData) -> Self {
        CharacterAnimationSetCodec(value.locs.map(|_, loc| loc.parse().unwrap()))
    }
}

#[derive(Debug, Clone)]
pub struct CharacterParticleSetData {
    pub locs: EnumMap<Facing, String>,
    pub data: EnumMap<Facing, ParticleData>,
}
impl From<CharacterParticleSetData> for CharacterParticleSetCodec {
    fn from(value: CharacterParticleSetData) -> Self {
        CharacterParticleSetCodec(value.locs.map(|_, loc| loc.parse().unwrap()))
    }
}

#[derive(Debug, Clone)]
pub struct AttackVisualsData {
    animations: CharacterAnimationSetData,
    particles: Option<CharacterParticleSetData>,
}
impl AttackVisualsData {
    pub fn new(animations: CharacterAnimationSetData) -> Self {
        Self {
            animations,
            particles: None,
        }
    }

    pub fn with_particles(mut self, particles: CharacterParticleSetData) -> Self {
        self.particles = Some(particles);
        self
    }
}
impl From<AttackVisualsData> for AttackVisualsCodec {
    fn from(value: AttackVisualsData) -> Self {
        AttackVisualsCodec {
            animations: value.animations.into(),
            particles: value.particles.map(|v| v.into()).into(),
        }
    }
}

#[derive(Debug, Clone, WithSetters)]
pub struct AttackData {
    loc: ResourceLocation<AttackResource>,
    duration: u64,
    stamina_cost: u32,
    key_frames: Vec<KeyFrameCodec>,
}
impl From<AttackData> for AttackCodec {
    fn from(value: AttackData) -> Self {
        Self {
            format: LATEST_ATTACK_FORMAT,
            duration: value.duration,
            stamina_cost: value.stamina_cost,
            key_frames: value.key_frames,
        }
    }
}
impl AttackData {
    pub fn new(
        loc: &str,
        duration: u64,
        stamina_cost: u32,
        key_frames: Vec<KeyFrameCodec>,
    ) -> Self {
        Self {
            loc: loc.parse().unwrap(),
            duration,
            stamina_cost,
            key_frames,
        }
    }
}

#[derive(Debug, Clone)]
pub struct AttackSetData {
    loc: ResourceLocation<AttackSetResource>,
    attacks: Vec<AttackData>,
}
impl From<AttackSetData> for AttackSetCodec {
    fn from(value: AttackSetData) -> Self {
        let attacks = value.attacks.into_iter().map(|attack| attack.loc).collect();

        Self {
            format: LATEST_ATTACK_SET_FORMAT,
            attacks,
        }
    }
}
impl AttackSetData {
    pub fn new(loc: &str, attacks: Vec<AttackData>) -> Self {
        Self {
            loc: loc.parse().unwrap(),
            attacks,
        }
    }
}

const LATEST_CHARACTER_FORMAT: u8 = 1;
const LATEST_ATTACK_FORMAT: u8 = 1;
const LATEST_ATTACK_SET_FORMAT: u8 = 1;
const LATEST_COLLIDER_FORMAT: u8 = 1;

static FACING_LOCS: LazyLock<EnumMap<Facing, &str>> = LazyLock::new(|| {
    enum_map! {
        Facing::NorthWest => "northwest",
        Facing::North => "north",
        Facing::NorthEast => "northeast",
        Facing::East => "east",
        Facing::SouthEast => "southeast",
        Facing::South => "south",
        Facing::SouthWest => "southwest",
        Facing::West => "west",
    }
});

pub fn animation_set(
    loc: &str,
    width: u32,
    height: u32,
    frame_data: FrameDataCodec,
) -> CharacterAnimationSetData {
    animation_set_with_image(loc, loc, width, height, frame_data)
}

pub fn animation_set_with_image(
    loc: &str,
    image_loc: &str,
    width: u32,
    height: u32,
    frame_data: FrameDataCodec,
) -> CharacterAnimationSetData {
    let num_frames = frame_data.num_frames();

    let data = FACING_LOCS
        .iter()
        .map(|(facing, ext)| {
            let frame_data = frame_data.clone_with_offset(facing as usize * num_frames);
            
            // Animation sets are only used for characters, so prepend the characters subdirectory to categorize
            let loc = format!("characters/{}/{}", loc, ext);

            // Animation expects generic sprite location, so prepend the characters directory
            let image_loc = format!("characters/{}", image_loc);

            const FACING_COUNT: u32 = 8;
            let animation =
                AnimationData::new(loc.as_str(), width, height, frame_data, FACING_COUNT)
                    .with_image(image_loc.as_str());

            (facing, animation)
        })
        .collect::<HashMap<_, _>>();

    let data = EnumMap::try_from_fn(|facing| data.get(&facing).cloned().ok_or(())).unwrap();

    CharacterAnimationSetData {
        locs: FACING_LOCS.map(|_, s| format!("characters/{}/{}", loc, s)),
        data,
    }
}

pub fn particle_set(
    loc: &str,
    settings: ParticleSettingsCodec,
    animation_set: CharacterAnimationSetData,
) -> CharacterParticleSetData {
    let data = FACING_LOCS
        .iter()
        .map(|(facing, ext)| {
            let animation_loc = animation_set.locs[facing].clone().parse().unwrap();
            let animation_data = animation_set.data[facing].clone();

            let animation = ParticleImageData::Animated {
                loc: animation_loc,
                data: animation_data,
            };
            
            let particle_loc = format!("{}/{}", loc, ext);
            let particle_data =
                ParticleData::new(particle_loc.as_str(), settings.clone(), animation);

            (facing, particle_data)
        })
        .collect::<HashMap<_, _>>();

    let data = EnumMap::try_from_fn(|facing| data.get(&facing).cloned().ok_or(())).unwrap();

    CharacterParticleSetData {
        locs: FACING_LOCS.map(|_, s| format!("{}/{}", loc, s)),
        data,
    }
}
