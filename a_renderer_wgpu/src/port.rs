use crate::adapter::RenderTargetConfig;

pub trait WgpuMidKnightPipelinePort {
    fn add_model_to_scene(
        &mut self,
        id: String,
        model: core::model::ThreeDModel,
        instances: Vec<core::model::ThreeDModelInstance>,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
    ) -> anyhow::Result<()>;
    
    fn remove_model_from_scene(&mut self, id: &str) -> anyhow::Result<()>;
    
    fn update_model(&mut self, actor: &core::model::Actor, queue: &wgpu::Queue) -> anyhow::Result<()>;

    fn update_camera_uniform(
        &mut self,
        camera: &core::model::Camera,
        queue: &wgpu::Queue,
    ) -> anyhow::Result<()>;
    
    fn render<'a>(&'a self, render_pass: &mut wgpu::RenderPass<'a>);
    
    fn get_depth_stencil_attachment(
        &self,
    ) -> Option<wgpu::RenderPassDepthStencilAttachment<'_>>;

    fn resized(
        &mut self,
        camera: &core::model::Camera,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        config: &RenderTargetConfig
    ) -> anyhow::Result<()>;

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any;
}