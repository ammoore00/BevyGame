use crate::sprite::TextureAtlasData;
use assets::codec::{AnimationCodec, FrameDataCodec, TextureAtlasCodec};
use assets::resource::{AnimationResource, SpriteResource};
use data::loc::ResourceLocation;
use crate::{write_data, WriteError};

pub fn create_animation(animation_data: AnimationData) -> Result<(), WriteError> {
    let loc = animation_data.loc.clone();
    let codec = AnimationCodec::from(animation_data);
    println!("Writing animation data to: {}", loc.as_path().display());
    write_data(loc, &codec)
}

#[derive(Debug, Clone)]
pub struct AnimationData {
    pub loc: ResourceLocation<AnimationResource>,
    pub image: ResourceLocation<SpriteResource>,
    pub atlas: TextureAtlasCodec,
    pub frame_data: FrameDataCodec,
}
impl AnimationData {
    pub fn new(loc: &str, width: u32, height: u32, frame_data: FrameDataCodec, rows: u32) -> Self {
        let atlas = TextureAtlasData::new(
            width,
            height,
            frame_data.num_frames() as u32,
            rows,
        );

        Self {
            loc: loc.parse().unwrap(),
            image: loc.parse().unwrap(),
            atlas: atlas.into(),
            frame_data,
        }
    }

    pub fn with_image(self, loc: &str) -> Self {
        Self {
            image: loc.parse().unwrap(),
            ..self
        }
    }
}
impl From<AnimationData> for AnimationCodec {
    fn from(value: AnimationData) -> Self {
        Self {
            format: AnimationCodec::LATEST_FORMAT,
            image: value.image,
            atlas: value.atlas,
            frame_data: value.frame_data,
        }
    }
}
