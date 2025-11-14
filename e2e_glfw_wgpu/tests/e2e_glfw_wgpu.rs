use std::sync::{Arc, Mutex};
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
    let mut glfw_window = GLFWWindowAdapter::new(
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
        "Midknight - GLFW + WGPU - E2E Test",
    );
    let mut renderer: Box<dyn core::port::MidKnightRendererPort>;
    unsafe {
        let window_ref = &*glfw_window.window_ptr();
        renderer = Box::new(pollster::block_on(WgpuRendererAdapter::new(
            wgpu::SurfaceTargetUnsafe::from_window(window_ref).unwrap(),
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
        )).unwrap());
    }
    let resize = Arc::new(Mutex::new(None));
    let resize_clone = resize.clone();
    glfw_window.set_resize_callback(move |_, width, height| {
        *resize_clone.lock().unwrap() = Some((width as u32, height as u32));
    });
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

                core::model::ActorInstance { position, rotation }
            })
        })
        .collect::<Vec<_>>();
    let actor = core::model::Actor {
        id: "cube_actor".to_string(),
        instances,
    };
    renderer
        .add_actor_to_scene(&actor, asset_loader.load_obj("assets/cube.obj").unwrap())
        .unwrap();

    while !glfw_window.should_close() {
        if let Some((width, height)) = resize.lock().unwrap().take() {
            log::info!("Resizing to {}x{}", width, height);
            renderer.on_resize(width, height);
        }
        glfw_window.poll_events(|_, event| {
            log::info!("{:?}", event);
        });
        renderer.render().unwrap();
    }
}
