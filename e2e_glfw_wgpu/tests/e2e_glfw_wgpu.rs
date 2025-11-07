use a_renderer_wgpu::adapter::WgpuRendererAdapter;
use a_renderer_wgpu::general_purpose_3d_pipeline::camera;
use a_window_glfw::GLFWWindowAdapter;
use cgmath::prelude::*;
use core::port::MidKnightAssetPort;

#[test]
fn should_present_on_a_glfw_surface() {
    println!(
        "Test end-to-end GLFW + WGPU with current directory: {:?}",
        std::env::current_dir().unwrap()
    );
    env_logger::init();
    const WINDOW_WIDTH: u32 = 800;
    const WINDOW_HEIGHT: u32 = 600;
    let asset_loader: Box<dyn MidKnightAssetPort> =
        Box::new(a_asset_loader::GeneralPurposeAssetLoader);
    //let texture = asset_loader.load_asset_raw_bytes("assets/happy-tree.png").unwrap();
    let model = asset_loader.load_obj("assets/cube.obj").unwrap();
    let mut window = GLFWWindowAdapter::new(
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
        "Midknight - GLFW + WGPU - E2E Test",
    );
    let mut renderer = pollster::block_on(WgpuRendererAdapter::new(
        window.get_window_handle().into(),
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
        |device, _, config| {
            Box::new(a_renderer_wgpu::general_purpose_3d_pipeline::pipeline::GeneralPurpose3DPipeline::new(
                camera::Camera {
                    position: (0.0, 8.0, 40.0).into(),
                    orientation: cgmath::Quaternion::new(1.0, 0.0, 0.0, 0.0),
                    aspect: config.width as f32 / config.height as f32,
                    fovy: 45.0,
                    znear: 0.1,
                    zfar: 100.0,
                },
                device,
                config,
            ))
        },
    )).unwrap();
    const NUM_INSTANCES_PER_ROW: u32 = 10;
    const SPACE_BETWEEN: f32 = 3.0;
    let instances = (0..NUM_INSTANCES_PER_ROW)
        .flat_map(|z| {
            (0..NUM_INSTANCES_PER_ROW).map(move |x| {
                let x = SPACE_BETWEEN * (x as f32 - NUM_INSTANCES_PER_ROW as f32 / 2.0);
                let z = SPACE_BETWEEN * (z as f32 - NUM_INSTANCES_PER_ROW as f32 / 2.0);

                let position = cgmath::Vector3 { x, y: 0.0, z };

                let rotation = if position.is_zero() {
                    cgmath::Quaternion::from_axis_angle(cgmath::Vector3::unit_z(), cgmath::Deg(0.0))
                } else {
                    cgmath::Quaternion::from_axis_angle(position.normalize(), cgmath::Deg(45.0))
                };

                core::model::ThreeDModelInstance { position, rotation }
            })
        })
        .collect::<Vec<_>>();
    renderer.modify(|device, queue, pipeline| {
        if let Some(gp3dp) = pipeline
            .as_any_mut()
            .downcast_mut::<a_renderer_wgpu::general_purpose_3d_pipeline::pipeline::GeneralPurpose3DPipeline>() {
            gp3dp.add_object_to_scene(1, model, instances, device, queue).unwrap();
        }
    });

    while !window.should_close() {
        window.poll_events(|_, event| {
            log::info!("{:?}", event);
        });
        let (width, height) = window.get_size();
        renderer.update(width, height, |queue, pipeline| {
            if let Some(gp3dp) = pipeline
                .as_any_mut()
                .downcast_mut::<a_renderer_wgpu::general_purpose_3d_pipeline::pipeline::GeneralPurpose3DPipeline>() {
                gp3dp.camera.aspect = width as f32 / height as f32;

                let center = cgmath::Point3::new(0.0, 0.0, 0.0);
                gp3dp.camera.set_target(center);
                gp3dp.camera.rotate_around(
                    center,
                    cgmath::Vector3::unit_y(),
                    0.5f32.to_radians(),
                );
                //sp.camera.rotate_around(
                //    center,
                //    cgmath::Vector3::unit_x(),
                //    0.5f32.to_radians(),
                //);
                //sp.camera.rotate_on_self(
                //    cgmath::Vector3::unit_y(),
                //    3.5f32.to_radians(),
                //);

                gp3dp.update(queue);
            }
        });
        renderer.render().unwrap();
    }
}
