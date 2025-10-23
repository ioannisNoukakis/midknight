pub trait MidKnightPipelinePort {
    fn render(
        &self,
        render_pass: &mut wgpu::RenderPass<'_>,
    );
}