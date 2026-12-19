use crate::d1::Demo1;
use crate::d1m2d::{create_2d_axes, create_2d_crosshairs};
use crate::d1m3d::{create_3d_axes, create_3d_cuboid_1, create_3d_cuboid_wall_2, create_3d_enclosing_box};
use engine::graphics::camera::Camera;
use engine::graphics::storage::Models;
use engine::input::UserInput;
use engine::support::logger::log;
use engine::support::logger::log_level::LogLevel;
use engine::support::timing::EngineTiming;
use engine::window::api::mouse::hide::hide_mouse;
use engine::WorldController;
use std::sync::{Arc, Mutex};
use crate::d1a3d::{create_3d_concrete_column_asset, create_3d_concrete_floor_asset, create_3d_concrete_room_asset, create_3d_concrete_wall_asset, create_3d_pyramid_asset, create_3d_quad_asset, create_3d_triangle_asset};
use crate::d1o3d::{create_object_concrete_column1, create_object_concrete_column2, create_object_concrete_column3, create_object_concrete_column4, create_object_concrete_column5, create_object_concrete_floor1, create_object_concrete_room1, create_object_concrete_wall1, create_object_pyramid1, create_object_quad1, create_object_triangle1};
use crate::d1ui::main_menu;

pub static M2D_XY_PURPLE: &str = "1-2d-xy-purple";
pub static M2D_X_HORIZ: &str = "2-2d-x-horizontal";
pub static M2D_Y_VERT: &str = "2-2d-y-vertical";
pub static M2D_CROSSHAIRS: &str = "999-2d-crosshairs";

pub static M3D_3D_AXES: &str = "4-3d-axes";
pub static M3D_3D_CUBOID_1: &str = "6-3d-cuboid-1";
pub static M3D_3D_CUBOID_WALL: &str = "6-3d-cuboid-wall-2";
pub static M3D_3D_CUBOID_ENCLOSING: &str= "6-3d-cuboid-enclosing";

impl WorldController for Demo1 {
    fn initialize_world_helper(&self, camera: &Camera, models: &mut Models) {
        /* initial states */
        hide_mouse();

        /* 2d */
        models.g2d.attach(M2D_XY_PURPLE, create_2d_axes(&camera));
        models.g2d.attach(M2D_CROSSHAIRS, create_2d_crosshairs(&camera));
        
        /* add ui and disable them */
        models.ui.add(1, main_menu(camera));
        models.ui.deactivate();

        //context.g2d.attach(M2D_X_HORIZ, create_2d_grid_x_lines(&context.camera));
        //context.g2d.attach(M2D_Y_VERT, create_2d_grid_y_lines(&context.camera));

        /* 3d primitives */
        models.g3d.attach(M3D_3D_AXES, create_3d_axes());
        models.g3d.attach(M3D_3D_CUBOID_1, create_3d_cuboid_1());
        models.g3d.attach(M3D_3D_CUBOID_WALL, create_3d_cuboid_wall_2());
        models.g3d.attach(M3D_3D_CUBOID_ENCLOSING, create_3d_enclosing_box());

        /* load assets */
        models.g3d.attach_asset(create_3d_triangle_asset());        // asset.id=9000
        models.g3d.attach_asset(create_3d_quad_asset());            // asset.id=9001
        models.g3d.attach_asset(create_3d_pyramid_asset());         // asset.id=9002
        models.g3d.attach_asset(create_3d_concrete_wall_asset());   // asset.id=9003
        models.g3d.attach_asset(create_3d_concrete_floor_asset());  // asset.id=9004
        models.g3d.attach_asset(create_3d_concrete_room_asset());   // asset.id=9005
        models.g3d.attach_asset(create_3d_concrete_column_asset()); // asset.id=9006
        
        /* create objects, referencing assets */
        models.g3d.attach_object(create_object_triangle1(9000));
        models.g3d.attach_object(create_object_quad1(9001));
        models.g3d.attach_object(create_object_pyramid1(9002));
        models.g3d.attach_object(create_object_concrete_wall1(9003));
        models.g3d.attach_object(create_object_concrete_floor1(9004));
        models.g3d.attach_object(create_object_concrete_room1(9005));
        models.g3d.attach_object(create_object_concrete_column1(9006));
        models.g3d.attach_object(create_object_concrete_column2(9006));
        models.g3d.attach_object(create_object_concrete_column3(9006));
        models.g3d.attach_object(create_object_concrete_column4(9006));
        models.g3d.attach_object(create_object_concrete_column5(9006));
    }

    fn update_world_helper(
        &self,
        input: Arc<Mutex<UserInput>>,
        camera: &Camera,
        timing: &mut EngineTiming,
        models: &mut Models,
    ) {
        match input.clone().lock() {
            Ok(uin) => {
                /* gather some variables */
                let ccd = camera.screen.current_client_dimensions.clone();

                /* handle window resize for grid */
                if uin.screen_resized {
                    models.g2d.update(M2D_XY_PURPLE, |e| *e = create_2d_axes(&camera));
                    models.g2d.update(M2D_CROSSHAIRS, |e| *e = create_2d_crosshairs(&camera));

                    models.ui.resize(&camera.screen, &mut models.g2d);

                    //models.g2d.update(M2D_X_HORIZ, |e| *e = create_2d_grid_x_lines(&camera));
                    //models.g2d.update(M2D_Y_VERT, |e| *e = create_2d_grid_y_lines(&camera));

                    log(LogLevel::Debug, &|| { String::from(format!("window size changed ({}x{}); 2d storage count is [{}]", ccd.width, ccd.height, models.g2d.count())) });
                }
            }
            Err(_) => {
                panic!("todo: handle mutex lock failure")
            }
        }

        timing.first_frame_rendered = true;
        timing.frame_count += 1;
    }
}
