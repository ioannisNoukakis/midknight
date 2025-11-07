use core::port::MidKnightAssetPort;
use a_renderer_wgpu::adapter::WgpuRendererAdapter;
use a_window_glfw::GLFWWindowAdapter;

#[test]
fn should_present_on_a_glfw_surface() {
    println!("Test end-to-end GLFW + WGPU with current directory: {:?}", std::env::current_dir().unwrap());
    env_logger::init();
    const WINDOW_WIDTH: u32 = 800;
    const WINDOW_HEIGHT: u32 = 600;
    let asset_loader: Box<dyn MidKnightAssetPort> = Box::new(a_asset_loader::GeneralPurposeAssetLoader);
    let texture = asset_loader.load_asset_raw_bytes("assets/happy-tree.png").unwrap();
    let mut window = GLFWWindowAdapter::new(WINDOW_WIDTH, WINDOW_HEIGHT, "Midknight - GLFW + WGPU - E2E Test");
    let mut renderer = pollster::block_on(WgpuRendererAdapter::new(
        window.get_window_handle().into(),
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
        |device, queue, config| {
            Box::new(a_renderer_wgpu::standard_pipeline::StandardPipeline::new(
                device,
                queue,
                config,
                &texture,
            ))
        },
    )).unwrap();

    while !window.should_close() {
        window.poll_events(|_, event| {
            log::info!("{:?}", event);
        });
        let (width, height) = window.get_size();
        renderer.update(width, height, |queue, pipeline| {
            if let Some(sp) = pipeline
                .as_any_mut()
                .downcast_mut::<a_renderer_wgpu::standard_pipeline::StandardPipeline>() {
                sp.camera.aspect = width as f32 / height as f32;

                let center = cgmath::Point3::new(0.0, 0.0, 0.0);
                sp.camera.set_target(center);
                sp.camera.rotate_around(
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

                sp.update(queue);
            }
        });
        renderer.render().unwrap();
    }
}