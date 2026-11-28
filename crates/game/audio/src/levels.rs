use bevy::prelude::*;
use enum_map::{Enum, EnumMap};
use std::ops::Mul;

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<AudioLevels>();
}

#[derive(Resource, Debug, Clone, Copy, Default)]
pub struct AudioLevels {
    master: AudioLevel,
    categories: EnumMap<AudioCategory, AudioLevel>,
}
impl AudioLevels {
    pub fn get_raw(&self, category: AudioCategory) -> AudioLevel {
        self.categories[category]
    }

    pub fn get(&self, category: AudioCategory) -> AudioLevel {
        self.get_raw(category) * self.master
    }

    pub fn set(&mut self, category: AudioCategory, value: impl Into<AudioLevel>) {
        self.categories[category] = value.into();
    }
    
    pub fn get_master(&self) -> AudioLevel {
        self.master
    }

    pub fn set_master(&mut self, value: impl Into<AudioLevel>) {
        self.master = value.into();
    }
}

#[derive(Enum, Debug, Clone, Copy)]
pub enum AudioCategory {
    Music,
    SoundEffects,
    Ui,
}

#[derive(Debug, Clone, Copy)]
pub struct AudioLevel(u32);
impl AudioLevel {
    const DEFAULT: u32 = 100;
    const MAX: u32 = 200;

    pub fn get(&self) -> u32 {
        self.0
    }

    pub fn set(&mut self, value: impl Into<Self>) {
        *self = value.into();
    }
}
impl Default for AudioLevel {
    fn default() -> Self {
        Self(Self::DEFAULT)
    }
}

impl From<u32> for AudioLevel {
    fn from(value: u32) -> Self {
        Self(value.clamp(0, Self::MAX))
    }
}
impl From<AudioLevel> for u32 {
    fn from(value: AudioLevel) -> Self {
        value.0
    }
}

impl From<f32> for AudioLevel {
    fn from(value: f32) -> Self {
        Self((value * Self::DEFAULT as f32).round() as u32)
    }
}
impl From<AudioLevel> for f32 {
    fn from(value: AudioLevel) -> Self {
        value.0 as f32 / AudioLevel::DEFAULT as f32
    }
}

impl<T: Into<AudioLevel>> Mul<T> for AudioLevel {
    type Output = Self;

    fn mul(self, rhs: T) -> Self::Output {
        let out = f32::from(self) * f32::from(rhs.into());
        Self::from(out)
    }
}
