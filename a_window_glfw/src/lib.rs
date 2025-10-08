use glfw::{ClientApiHint, WindowHint};

pub struct Window {
    glfw: glfw::Glfw,
    window: glfw::PWindow,
}

impl Window {
    pub fn new(width: u32, height: u32, title: &str) -> Self {
        let mut glfw = glfw::init(glfw::fail_on_errors).unwrap();
        glfw.window_hint(WindowHint::ClientApi(ClientApiHint::NoApi));
        let (window, _) = glfw
            .create_window(width, height, title, glfw::WindowMode::Windowed)
            .expect("Failed to create GLFW window.");

        Self { glfw, window }
    }

    pub fn should_close(&self) -> bool {
        self.window.should_close()
    }
}