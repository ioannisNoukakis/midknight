use std::sync::Arc;
use glfw::{ClientApiHint, WindowHint};

pub struct GLFWWindowAdapter {
    glfw: glfw::Glfw,
    window: Arc<glfw::PWindow>,
    events: glfw::GlfwReceiver<(f64, glfw::WindowEvent)>,
}

impl GLFWWindowAdapter {
    pub fn new(width: u32, height: u32, title: &str) -> Self {
        let mut glfw = glfw::init(glfw::fail_on_errors).unwrap();
        glfw.window_hint(WindowHint::ClientApi(ClientApiHint::NoApi));
        let (mut window, events) = glfw
            .create_window(width, height, title, glfw::WindowMode::Windowed)
            .expect("Failed to create GLFW window.");

        window.set_key_polling(true);

        Self { glfw, events, window: Arc::new(window) }
    }

    pub fn should_close(&self) -> bool {
        self.window.should_close()
    }

    pub fn poll_events<F>(&mut self, handle_event: F) where F: Fn(&glfw::Window, glfw::WindowEvent) {
        self.glfw.poll_events();
        for (_, event) in glfw::flush_messages(&self.events) {
            handle_event(&self.window, event);
        }
    }

    pub fn get_size(&self) -> (u32, u32) {
        let (width, height) = self.window.get_size();
        (width as u32, height as u32)
    }

    pub fn get_window_handle(&self) -> Arc<glfw::PWindow> {
        self.window.clone()
    }
}