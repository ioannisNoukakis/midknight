pub struct GLFWWindowAdapter {
    glfw: glfw::Glfw,
    window: Box<glfw::PWindow>,
    events: glfw::GlfwReceiver<(f64, glfw::WindowEvent)>,
}

impl GLFWWindowAdapter {
    pub fn new(width: u32, height: u32, title: &str) -> Self {
        let mut glfw = glfw::init(glfw::fail_on_errors).unwrap();
        glfw.window_hint(glfw::WindowHint::ClientApi(glfw::ClientApiHint::NoApi));
        let (mut window, events) = glfw
            .create_window(width, height, title, glfw::WindowMode::Windowed)
            .expect("Failed to create GLFW window.");

        window.set_key_polling(true);

        Self { glfw, events, window: Box::new(window) }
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

    pub fn set_resize_callback<F>(&mut self, callback: F)
    where F: FnMut(&mut glfw::Window, i32, i32) + 'static {
        self.window.set_size_polling(true);
        self.window.set_size_callback(callback);
    }

    pub fn window_ptr(&self) -> *const glfw::PWindow {
        &*self.window as *const _
    }
}