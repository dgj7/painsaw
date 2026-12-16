//!
//! create game world objects.
//!

use engine::geometry::orient::matrix::m4x4::Matrix4x4;
use engine::geometry::orient::OrientationBuilder;
use engine::geometry::primitive::v3d::Vertex3D;
use engine::graphics::storage::o3d::Object3D;

pub(super) fn create_object_triangle1(asset_id: usize) -> Object3D {
    Object3D {
        id: 5000,
        name: Some(String::from("triangle-1")),

        transform: OrientationBuilder::new()
            .with_transform(Matrix4x4::from(
                Vertex3D::create_x_unit(),
                Vertex3D::create_y_unit(),
                Vertex3D::create_z_unit(),
                Vertex3D::new(-25.0, 0.0, 0.0),
            ))
            .build(),

        asset_id,

        visible: true,
        clipping: false,
    }
}

pub(super) fn create_object_quad1(asset_id: usize) -> Object3D {
    Object3D {
        id: 5001,
        name: Some(String::from("quad-1")),

        transform: OrientationBuilder::new()
            .with_transform(Matrix4x4::from(
                Vertex3D::create_x_unit(),
                Vertex3D::create_y_unit(),
                Vertex3D::create_z_unit(),
                Vertex3D::new(-20.0, 0.0, 0.0),
            ))
            .build(),

        asset_id,

        visible: true,
        clipping: false,
    }
}

pub(super) fn create_object_pyramid1(asset_id: usize) -> Object3D {
    Object3D {
        id: 5002,
        name: Some(String::from("pyramid-1")),

        transform: OrientationBuilder::new()
            .with_transform(Matrix4x4::from(
                Vertex3D::create_x_unit(),
                Vertex3D::create_y_unit(),
                Vertex3D::create_z_unit(),
                Vertex3D::new(14.0, -1.0, -5.0),
            ))
            .build(),

        asset_id,

        visible: true,
        clipping: false,
    }
}

pub(super) fn create_object_concrete_wall1(asset_id: usize) -> Object3D {
    Object3D {
        id: 5003,
        name: Some(String::from("concrete-wall-1")),

        transform: OrientationBuilder::new()
            .with_transform(Matrix4x4::from(
                Vertex3D::create_x_unit(),
                Vertex3D::create_y_unit(),
                Vertex3D::create_z_unit(),
                Vertex3D::new(30.0, -1.0, -5.0),
            ))
            .build(),

        asset_id,

        visible: true,
        clipping: false,
    }
}

pub(super) fn create_object_concrete_floor1(asset_id: usize) -> Object3D {
    Object3D {
        id: 5004,
        name: Some(String::from("concrete-floor-1")),

        transform: OrientationBuilder::new()
            .with_transform(Matrix4x4::from(
                Vertex3D::create_x_unit(),
                Vertex3D::create_y_unit(),
                Vertex3D::create_z_unit(),
                Vertex3D::new(30.0, -1.0, -5.0),
            ))
            .build(),

        asset_id,

        visible: true,
        clipping: false,
    }
}

pub(super) fn create_object_concrete_room1(asset_id: usize) -> Object3D {
    Object3D {
        id: 5005,
        name: Some(String::from("concrete-room-1")),

        transform: OrientationBuilder::new()
            .with_transform(Matrix4x4::from(
                Vertex3D::create_x_unit(),
                Vertex3D::create_y_unit(),
                Vertex3D::create_z_unit(),
                Vertex3D::new(0.0, -1.0, -60.0),
            ))
            .build(),

        asset_id,

        visible: true,
        clipping: false,
    }
}

pub(super) fn create_object_concrete_column1(asset_id: usize) -> Object3D {
    Object3D {
        id: 5006,
        name: Some(String::from("concrete column1")),

        transform: OrientationBuilder::new()
            .with_transform(Matrix4x4::from(
                Vertex3D::create_x_unit(),
                Vertex3D::create_y_unit(),
                Vertex3D::create_z_unit(),
                Vertex3D::new(18.0, -1.0, -10.0),
            ))
            .build(),

        asset_id,

        visible: true,
        clipping: false,
    }
}

pub(super) fn create_object_concrete_column2(asset_id: usize) -> Object3D {
    Object3D {
        id: 5007,
        name: Some(String::from("concrete column1")),

        transform: OrientationBuilder::new()
            .with_transform(Matrix4x4::from(
                Vertex3D::create_x_unit(),
                Vertex3D::create_y_unit(),
                Vertex3D::create_z_unit(),
                Vertex3D::new(5.0, -1.0, -65.0),
            ))
            .build(),

        asset_id,

        visible: true,
        clipping: false,
    }
}

pub(super) fn create_object_concrete_column3(asset_id: usize) -> Object3D {
    Object3D {
        id: 5008,
        name: Some(String::from("concrete column1")),

        transform: OrientationBuilder::new()
            .with_transform(Matrix4x4::from(
                Vertex3D::create_x_unit(),
                Vertex3D::create_y_unit(),
                Vertex3D::create_z_unit(),
                Vertex3D::new(-5.0, -1.0, -65.0),
            ))
            .build(),

        asset_id,

        visible: true,
        clipping: false,
    }
}

pub(super) fn create_object_concrete_column4(asset_id: usize) -> Object3D {
    Object3D {
        id: 5009,
        name: Some(String::from("concrete column1")),

        transform: OrientationBuilder::new()
            .with_transform(Matrix4x4::from(
                Vertex3D::create_x_unit(),
                Vertex3D::create_y_unit(),
                Vertex3D::create_z_unit(),
                Vertex3D::new(5.0, -1.0, -55.0),
            ))
            .build(),

        asset_id,

        visible: true,
        clipping: false,
    }
}

pub(super) fn create_object_concrete_column5(asset_id: usize) -> Object3D {
    Object3D {
        id: 5010,
        name: Some(String::from("concrete column1")),

        transform: OrientationBuilder::new()
            .with_transform(Matrix4x4::from(
                Vertex3D::create_x_unit(),
                Vertex3D::create_y_unit(),
                Vertex3D::create_z_unit(),
                Vertex3D::new(-5.0, -1.0, -55.0),
            ))
            .build(),

        asset_id,

        visible: true,
        clipping: false,
    }
}
