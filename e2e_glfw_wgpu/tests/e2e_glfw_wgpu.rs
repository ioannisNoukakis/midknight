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
        |device, queue, surface_format| {
            Box::new(a_renderer_wgpu::standard_pipeline::StandardPipeline::new(
                device,
                queue,
                surface_format,
                &texture
            ))
        },
    )).unwrap();

    while !window.should_close() {
        window.poll_events(|_, event| {
            log::info!("{:?}", event);
        });
        renderer.render().unwrap();
    }
}