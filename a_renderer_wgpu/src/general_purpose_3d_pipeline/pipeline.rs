use crate::general_purpose_3d_pipeline::camera;
use crate::general_purpose_3d_pipeline::model;
use crate::general_purpose_3d_pipeline::model::{ModelVertex, Vertex};
use crate::port::WgpuMidKnightPipelinePort;
use crate::texture;
use std::collections::HashMap;
use wgpu::Queue;
use wgpu::util::DeviceExt;
use crate::adapter::RenderTargetConfig;

pub struct GeneralPurpose3DPipeline {
    render_pipeline: wgpu::RenderPipeline,
    camera_uniform: camera::CameraUniform,
    camera_buffer: wgpu::Buffer,
    camera_bind_group: wgpu::BindGroup,
    depth_texture: texture::Texture,
    pub scene: HashMap<String, ObjectInScene>,
}

impl GeneralPurpose3DPipeline {
    pub fn new(
        camera: &core::model::Camera,
        device: &wgpu::Device,
        config: &RenderTargetConfig,
    ) -> Self {
        let depth_texture =
            crate::texture::Texture::create_depth_texture(&device, &config, "depth_texture");
        let texture_bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            multisampled: false,
                            view_dimension: wgpu::TextureViewDimension::D2,
                            sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 1,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        // This should match the filterable field of the
                        // corresponding Texture entry above.
                        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                        count: None,
                    },
                ],
                label: Some("texture_bind_group_layout"),
            });

        let mut camera_uniform = camera::CameraUniform::new();
        camera_uniform.update_view_proj(&camera);

        let camera_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Camera Buffer"),
            contents: bytemuck::cast_slice(&[camera_uniform]),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let camera_bind_group_layout =
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
                label: Some("camera_bind_group_layout"),
            });
        let camera_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            layout: &camera_bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: camera_buffer.as_entire_binding(), //shorthand for using the whole buffer as BindingResource::Buffer
            }],
            label: Some("camera_bind_group"),
        });

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
        });

        let render_pipeline_layout =
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("Render Pipeline Layout"),
                bind_group_layouts: &[&texture_bind_group_layout, &camera_bind_group_layout],
                push_constant_ranges: &[],
            });

        let render_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Render Pipeline"),
            layout: Some(&render_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[model::ModelVertex::desc(), InstanceRaw::desc()],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: config.format,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: None, //Some(wgpu::Face::Back),
                // Setting this to anything other than Fill requires Features::NON_FILL_POLYGON_MODE
                polygon_mode: wgpu::PolygonMode::Fill,
                // Requires Features::DEPTH_CLIP_CONTROL
                unclipped_depth: false,
                // Requires Features::CONSERVATIVE_RASTERIZATION
                conservative: false,
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: texture::Texture::DEPTH_FORMAT,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::Less,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview: None,
            cache: None,
        });

        Self {
            render_pipeline,
            camera_uniform,
            camera_buffer,
            camera_bind_group,
            depth_texture,
            scene: HashMap::new(),
        }
    }
}

impl WgpuMidKnightPipelinePort for GeneralPurpose3DPipeline {
    fn add_model_to_scene(
        &mut self,
        id: String,
        model: core::model::ThreeDModel,
        instances: Vec<core::model::ThreeDModelInstance>,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
    ) -> anyhow::Result<()> {
        let meshes = model
            .meshes
            .into_iter()
            .map(|mesh| {
                let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some(&format!("{} Vertex Buffer", id)),
                    contents: bytemuck::cast_slice(
                        &mesh
                            .vertices
                            .into_iter()
                            .map(|it| ModelVertex::from_domain(&it))
                            .collect::<Vec<_>>(),
                    ),
                    usage: wgpu::BufferUsages::VERTEX,
                });
                let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some(&format!("{} Index Buffer", id)),
                    contents: bytemuck::cast_slice(&mesh.indices),
                    usage: wgpu::BufferUsages::INDEX,
                });
                model::Mesh {
                    name: mesh.name,
                    vertex_buffer,
                    index_buffer,
                    num_elements: mesh.indices.len() as u32,
                    material: mesh.material_index as usize,
                }
            })
            .collect::<Vec<_>>();
        let instance_data = instances
            .iter()
            .map(|it| Instance::from_domain(it).to_raw())
            .collect::<Vec<_>>();
        let instance_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some(format!("{} Instance Buffer", id).as_str()),
            contents: bytemuck::cast_slice(&instance_data),
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        });
        let mut materials: Vec<model::Material> = vec![];
        for material in &model.materials {
            let diffuse_texture = texture::Texture::from_bytes(
                device,
                queue,
                &material.diffuse,
                &format!("{} Diffuse Texture", material.name),
            )?;
            let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                layout: &self.render_pipeline.get_bind_group_layout(0),
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&diffuse_texture.view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&diffuse_texture.sampler),
                    },
                ],
                label: None,
            });
            materials.push(model::Material {
                name: material.name.clone(),
                diffuse_texture,
                bind_group,
            });
        }
        let model = model::Model { meshes, materials };
        self.scene.insert(
            id,
            ObjectInScene {
                model,
                instance_buffer,
                num_instances: instances.len() as u32,
            },
        );

        Ok(())
    }

    fn remove_model_from_scene(&mut self, id: &str) -> anyhow::Result<()> {
        // FIXME: Debug log if not found
        self.scene.remove(id);
        Ok(())
    }

    fn update_model(&mut self, actor: &core::model::Actor, queue: &wgpu::Queue) -> anyhow::Result<()> {
        // FIXME: Debug log if not found
        if let Some(object) = self.scene.get_mut(&actor.id) {
            let instance_data = actor
                .instances
                .iter()
                .map(|it| Instance::from_domain(&it.to_model_instance()).to_raw())
                .collect::<Vec<_>>();
            queue.write_buffer(
                &object.instance_buffer,
                0,
                bytemuck::cast_slice(&instance_data),
            );
            object.num_instances = instance_data.len() as u32;
        }
        Ok(())
    }

    fn update_camera_uniform(&mut self, camera: &core::model::Camera, queue: &Queue) -> anyhow::Result<()> {
        self.camera_uniform.update_view_proj(&camera);
        queue.write_buffer(
            &self.camera_buffer,
            0,
            bytemuck::cast_slice(&[self.camera_uniform]),
        );
        Ok(())
    }

    fn render<'a>(&'a self, render_pass: &mut wgpu::RenderPass<'a>) {
        use model::DrawModel;
        render_pass.set_pipeline(&self.render_pipeline);
        for (_, object) in &self.scene {
            render_pass.set_vertex_buffer(1, object.instance_buffer.slice(..));
            render_pass.draw_model_instanced(
                &object.model,
                0..object.num_instances,
                &self.camera_bind_group,
            );
        }
    }

    fn get_depth_stencil_attachment(&self) -> Option<wgpu::RenderPassDepthStencilAttachment<'_>> {
        Some(wgpu::RenderPassDepthStencilAttachment {
            view: &self.depth_texture.view,
            depth_ops: Some(wgpu::Operations {
                load: wgpu::LoadOp::Clear(1.0),
                store: wgpu::StoreOp::Store,
            }),
            stencil_ops: None,
        })
    }

    fn resized(
        &mut self,
        camera: &core::model::Camera,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        config: &RenderTargetConfig
    ) -> anyhow::Result<()> {
        self.depth_texture =
            texture::Texture::create_depth_texture(&device, &config, "depth_texture");
        self.update_camera_uniform(camera, queue)?;
        Ok(())
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

pub struct ObjectInScene {
    model: model::Model,
    instance_buffer: wgpu::Buffer,
    num_instances: u32,
}

pub struct Instance {
    position: cgmath::Vector3<f32>,
    rotation: cgmath::Quaternion<f32>,
}

impl Instance {
    fn from_domain(instance: &core::model::ThreeDModelInstance) -> Self {
        Self {
            position: instance.position,
            rotation: instance.rotation,
        }
    }

    fn to_raw(&self) -> InstanceRaw {
        InstanceRaw {
            model: (cgmath::Matrix4::from_translation(self.position)
                * cgmath::Matrix4::from(self.rotation))
            .into(),
        }
    }
}

#[repr(C)]
#[derive(Copy, Clone)]
struct InstanceRaw {
    model: [[f32; 4]; 4],
}

impl InstanceRaw {
    fn desc() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<InstanceRaw>() as wgpu::BufferAddress,
            // We need to switch from using a step mode of Vertex to Instance
            // This means that our shaders will only change to use the next
            // instance when the shader starts processing a new instance
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &[
                // A mat4 takes up 4 vertex slots as it is technically 4 vec4s. We need to define a slot
                // for each vec4. We'll have to reassemble the mat4 in the shader.
                wgpu::VertexAttribute {
                    offset: 0,
                    // While our vertex shader only uses locations 0, and 1 now, in later tutorials, we'll
                    // be using 2, 3, and 4, for Vertex. We'll start at slot 5, not conflict with them later
                    shader_location: 5,
                    format: wgpu::VertexFormat::Float32x4,
                },
                wgpu::VertexAttribute {
                    offset: std::mem::size_of::<[f32; 4]>() as wgpu::BufferAddress,
                    shader_location: 6,
                    format: wgpu::VertexFormat::Float32x4,
                },
                wgpu::VertexAttribute {
                    offset: std::mem::size_of::<[f32; 8]>() as wgpu::BufferAddress,
                    shader_location: 7,
                    format: wgpu::VertexFormat::Float32x4,
                },
                wgpu::VertexAttribute {
                    offset: std::mem::size_of::<[f32; 12]>() as wgpu::BufferAddress,
                    shader_location: 8,
                    format: wgpu::VertexFormat::Float32x4,
                },
            ],
        }
    }
}

unsafe impl bytemuck::Pod for InstanceRaw {}
unsafe impl bytemuck::Zeroable for InstanceRaw {}
