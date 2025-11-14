use crate::port::WgpuMidKnightPipelinePort;

pub struct WgpuRendererAdapter<'a> {
    surface: wgpu::Surface<'a>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    is_surface_configured: bool,
    pipeline: Box<dyn WgpuMidKnightPipelinePort>,
}

impl <'a> core::port::MidKnightRendererPort for WgpuRendererAdapter<'a> {
    fn add_actor_to_scene(&mut self, actor: &core::model::Actor, model: core::model::ThreeDModel) -> anyhow::Result<()> {
        self.pipeline.add_model_to_scene(
            actor.id.clone(),
            model,
            actor.instances.iter().map(|it| it.to_model_instance()).collect(),
            &self.device,
            &self.queue,
        )?;
        Ok(())
    }

    fn remove_actor_from_scene(&mut self, actor_id: &str) -> anyhow::Result<()> {
        self.pipeline.remove_model_from_scene(actor_id)?;
        Ok(())
    }

    fn update_actor(&mut self, actor: &core::model::Actor) -> anyhow::Result<()> {
        self.pipeline.update_model(actor, &self.queue)?;
        Ok(())
    }

    fn update_camera(&mut self, camera: &core::model::Camera) -> anyhow::Result<()> {
        self.pipeline.update_camera_uniform(camera, &self.queue)?;
        Ok(())
    }

    fn render(&mut self) -> anyhow::Result<()> {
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

    fn on_resize(
        &mut self,
        camera: &core::model::Camera,
        width: u32,
        height: u32,
    ) -> anyhow::Result<()> {
        if width != self.config.width && height != self.config.height {
            self.config.width = width;
            self.config.height = height;
            self.surface.configure(&self.device, &self.config);
            self.pipeline.resized(&camera, &self.device, &self.queue, &self.config)?;
        }
        Ok(())
    }
}

impl <'a> WgpuRendererAdapter<'a> {
    pub async fn new(
        surface_target: wgpu::SurfaceTargetUnsafe,
        width: u32,
        height: u32,
        create_pipeline: impl Fn(
            &wgpu::Device,
            &wgpu::Queue,
            &wgpu::SurfaceConfiguration,
        ) -> Box<dyn WgpuMidKnightPipelinePort>,
    ) -> anyhow::Result<Self> {
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: wgpu::Backends::PRIMARY,
            ..Default::default()
        });

        let surface;
        unsafe {
            surface = instance.create_surface_unsafe(surface_target)?;
        }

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
}
