use crate::port::MidKnightPipelinePort;

pub struct WgpuRendererAdapter {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    is_surface_configured: bool,
    pipeline: Box<dyn MidKnightPipelinePort>,
}

impl WgpuRendererAdapter {
    pub async fn new(
        p_window: wgpu::SurfaceTarget<'static>,
        width: u32,
        height: u32,
        create_pipeline: impl Fn(
            &wgpu::Device,
            &wgpu::Queue,
            &wgpu::SurfaceConfiguration,
        ) -> Box<dyn MidKnightPipelinePort>,
    ) -> anyhow::Result<Self> {
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: wgpu::Backends::PRIMARY,
            ..Default::default()
        });

        let surface = instance.create_surface(p_window)?;

        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            })
            .await?;

        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: None,
                required_features: wgpu::Features::empty(),
                experimental_features: wgpu::ExperimentalFeatures::disabled(),
                required_limits: wgpu::Limits::default(),
                memory_hints: Default::default(),
                trace: wgpu::Trace::Off,
            })
            .await?;

        let surface_caps = surface.get_capabilities(&adapter);

        let surface_format = surface_caps
            .formats
            .iter()
            .find(|f| f.is_srgb())
            .copied()
            .unwrap_or(surface_caps.formats[0]);
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width,
            height,
            present_mode: wgpu::PresentMode::Fifo, // Vsync
            alpha_mode: surface_caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);

        let pipeline = create_pipeline(&device, &queue, &config);

        Ok(Self {
            surface,
            device,
            queue,
            config,
            is_surface_configured: true,
            pipeline,
        })
    }

    pub fn update(
        &mut self,
        width: u32,
        height: u32,
        pipeline_update_fn: impl FnOnce(&wgpu::Queue, &mut Box<dyn MidKnightPipelinePort>),
    ) {
        if width != self.config.width && height != self.config.height {
            self.config.width = width;
            self.config.height = height;
            self.surface.configure(&self.device, &self.config);
            self.pipeline.resized(&self.device, &self.config);
        }
        pipeline_update_fn(&self.queue, &mut self.pipeline);
    }

    pub fn render(&mut self) -> anyhow::Result<()> {
        if !self.is_surface_configured {
            return Ok(());
        }

        let output = self.surface.get_current_texture()?;
        let view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Render Encoder"),
            });

        {
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Render Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.0,
                            g: 0.0,
                            b: 0.0,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: self.pipeline.get_depth_stencil_attachment(),
                occlusion_query_set: None,
                timestamp_writes: None,
            });

            self.pipeline.render(&mut render_pass)
        }

        // submit will accept anything that implements IntoIter
        self.queue.submit(std::iter::once(encoder.finish()));
        output.present();

        Ok(())
    }

    pub fn modify(
        &mut self,
        modify_instance_fn: impl FnOnce(&wgpu::Device, &wgpu::Queue, &mut Box<dyn MidKnightPipelinePort>),
    ) {
        modify_instance_fn(&self.device, &self.queue, &mut self.pipeline);
    }
}
