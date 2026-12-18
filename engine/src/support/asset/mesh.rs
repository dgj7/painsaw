use crate::geometry::primitive::v2d::Vertex2D;
use crate::geometry::primitive::v3d::Vertex3D;

///
/// storage for a 3d mesh: the geometric shape data of a 3d object.
///
/// # fields
/// - **vertices**: _exactly one copy of each vertex in the mesh_
/// - **indices**: _groupings of 3 indices in the vertices array that make up a triangle__
/// - **material_index**: _index into [Asset3D::materials] array that this mesh uses__
///
pub struct Mesh3D {
    pub vertices: Vec<MeshVertex3D>,
    pub indices: Vec<u32>,
    pub material_index: Option<usize>,
}

///
/// storage for a single vertex used by a 3d mesh.
///
/// # fields
/// - **position**: _the vertex itself_
/// - **tex_coord**: _the texture coordinate, also called a **UV** coordinate; tells the renderer which part of a 2d image/texture should be placed at this vertex_
/// - **normal**: _directional vector indicating the direction the surface is facing at that vertex/position_
///   - **(0,1,0)**: _the surface points upward_
///
pub struct MeshVertex3D {
    pub position: Vertex3D,
    pub tex_coord: Option<Vertex2D>,

    /* normals */
    pub normal: Option<Vertex3D>,
    pub tangent: Option<Vertex3D>,
    pub bitangent: Option<Vertex3D>,
}
