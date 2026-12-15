use std::io::{Error, ErrorKind};
use std::path::{Path, PathBuf};
use crate::geometry::primitive::v3d::Vertex3D;
use crate::support::image::bitmap::Bitmap;
use crate::support::image::Image;
use crate::support::image::targa::Targa;
use crate::support::image::tiff::Tiff;
use crate::support::texture::{Texture, TextureBuilder, TextureSource, TextureUsage};

///
/// loading context for paths stored inside model files.
///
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
