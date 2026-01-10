use a_renderer_wgpu::adapter::{InMemorySurfaceTarget, WgpuRendererAdapter};
use a_window_glfw::GLFWWindowAdapter;
use core::port::MidKnightAssetPort;
use image::{ColorType, Rgb, RgbImage};
use std::fs::File;
use std::io::BufWriter;
use std::path::Path;
use std::sync::{Arc, Mutex};

const NUM_INSTANCES_PER_ROW: u32 = 10;
const SPACE_BETWEEN: f32 = 3.0;

#[test]
fn should_present_to_in_memory_buffer() {
    const WINDOW_WIDTH: u32 = 1024;
    const WINDOW_HEIGHT: u32 = 1024;
    let asset_loader: Box<dyn MidKnightAssetPort> =
        Box::new(a_asset_loader::GeneralPurposeAssetLoader);
    let mut camera = core::model::Camera {
        position: (0.0, 40.0, 0.0).into(),
        orientation: cgmath::Quaternion::new(1.0, 0.0, 0.0, 0.0),
        aspect: WINDOW_WIDTH as f32 / WINDOW_HEIGHT as f32,
        fovy: 45.0,
        znear: 0.1,
        zfar: 100.0,
    };
    camera.rotate_on_self(cgmath::Vector3::unit_x(), -90.0f32.to_radians());
    let output_path = Path::new("output/should_present_to_in_memory_buffer__actual.png");
    let mut renderer: Box<dyn core::port::MidKnightRendererPort> = Box::new(pollster::block_on(WgpuRendererAdapter::new(
        None,
        Some(InMemorySurfaceTarget::new(
            WINDOW_WIDTH,
            WINDOW_HEIGHT,
            Box::new(move |view| {
                let mut texture_data = Vec::<u8>::with_capacity(WINDOW_WIDTH as usize * WINDOW_HEIGHT as usize * 4 as usize);
                texture_data.extend_from_slice(&view[..]);
                image::save_buffer(output_path, &texture_data[..], WINDOW_WIDTH, WINDOW_HEIGHT, ColorType::Rgba8).unwrap();
            })
        ).unwrap()),
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
        |device, _, config| {
            Box::new(a_renderer_wgpu::general_purpose_3d_pipeline::pipeline::GeneralPurpose3DPipeline::new(
                &camera,
                device,
                config,
            ))
        },
    )).unwrap());
    let instances = get_instances(10.0, 0.005);
    let actor = core::model::Actor::new("cube_actor", instances);
    renderer
        .add_actor_to_scene(&actor, asset_loader.load_obj("assets/cube.obj").unwrap())
        .unwrap();
    renderer.update_camera(&camera).unwrap();
    renderer.render().unwrap();
}

#[test]
fn should_present_on_a_glfw_surface() {
    const WINDOW_WIDTH: u32 = 800;
    const WINDOW_HEIGHT: u32 = 600;
    println!(
        "Test end-to-end GLFW + WGPU with current directory: {:?}",
        std::env::current_dir().unwrap()
    );
    env_logger::init();
    let asset_loader: Box<dyn MidKnightAssetPort> =
        Box::new(a_asset_loader::GeneralPurposeAssetLoader);
    let mut glfw_window = GLFWWindowAdapter::new(
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
        "Midknight - GLFW + WGPU - E2E Test",
    );
    let mut camera = core::model::Camera {
        position: (0.0, 8.0, 40.0).into(),
        orientation: cgmath::Quaternion::new(1.0, 0.0, 0.0, 0.0),
        aspect: WINDOW_WIDTH as f32 / WINDOW_HEIGHT as f32,
        fovy: 45.0,
        znear: 0.1,
        zfar: 100.0,
    };
    camera.rotate_on_self(cgmath::Vector3::unit_x(), -15.0f32.to_radians());
    let mut renderer: Box<dyn core::port::MidKnightRendererPort>;
    unsafe {
        let window_ref = &*glfw_window.window_ptr();
        renderer = Box::new(pollster::block_on(WgpuRendererAdapter::new(
            Some(wgpu::SurfaceTargetUnsafe::from_window(window_ref).unwrap()),
            None,
            WINDOW_WIDTH,
            WINDOW_HEIGHT,
            |device, _, config| {
                Box::new(a_renderer_wgpu::general_purpose_3d_pipeline::pipeline::GeneralPurpose3DPipeline::new(
                    &camera,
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
    let mut actor = core::model::Actor::new("cube_actor", instances);
    renderer
        .add_actor_to_scene(&actor, asset_loader.load_obj("assets/cube.obj").unwrap())
        .unwrap();

    let mut last_frame_time = std::time::Instant::now();
    let mut time_accumulator: f32 = 0.0;
    camera.rotate_on_self(cgmath::Vector3::unit_x(), -15.0f32.to_radians());
    while !glfw_window.should_close() {
        if let Some((width, height)) = resize.lock().unwrap().take() {
            log::info!("Resizing to {}x{}", width, height);
            camera.aspect = width as f32 / height as f32;
            renderer.on_resize(&camera, width, height).unwrap();
        }
        glfw_window.poll_events(|_, event| {
            log::info!("{:?}", event);
        });
        let current_frame_time = std::time::Instant::now();
        time_accumulator += (current_frame_time - last_frame_time).as_millis() as f32;
        actor.update_instances(get_instances(time_accumulator, 0.005));
        renderer.update_actor(&actor).unwrap();
        camera.rotate_around(
            cgmath::Point3::new(0.0, 0.0, 0.0),
            cgmath::Vector3::unit_y(),
            0.5f32.to_radians(),
        );
        renderer.update_camera(&camera).unwrap();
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

                let position = cgmath::Vector3 {
                    x,
                    y: (time * speed + z + x).sin() * 2.0,
                    z,
                };

                let rotation = cgmath::Quaternion::new(1.0, 0.0, 0.0, 0.0);

                core::model::ActorInstance { position, rotation }
            })
        })
        .collect::<Vec<_>>();
    instances
}
