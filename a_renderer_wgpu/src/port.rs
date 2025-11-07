pub trait MidKnightPipelinePort {
    fn render<'a>(&'a self, render_pass: &mut wgpu::RenderPass<'a>);
    
    fn get_depth_stencil_attachment(
        &self,
    ) -> Option<wgpu::RenderPassDepthStencilAttachment<'_>>;

    fn resized(&mut self, device: &wgpu::Device, config: &wgpu::SurfaceConfiguration);

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any;
}