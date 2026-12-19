//!
//! load assets.
//!

use engine::geometry::primitive::v3d::Vertex3D;
use engine::support::asset::{Asset3D, Asset3DLoader};
use engine::support::color::Color;
use engine::support::asset::loader::wobj::WObj;
use engine::support::asset::material::Material;
use engine::support::asset::mesh::{Mesh3D, MeshVertex3D};

pub(super) fn create_3d_triangle_asset() -> Asset3D {
    Asset3D {
        id: 9000,
        name: String::from("red triangle"),
        meshes: vec![
            Mesh3D {
                vertices: vec![
                    MeshVertex3D {
                        position: Vertex3D::new(-1.0, -1.0, -5.0),
                        normal: Some(Vertex3D::new(0.0, 0.0, 1.0)),
                        tex_coord: None,
                        tangent: None,
                        bitangent: None,
                    },
                    MeshVertex3D {
                        position: Vertex3D::new(1.0, -1.0, -5.0),
                        normal: Some(Vertex3D::new(0.0, 0.0, 1.0)),
                        tex_coord: None,
                        tangent: None,
                        bitangent: None,
                    },
                    MeshVertex3D {
                        position: Vertex3D::new(0.0, 1.0, -5.0),
                        normal: Some(Vertex3D::new(0.0, 0.0, 1.0)),
                        tex_coord: None,
                        tangent: None,
                        bitangent: None,
                    },
                ],
                indices: vec![
                    0, 1, 2,
                ],
                material_index: Some(0),
            },
        ],
        materials: vec![
            Material {
                name: Some(String::from("test-red")),
                diffuse_texture: None,
                diffuse_color: Color::RED,

                normal_texture: None,
                specular_texture: None,
                specular_color: Color::WHITE,
                shininess: 0.0,
            },
        ],
    }
}

pub(super) fn create_3d_quad_asset() -> Asset3D {
    Asset3D {
        id: 9001,
        name: String::from("green quad"),
        meshes: vec![
            Mesh3D {
                vertices: vec![
                    MeshVertex3D {
                        position: Vertex3D::new(-1.0, -1.0, -5.0),
                        normal: Some(Vertex3D::new(0.0, 0.0, 1.0)),
                        tex_coord: None,
                        tangent: None,
                        bitangent: None,
                    },
                    MeshVertex3D {
                        position: Vertex3D::new(1.0, -1.0, -5.0),
                        normal: Some(Vertex3D::new(0.0, 0.0, 1.0)),
                        tex_coord: None,
                        tangent: None,
                        bitangent: None,
                    },
                    MeshVertex3D {
                        position: Vertex3D::new(1.0, 1.0, -5.0),
                        normal: Some(Vertex3D::new(0.0, 0.0, 1.0)),
                        tex_coord: None,
                        tangent: None,
                        bitangent: None,
                    },
                    MeshVertex3D {
                        position: Vertex3D::new(-1.0, 1.0, -5.0),
                        normal: Some(Vertex3D::new(0.0, 0.0, 1.0)),
                        tex_coord: None,
                        tangent: None,
                        bitangent: None,
                    },
                ],
                indices: vec![
                    0, 1, 2,
                    0, 2, 3,
                ],
                material_index: Some(0),
            },
        ],
        materials: vec![
            Material {
                name: Some(String::from("test-green")),
                diffuse_texture: None,
                diffuse_color: Color::GREEN,

                normal_texture: None,
                specular_texture: None,
                specular_color: Color::WHITE,
                shininess: 0.0,
            },
        ],
    }
}

pub(super) fn create_3d_pyramid_asset() -> Asset3D {
    let mut asset = WObj::load_from_path("assets/pyramid/pyramid.obj")
        .expect("assets/pyramid/pyramid.obj should load successfully");

    asset.id = 9002;
    asset.name = String::from("textured egypt pyramid");

    asset
}

pub(super) fn create_3d_concrete_wall_asset() -> Asset3D {
    let mut asset = WObj::load_from_path("assets/concrete/wall.obj")
        .expect("assets/concrete/wall.obj should load successfully");
    asset.id = 9003;
    asset.name = String::from("concrete wall");
    asset
}

pub(super) fn create_3d_concrete_floor_asset() -> Asset3D {
    let mut asset = WObj::load_from_path("assets/concrete/floor.obj")
        .expect("assets/concrete/floor.obj should load successfully");
    asset.id = 9004;
    asset.name = String::from("concrete floor");
    asset   
}

pub(super) fn create_3d_concrete_room_asset() -> Asset3D {
    let mut asset = WObj::load_from_path("assets/concrete/room.obj")
        .expect("assets/concrete/room.obj should load successfully");
    asset.id = 9005;
    asset.name = String::from("concrete room");
    asset
}

pub(super) fn create_3d_concrete_column_asset() -> Asset3D {
    let mut asset = WObj::load_from_path("assets/concrete/column.obj")
        .expect("assets/concrete/column.obj should load successfully");
    asset.id = 9006;
    asset.name = String::from("concrete column");
    asset
}
