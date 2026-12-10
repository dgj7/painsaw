//!
//! storage for reusable assets/models.
//!
//! assets themselves are not rendered; they are referenced some number of times by objects.
//!

pub mod wobj;

use std::fs::File;
use std::io::{BufRead, BufReader, Cursor, Error, ErrorKind, Seek};
use std::path::{Path, PathBuf};
use crate::geometry::primitive::v2d::Vertex2D;
use crate::geometry::primitive::v3d::Vertex3D;
use crate::support::color::Color;
use crate::support::image::Image;
use crate::support::image::bitmap::Bitmap;
use crate::support::image::targa::Targa;
use crate::support::image::tiff::Tiff;
use crate::support::texture::{Texture, TextureBuilder, TextureSource, TextureUsage};

pub struct Asset3D {
    /* identify the asset so that it's reusable */
    pub id: usize,
    pub name: String,

    /* rendering data */
    pub meshes: Vec<Mesh3D>,
    pub materials: Vec<Material>,
}

pub struct Mesh3D {
    pub vertices: Vec<MeshVertex3D>,
    pub indices: Vec<u32>,
    pub material_index: Option<usize>,
}

pub struct MeshVertex3D {
    pub position: Vertex3D,
    pub normal: Option<Vertex3D>,
    pub tex_coord: Option<Vertex2D>,
}

pub struct Material {
    pub name: Option<String>,
    pub diffuse_texture: Option<Texture>,
    pub diffuse_color: Color,

    // todo: for later
    pub normal_texture: Option<Texture>,
    pub specular_texture: Option<Texture>,
    pub specular_color: Color,
    pub shininess: f32,
}

pub struct Asset3DLoadContext {
    pub base_dir: PathBuf,
}

impl Asset3DLoadContext {
    pub fn new<P: Into<PathBuf>>(base_dir: P) -> Asset3DLoadContext {
        Asset3DLoadContext {
            base_dir: base_dir.into(),
        }
    }

    pub fn empty() -> Asset3DLoadContext {
        Asset3DLoadContext {
            base_dir: PathBuf::new(),
        }
    }

    pub fn resolve_path<P: AsRef<Path>>(&self, path: P) -> PathBuf {
        let path = path.as_ref();

        if path.is_absolute() {
            path.to_path_buf()
        } else {
            self.base_dir.join(path)
        }
    }

    pub fn load_texture<P: AsRef<Path>>(
        &self,
        path: P,
        usage: TextureUsage,
    ) -> std::io::Result<Texture> {
        let resolved = self.resolve_path(path);

        let extension = resolved
            .extension()
            .and_then(|extension| extension.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();

        let image = match extension.as_str() {
            "bmp" => Bitmap::load_from_path(&resolved)?,
            "tga" => Targa::load_from_path(&resolved)?,
            "tif" | "tiff" => Tiff::load_from_path(&resolved)?,
            _ => {
                return Err(Error::new(
                    ErrorKind::Unsupported,
                    format!("unsupported texture format: {}", resolved.display()),
                ));
            }
        };

        Ok(TextureBuilder::new()
            .with_image(image)
            .with_source(TextureSource {
                path: resolved,
                usage,
            })
            .with_location(Vertex3D::new(0.0, 0.0, 0.0))
            .with_scale(1.0)
            .build())
    }
}

impl Default for Asset3DLoadContext {
    fn default() -> Self {
        Asset3DLoadContext::empty()
    }
}

pub trait Asset3DLoader {
    fn load_from_buf_read_with_context<R: BufRead + Seek>(
        reader: R,
        context: &Asset3DLoadContext,
    ) -> std::io::Result<Asset3D>;

    fn load_from_buf_read<R: BufRead + Seek>(reader: R) -> std::io::Result<Asset3D> {
        Self::load_from_buf_read_with_context(reader, &Asset3DLoadContext::default())
    }

    fn load_from_path<P: AsRef<Path>>(path: P) -> std::io::Result<Asset3D> {
        let path = path.as_ref();
        let file = File::open(path)?;
        let mut reader = BufReader::new(file);

        let base_dir = path
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(PathBuf::new);

        let context = Asset3DLoadContext::new(base_dir);

        Self::load_from_buf_read_with_context(&mut reader, &context)
    }

    fn load_from_bytes(bytes: &[u8]) -> std::io::Result<Asset3D> {
        let mut cursor = Cursor::new(bytes);
        Self::load_from_buf_read_with_context(&mut cursor, &Asset3DLoadContext::default())
    }
}
