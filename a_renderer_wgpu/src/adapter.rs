use crate::port::WgpuMidKnightPipelinePort;

#[derive(Clone, Copy, Debug)]
pub struct RenderTargetConfig {
    pub width: u32,
    pub height: u32,
    pub format: wgpu::TextureFormat,
}

pub struct WgpuRendererAdapter<'a> {
    rendering_target: RenderingTarget<'a>,
    device: wgpu::Device,
    queue: wgpu::Queue,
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

        let target_render_pass = get_render_pass(&mut self.rendering_target, &self.device)?;
        let view = get_render_pass_view(&target_render_pass);
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Render Encoder"),
            });

        {
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Render Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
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

        render_pass_additional_commands(&target_render_pass, &mut encoder);
        self.queue.submit(std::iter::once(encoder.finish()));
        render_pass_present(target_render_pass, &self.device);

        Ok(())
    }

    fn on_resize(
        &mut self,
        camera: &core::model::Camera,
        width: u32,
        height: u32,
    ) -> anyhow::Result<()> {
        let mut config = get_rendering_target_surface_config(&self.rendering_target);
        if width != config.width && height != config.height {
            config.width = width;
            config.height = height;
            update_rendering_target_config(&mut self.rendering_target, &self.device, &config);
            self.pipeline.resized(&camera, &self.device, &self.queue, &config)?;
        }
        Ok(())
    }
}

impl <'a> WgpuRendererAdapter<'a> {
    pub async fn new(
        surface_target: Option<wgpu::SurfaceTargetUnsafe>,
        in_memory_surface_target: Option<InMemorySurfaceTarget>,
        width: u32,
        height: u32,
        create_pipeline: impl Fn(
            &wgpu::Device,
            &wgpu::Queue,
            &RenderTargetConfig,
        ) -> Box<dyn WgpuMidKnightPipelinePort>,
    ) -> anyhow::Result<Self> {
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: wgpu::Backends::PRIMARY,
            ..Default::default()
        });
        if surface_target.is_none() && in_memory_surface_target.is_none() {
            return Err(anyhow::anyhow!("Specify either surface target or an in memory surface target to render to. You didn't specify either."));
        }
        if surface_target.is_some() && in_memory_surface_target.is_some() {
            return Err(anyhow::anyhow!("Either specify either surface target or an in memory surface target to render to but not both."));
        }
        let mut maybe_surface: Option<wgpu::Surface> = None;
        unsafe {
            if let Some(s) = surface_target {
                maybe_surface = Some(instance.create_surface_unsafe(s)?);
            }
        }

        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: maybe_surface.as_ref(),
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

        let rendering_target: RenderingTarget<'a> = if let Some(surface) = maybe_surface {
            RenderingTarget::WindowSurfaceRenderingTarget(WindowSurfaceRenderingTarget::new(
                surface,
                &adapter,
                &device,
                width,
                height,
            )?)
        } else if let Some(surface) = in_memory_surface_target {
            RenderingTarget::InMemoryRenderingTarget(InMemoryRenderingTarget::new(
                surface.width,
                surface.height,
                surface.callback,
            ))
        } else {
            unreachable!()
        };

        let pipeline = create_pipeline(&device, &queue, &get_rendering_target_surface_config(&rendering_target));

        Ok(Self {
            rendering_target,
            device,
            queue,
            is_surface_configured: true,
            pipeline,
        })
    }
}

enum RenderingTargetRenderPass<'a> {
    WindowSurfaceRenderPass(WindowSurfaceRenderPass),
    InMemoryRenderPass(InMemoryRenderPass<'a>),
}

struct WindowSurfaceRenderPass {
    output: wgpu::SurfaceTexture,
    view: wgpu::TextureView,
}

impl WindowSurfaceRenderPass {
    fn new(
        surface: &wgpu::Surface,
    ) -> anyhow::Result<Self> {
        let output = surface.get_current_texture()?;
        let view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        Ok(Self {
            output,
            view,
        })
    }
}

struct InMemoryRenderPass<'a> {
    output_buffer: wgpu::Buffer,
    texture: wgpu::Texture,
    texture_view: wgpu::TextureView,
    width: u32,
    height: u32,
    callback: &'a mut BufferCallback,
}

impl <'a> InMemoryRenderPass<'a> {
    fn new(target: &'a mut InMemoryRenderingTarget, device: &wgpu::Device) -> Self {
        let texture_size = target.config.width * target.config.height;

        // Create output texture
        let texture_desc = wgpu::TextureDescriptor {
            label: Some("Render Target Texture"),
            size: wgpu::Extent3d {
                width: target.config.width,
                height: target.config.height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::COPY_SRC
                | wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        };
        let texture = device.create_texture(&texture_desc);
        let texture_view = texture.create_view(&Default::default());

        // Create buffer to copy from GPU
        let u32_size = size_of::<u32>() as u32;

        let output_buffer_size = (u32_size * texture_size) as wgpu::BufferAddress;
        let output_buffer_desc = wgpu::BufferDescriptor {
            size: output_buffer_size,
            usage: wgpu::BufferUsages::COPY_DST
                // this tells wpgu that we want to read this buffer from the cpu
                | wgpu::BufferUsages::MAP_READ,
            label: None,
            mapped_at_creation: false,
        };
        let output_buffer = device.create_buffer(&output_buffer_desc);
        Self {
            output_buffer,
            texture,
            texture_view,
            width: target.config.width,
            height: target.config.height,
            callback: &mut target.on_buffer_available,
        }
    }
}

fn get_render_pass_view<'a>(render_target_pass: &'a RenderingTargetRenderPass<'_>) -> &'a wgpu::TextureView {
    match render_target_pass {
        RenderingTargetRenderPass::WindowSurfaceRenderPass(pass) => &pass.view,
        RenderingTargetRenderPass::InMemoryRenderPass(pass) => &pass.texture_view,
    }
}

fn render_pass_additional_commands(
    target_render_pass: &RenderingTargetRenderPass,
    encoder: &mut wgpu::CommandEncoder,
) {
    match target_render_pass {
        RenderingTargetRenderPass::WindowSurfaceRenderPass(_) => (),
        RenderingTargetRenderPass::InMemoryRenderPass(pass) => {
            encoder.copy_texture_to_buffer(
                wgpu::TexelCopyTextureInfo {
                    texture: &pass.texture,
                    mip_level: 0,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                wgpu::TexelCopyBufferInfo {
                    buffer: &pass.output_buffer,
                    layout: wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(4 * pass.width), // This must be a multiple of 256
                        // otherwise one has to align the buffer size the remove the extra padding...
                        rows_per_image: Some(pass.height),
                    },
                },
                wgpu::Extent3d {
                    width: pass.width,
                    height: pass.height,
                    depth_or_array_layers: 1,
                },
            );
        }
    }
}

fn render_pass_present(render_target_pass: RenderingTargetRenderPass, device: &wgpu::Device) {
    match render_target_pass {
        RenderingTargetRenderPass::WindowSurfaceRenderPass(pass) => pass.output.present(),
        RenderingTargetRenderPass::InMemoryRenderPass(pass) => {
            let buffer_slice = pass.output_buffer.slice(..);
            let (sender, receiver) = flume::bounded(1);
            buffer_slice.map_async(wgpu::MapMode::Read, move |r| sender.send(r).unwrap());
            device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
            pollster::block_on(receiver.recv_async()).unwrap().unwrap();
            {
                let view = buffer_slice.get_mapped_range();
                (pass.callback)(&view)
            }
            pass.output_buffer.unmap();
        },
    }
}

type BufferCallback = Box<dyn FnMut(&[u8]) + 'static>;

pub struct InMemorySurfaceTarget {
    width: u32,
    height: u32,
    callback: BufferCallback,
}

impl InMemorySurfaceTarget {
    pub fn new(width: u32, height: u32, callback: BufferCallback) -> anyhow::Result<Self> {
        if width % 256 != 0 {
            return Err(anyhow::anyhow!("Width must be a multiple of 256. You don't want to handle the padding yourself."));
        }

        Ok(Self {
            width,
            height,
            callback,
        })
    }
}

enum RenderingTarget <'a> {
    WindowSurfaceRenderingTarget(WindowSurfaceRenderingTarget<'a>),
    InMemoryRenderingTarget(InMemoryRenderingTarget),
}

struct WindowSurfaceRenderingTarget<'a> {
    config: wgpu::SurfaceConfiguration,
    surface: wgpu::Surface<'a>,
}

impl <'a> WindowSurfaceRenderingTarget<'a> {
    fn new(
        surface: wgpu::Surface<'a>,
        adapter: &wgpu::Adapter,
        device: &wgpu::Device,
        width: u32,
        height: u32,
    ) -> anyhow::Result<Self> {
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

        Ok(Self {
            config,
            surface,
        })
    }
}

struct InMemoryRenderingTarget {
    config: RenderTargetConfig,
    on_buffer_available: BufferCallback,
}

impl <'a> InMemoryRenderingTarget {
    fn new(
        width: u32,
        height: u32,
        callback: BufferCallback,
    ) -> Self {

        Self {
            config: RenderTargetConfig {
                width,
                height,
                format: wgpu::TextureFormat::Rgba8UnormSrgb,
            },
            on_buffer_available: callback,
        }
    }
    fn create_render_pass(&'a mut self, device: &wgpu::Device) -> InMemoryRenderPass<'a> {
        InMemoryRenderPass::new(
            self,
            device,
        )
    }
}

fn get_rendering_target_surface_config(target: &RenderingTarget<'_>) -> RenderTargetConfig {
    match target {
        RenderingTarget::InMemoryRenderingTarget(t) => t.config.clone(),
        RenderingTarget::WindowSurfaceRenderingTarget(t) => RenderTargetConfig {
            width: t.config.width,
            height: t.config.height,
            format: t.config.format,
        },
    }
}

fn get_render_pass<'a>(render_target_pass: &'a mut RenderingTarget<'_>, device: &wgpu::Device) -> anyhow::Result<RenderingTargetRenderPass<'a>> {
    match render_target_pass {
        RenderingTarget::InMemoryRenderingTarget(target) => Ok(RenderingTargetRenderPass::InMemoryRenderPass(target.create_render_pass(device))),
        RenderingTarget::WindowSurfaceRenderingTarget(target) => Ok(RenderingTargetRenderPass::WindowSurfaceRenderPass(
            WindowSurfaceRenderPass::new(&target.surface)?
        )),
    }
}

fn update_rendering_target_config(
    target: &mut RenderingTarget<'_>,
    device: &wgpu::Device,
    config: &RenderTargetConfig,
) {
    match target {
        RenderingTarget::InMemoryRenderingTarget(t) => {
            t.config = config.clone();
        },
        RenderingTarget::WindowSurfaceRenderingTarget(t) => {
            t.config.width = config.width;
            t.config.height = config.height;
            t.surface.configure(&device, &t.config);
        },
    }
}