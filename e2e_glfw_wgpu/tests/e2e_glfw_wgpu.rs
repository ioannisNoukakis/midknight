use a_renderer_wgpu::adapter::WgpuRendererAdapter;
use a_window_glfw::GLFWWindowAdapter;

#[test]
fn should_present_on_a_glfw_surface() {
    println!("Test end-to-end GLFW + WGPU");
    env_logger::init();
    let mut window = GLFWWindowAdapter::new(300, 200, "Midknight - GLFW + WGPU - E2E Test");
    let mut renderer = pollster::block_on(WgpuRendererAdapter::new(
        window.get_window_handle().into(),
        300,
        200,
    )).unwrap();

    while !window.should_close() {
        window.poll_events(|_, event| {
            log::info!("{:?}", event);
        });
        renderer.render().unwrap();
    }
}