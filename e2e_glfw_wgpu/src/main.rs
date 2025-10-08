use a_window_glfw::Window;

fn main() {
    println!("Test end-to-end GLFW + WGPU");
    let window = Window::new(300, 200, "Midknight - GLFW + WGPU - E2E Test");

    while !window.should_close() {

    }
}
