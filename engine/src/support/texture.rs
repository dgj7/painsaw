//!
//! textures!
//!
use std::path::PathBuf;
use crate::geometry::primitive::v3d::Vertex3D;
use crate::support::image::RawImage;

pub struct Texture {
    /* identity */
    pub id: u32,

    /* state */
    pub initialized: bool,

    /* image data */
    pub image: RawImage,
    pub replacement: Option<RawImage>,

    /* source metadata */
    pub source: Option<TextureSource>,

    // todo: these can possibly be removed?
    pub location: Vertex3D,
    pub scale: f32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TextureSource {
    pub path: PathBuf,
    pub usage: TextureUsage,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TextureUsage {
    Diffuse,
    Normal,
    Specular,
}

pub struct TextureBuilder {
    the_image: Option<RawImage>,
    the_source: Option<TextureSource>,
    the_location: Option<Vertex3D>,
    the_scale: Option<f32>,
}

impl Texture {
    pub fn new_2d(image: RawImage, x: f32, y: f32, scale: f32) -> Texture {
        Texture::new_3d(image, x, y, 0.0, scale)
    }

    pub fn new_3d(image: RawImage, x: f32, y: f32, z: f32, scale: f32) -> Texture {
        Texture {
            initialized: false,
            id: 0,
            image,
            source: None,

            location: Vertex3D { x, y, z },

            scale,

            replacement: None,
        }
    }
}

impl TextureBuilder {
    pub fn new() -> TextureBuilder {
        TextureBuilder {
            the_image: None,
            the_source: None,
            the_location: None,
            the_scale: None,
        }
    }

    pub fn with_image(mut self, image: RawImage) -> Self {
        self.the_image = Some(image);
        self
    }

    pub fn with_source(mut self, source: TextureSource) -> Self {
        self.the_source = Some(source);
        self
    }

    pub fn with_location(mut self, corner: Vertex3D) -> Self {
        self.the_location = Some(corner);
        self
    }

    pub fn with_scale(mut self, scale: f32) -> Self {
        self.the_scale = Some(scale);
        self
    }

    pub fn build(self) -> Texture {
        Texture {
            initialized: false,
            id: 0,
            image: self.the_image.expect("can't create a texture without texture data"),
            source: self.the_source,
            location: self.the_location.expect("can't create a texture without specifying it's location"),
            scale: self.the_scale.unwrap_or_else(|| 1.0),
            replacement: None,
        }
    }
}