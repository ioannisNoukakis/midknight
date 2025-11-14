use a_renderer_wgpu::adapter::WgpuRendererAdapter;
use a_renderer_wgpu::general_purpose_3d_pipeline::camera;
use a_window_glfw::GLFWWindowAdapter;
use cgmath::prelude::*;
use cgmath::Quaternion;
use core::port::MidKnightAssetPort;
use std::sync::{Arc, Mutex};

const NUM_INSTANCES_PER_ROW: u32 = 10;
const SPACE_BETWEEN: f32 = 3.0;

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
    let instances = get_instances(10.0, 0.005);
    let mut actor = core::model::Actor::new(
        "cube_actor",
        instances
    );
    renderer
        .add_actor_to_scene(&actor, asset_loader.load_obj("assets/cube.obj").unwrap())
        .unwrap();

    let mut last_frame_time = std::time::Instant::now();
    let mut time_accumulator: f32 = 0.0;
    while !glfw_window.should_close() {
        if let Some((width, height)) = resize.lock().unwrap().take() {
            log::info!("Resizing to {}x{}", width, height);
            renderer.on_resize(width, height);
        }
        glfw_window.poll_events(|_, event| {
            log::info!("{:?}", event);
        });
        let current_frame_time = std::time::Instant::now();
        time_accumulator += (current_frame_time - last_frame_time).as_millis() as f32;
        actor.update_instances(get_instances(
            time_accumulator,
            0.005,
        ));
        renderer.update_actor(&actor).unwrap();
        renderer.render().unwrap();
        last_frame_time = current_frame_time;
    }
}

fn get_instances(time: f32, speed: f32) -> Vec<core::model::ActorInstance> {
    let instances = (0..NUM_INSTANCES_PER_ROW)
        .flat_map(|z| {
            (0..NUM_INSTANCES_PER_ROW).map(move |x| {
                let x = SPACE_BETWEEN * (x as f32 - NUM_INSTANCES_PER_ROW as f32 / 2.0);
                let z = SPACE_BETWEEN * (z as f32 - NUM_INSTANCES_PER_ROW as f32 / 2.0);

                let position = cgmath::Vector3 { x, y: (time * speed + z + x).sin()*2.0, z };

                let rotation = Quaternion::new(1.0, 0.0, 0.0, 0.0);

                core::model::ActorInstance { position, rotation }
            })
        })
        .collect::<Vec<_>>();
    instances
}
