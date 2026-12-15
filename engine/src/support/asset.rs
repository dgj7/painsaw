//!
//! storage for reusable assets/models.
//!
//! assets themselves are not rendered; they are referenced some number of times by objects.
//!

pub mod loader;
pub mod mesh;
pub mod material;
pub mod loadctx;

use crate::support::asset::loadctx::Asset3DLoadContext;
use crate::support::asset::material::Material;
use crate::support::asset::mesh::Mesh3D;
use std::fs::File;
use std::io::{BufRead, BufReader, Cursor, Seek};
use std::path::{Path, PathBuf};

///
/// a reusable 3d object.
///
/// # fields
/// - **id**: _numeric identifier_
/// - **name**: _string identifier_
/// - **meshes**: _list of 3d objects associated with this asset_
/// - **materials**: _list of materials associated with the meshes in this asset, by id_
pub struct Asset3D {
    /* identify the asset so that it's reusable */
    pub id: usize,
    pub name: String,

    /* rendering data */
    pub meshes: Vec<Mesh3D>,
    pub materials: Vec<Material>,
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
