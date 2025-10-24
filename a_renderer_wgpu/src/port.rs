pub trait MidKnightPipelinePort {
    fn render(
        &self,
        render_pass: &mut wgpu::RenderPass<'_>,
    );

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any;
}