//! Drawing the 3D view with wgpu into a texture that the interface then shows.
//!
//! One frame is: a shadow map from the key light, the scene in high dynamic range with 4x
//! anti-aliasing, a bloom chain for whatever is brighter than white, and a tone-mapped copy for
//! the screen. The whole board is one vertex buffer and the copper traces another, so a frame
//! is a handful of draw calls however many parts there are, which keeps integrated graphics
//! comfortable.

use super::mesh::Vertex;
use bytemuck::{Pod, Zeroable};
use eframe::egui_wgpu::{self, wgpu};
use wgpu::util::DeviceExt;

const HDR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
const OUTPUT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
const SHADOW_SIZE: u32 = 2048;
const BLOOM_LEVELS: usize = 5;
const SAMPLES: u32 = 4;

/// The uniform block of `scene.wgsl`, field for field.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Globals {
    pub view_proj: [f32; 16],
    pub light_view_proj: [f32; 16],
    pub camera_pos: [f32; 4],
    pub light_dir: [f32; 4],
    pub light_color: [f32; 4],
    pub params: [f32; 4],
    pub fog: [f32; 4],
    pub counts: [u32; 4],
    pub lights_pos: [[f32; 4]; 16],
    pub lights_col: [[f32; 4]; 16],
    pub hot: [[f32; 4]; 32],
    pub parts: [[f32; 4]; 256],
    pub rise: [[f32; 4]; 256],
    pub spots: [[f32; 4]; 64],
}

struct Mesh {
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
    opaque: u32,
    /// The see-through triangles follow the solid ones in the same index buffer.
    transparent: u32,
}

/// A buffer that is written every frame and grows when it has to.
struct Growing {
    buffer: wgpu::Buffer,
    capacity: u64,
    usage: wgpu::BufferUsages,
}

impl Growing {
    fn new(device: &wgpu::Device, usage: wgpu::BufferUsages) -> Self {
        let capacity = 64 * 1024;
        Self {
            buffer: device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("kislap traces"),
                size: capacity,
                usage: usage | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
            capacity,
            usage,
        }
    }

    fn write(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, bytes: &[u8]) {
        if bytes.len() as u64 > self.capacity {
            self.capacity = (bytes.len() as u64).next_power_of_two();
            self.buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("kislap traces"),
                size: self.capacity,
                usage: self.usage | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
        }
        if !bytes.is_empty() {
            queue.write_buffer(&self.buffer, 0, bytes);
        }
    }
}

/// Everything whose size follows the size of the view.
struct Targets {
    size: [u32; 2],
    multisampled: wgpu::TextureView,
    depth: wgpu::TextureView,
    scene: wgpu::TextureView,
    scene_source: wgpu::BindGroup,
    output: wgpu::TextureView,
    bloom: Vec<wgpu::TextureView>,
    bloom_source: Vec<wgpu::BindGroup>,
    finish: wgpu::BindGroup,
}

pub struct Renderer {
    globals_buffer: wgpu::Buffer,
    globals_bind: wgpu::BindGroup,
    shadow_view: wgpu::TextureView,
    shadow_bind: wgpu::BindGroup,
    opaque_pipeline: wgpu::RenderPipeline,
    transparent_pipeline: wgpu::RenderPipeline,
    shadow_pipeline: wgpu::RenderPipeline,
    bright_pipeline: wgpu::RenderPipeline,
    down_pipeline: wgpu::RenderPipeline,
    up_pipeline: wgpu::RenderPipeline,
    final_pipeline: wgpu::RenderPipeline,
    source_layout: wgpu::BindGroupLayout,
    finish_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    post_buffer: wgpu::Buffer,
    board: Option<Mesh>,
    trace_vertices: Growing,
    trace_indices: Growing,
    trace_count: u32,
    /// See-through geometry that changes every frame: the waves an antenna sends out.
    wave_vertices: Growing,
    wave_indices: Growing,
    wave_count: u32,
    targets: Option<Targets>,
    pub texture_id: Option<egui::TextureId>,
}

fn texture(
    device: &wgpu::Device,
    label: &str,
    size: [u32; 2],
    format: wgpu::TextureFormat,
    samples: u32,
    usage: wgpu::TextureUsages,
) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width: size[0],
                height: size[1],
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: samples,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage,
            view_formats: &[],
        })
        .create_view(&wgpu::TextureViewDescriptor::default())
}

fn color_pass<'encoder>(
    encoder: &'encoder mut wgpu::CommandEncoder,
    label: &str,
    target: &wgpu::TextureView,
    load: wgpu::LoadOp<wgpu::Color>,
) -> wgpu::RenderPass<'encoder> {
    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some(label),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: target,
            resolve_target: None,
            ops: wgpu::Operations {
                load,
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
    })
}

impl Renderer {
    pub fn new(device: &wgpu::Device) -> Self {
        let scene_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("kislap scene"),
            source: wgpu::ShaderSource::Wgsl(include_str!("scene.wgsl").into()),
        });
        let post_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("kislap post"),
            source: wgpu::ShaderSource::Wgsl(include_str!("post.wgsl").into()),
        });

        let uniform_entry = |binding: u32, visibility: wgpu::ShaderStages| wgpu::BindGroupLayoutEntry {
            binding,
            visibility,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };
        let texture_entry = |binding: u32, sample_type: wgpu::TextureSampleType| {
            wgpu::BindGroupLayoutEntry {
                binding,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type,
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            }
        };
        let sampler_entry = |binding: u32, kind: wgpu::SamplerBindingType| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Sampler(kind),
            count: None,
        };

        let globals_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("kislap globals"),
            entries: &[uniform_entry(
                0,
                wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
            )],
        });
        let shadow_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("kislap shadow"),
            entries: &[
                texture_entry(0, wgpu::TextureSampleType::Depth),
                sampler_entry(1, wgpu::SamplerBindingType::Comparison),
            ],
        });
        let source_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("kislap source"),
            entries: &[
                texture_entry(0, wgpu::TextureSampleType::Float { filterable: true }),
                sampler_entry(1, wgpu::SamplerBindingType::Filtering),
            ],
        });
        let finish_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("kislap finish"),
            entries: &[
                texture_entry(0, wgpu::TextureSampleType::Float { filterable: true }),
                uniform_entry(1, wgpu::ShaderStages::FRAGMENT),
            ],
        });

        let globals_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("kislap globals"),
            size: std::mem::size_of::<Globals>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let globals_bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("kislap globals"),
            layout: &globals_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: globals_buffer.as_entire_binding(),
            }],
        });
        let post_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("kislap post"),
            contents: bytemuck::cast_slice(&[0.8f32, 1.0, 0.0, 0.3]),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let shadow_view = texture(
            device,
            "kislap shadow",
            [SHADOW_SIZE, SHADOW_SIZE],
            DEPTH,
            1,
            wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        );
        let shadow_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("kislap shadow"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            compare: Some(wgpu::CompareFunction::LessEqual),
            ..Default::default()
        });
        let shadow_bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("kislap shadow"),
            layout: &shadow_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&shadow_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&shadow_sampler),
                },
            ],
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("kislap linear"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });

        const ATTRIBUTES: [wgpu::VertexAttribute; 4] = wgpu::vertex_attr_array![
            0 => Float32x3,
            1 => Float32x3,
            2 => Float32x4,
            3 => Float32x4
        ];
        let vertex_layout = wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Vertex>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &ATTRIBUTES,
        };
        let primitive = wgpu::PrimitiveState {
            // Both sides of every triangle are drawn: thin parts such as traces and leads are
            // seen from all around, and the shader turns the normal towards the viewer.
            cull_mode: None,
            ..Default::default()
        };
        let depth_state = |write: bool, bias: wgpu::DepthBiasState| wgpu::DepthStencilState {
            format: DEPTH,
            depth_write_enabled: write,
            depth_compare: wgpu::CompareFunction::Less,
            stencil: wgpu::StencilState::default(),
            bias,
        };

        let scene_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("kislap scene"),
            bind_group_layouts: &[&globals_layout, &shadow_layout],
            push_constant_ranges: &[],
        });
        let scene_pipeline = |label: &str, blend: Option<wgpu::BlendState>, write_depth: bool| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&scene_layout),
                vertex: wgpu::VertexState {
                    module: &scene_shader,
                    entry_point: Some("vs_main"),
                    buffers: std::slice::from_ref(&vertex_layout),
                    compilation_options: Default::default(),
                },
                primitive,
                depth_stencil: Some(depth_state(write_depth, wgpu::DepthBiasState::default())),
                multisample: wgpu::MultisampleState {
                    count: SAMPLES,
                    ..Default::default()
                },
                fragment: Some(wgpu::FragmentState {
                    module: &scene_shader,
                    entry_point: Some("fs_main"),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: HDR,
                        blend,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                    compilation_options: Default::default(),
                }),
                multiview: None,
                cache: None,
            })
        };
        let opaque_pipeline = scene_pipeline("kislap opaque", None, true);
        let transparent_pipeline =
            scene_pipeline("kislap transparent", Some(wgpu::BlendState::ALPHA_BLENDING), false);

        let shadow_pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("kislap shadow"),
            bind_group_layouts: &[&globals_layout],
            push_constant_ranges: &[],
        });
        let shadow_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("kislap shadow"),
            layout: Some(&shadow_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &scene_shader,
                entry_point: Some("vs_shadow"),
                buffers: std::slice::from_ref(&vertex_layout),
                compilation_options: Default::default(),
            },
            primitive,
            depth_stencil: Some(depth_state(
                true,
                wgpu::DepthBiasState {
                    constant: 2,
                    slope_scale: 2.0,
                    clamp: 0.0,
                },
            )),
            multisample: wgpu::MultisampleState::default(),
            fragment: None,
            multiview: None,
            cache: None,
        });

        let bloom_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("kislap bloom"),
            bind_group_layouts: &[&source_layout],
            push_constant_ranges: &[],
        });
        let final_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("kislap final"),
            bind_group_layouts: &[&source_layout, &finish_layout],
            push_constant_ranges: &[],
        });
        let post_pipeline = |label: &str,
                             layout: &wgpu::PipelineLayout,
                             entry: &str,
                             format: wgpu::TextureFormat,
                             blend: Option<wgpu::BlendState>| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(layout),
                vertex: wgpu::VertexState {
                    module: &post_shader,
                    entry_point: Some("vs_full"),
                    buffers: &[],
                    compilation_options: Default::default(),
                },
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &post_shader,
                    entry_point: Some(entry),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                    compilation_options: Default::default(),
                }),
                multiview: None,
                cache: None,
            })
        };
        let additive = wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::One,
            dst_factor: wgpu::BlendFactor::One,
            operation: wgpu::BlendOperation::Add,
        };
        let bright_pipeline = post_pipeline("kislap bright", &bloom_layout, "fs_bright", HDR, None);
        let down_pipeline = post_pipeline("kislap down", &bloom_layout, "fs_down", HDR, None);
        let up_pipeline = post_pipeline(
            "kislap up",
            &bloom_layout,
            "fs_up",
            HDR,
            Some(wgpu::BlendState {
                color: additive,
                alpha: additive,
            }),
        );
        let final_pipeline = post_pipeline("kislap final", &final_layout, "fs_final", OUTPUT, None);

        Self {
            globals_buffer,
            globals_bind,
            shadow_view,
            shadow_bind,
            opaque_pipeline,
            transparent_pipeline,
            shadow_pipeline,
            bright_pipeline,
            down_pipeline,
            up_pipeline,
            final_pipeline,
            source_layout,
            finish_layout,
            sampler,
            post_buffer,
            board: None,
            trace_vertices: Growing::new(device, wgpu::BufferUsages::VERTEX),
            trace_indices: Growing::new(device, wgpu::BufferUsages::INDEX),
            trace_count: 0,
            wave_vertices: Growing::new(device, wgpu::BufferUsages::VERTEX),
            wave_indices: Growing::new(device, wgpu::BufferUsages::INDEX),
            wave_count: 0,
            targets: None,
            texture_id: None,
        }
    }

    fn source_bind(&self, device: &wgpu::Device, view: &wgpu::TextureView) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("kislap source"),
            layout: &self.source_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        })
    }

    /// Makes the render targets fit a view of `size` pixels, and tells the interface's own
    /// renderer about the picture it is to show.
    pub fn needs_resize(&self, size: [u32; 2]) -> bool {
        self.targets.as_ref().is_none_or(|targets| targets.size != size)
    }

    pub fn resize(&mut self, state: &egui_wgpu::RenderState, size: [u32; 2]) {
        if !self.needs_resize(size) {
            return;
        }
        let device = &state.device;
        let attachment = wgpu::TextureUsages::RENDER_ATTACHMENT;
        let sampled = attachment | wgpu::TextureUsages::TEXTURE_BINDING;
        let multisampled = texture(device, "kislap scene 4x", size, HDR, SAMPLES, attachment);
        let depth = texture(device, "kislap depth", size, DEPTH, SAMPLES, attachment);
        let scene = texture(device, "kislap scene", size, HDR, 1, sampled);
        let output = texture(device, "kislap output", size, OUTPUT, 1, sampled);
        let bloom: Vec<wgpu::TextureView> = (0..BLOOM_LEVELS)
            .map(|level| {
                let level_size = [
                    (size[0] >> (level + 1)).max(2),
                    (size[1] >> (level + 1)).max(2),
                ];
                texture(device, "kislap bloom", level_size, HDR, 1, sampled)
            })
            .collect();
        let bloom_source = bloom
            .iter()
            .map(|view| self.source_bind(device, view))
            .collect();
        let finish = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("kislap finish"),
            layout: &self.finish_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&bloom[0]),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: self.post_buffer.as_entire_binding(),
                },
            ],
        });

        let mut egui_renderer = state.renderer.write();
        match self.texture_id {
            Some(id) => egui_renderer.update_egui_texture_from_wgpu_texture(
                device,
                &output,
                wgpu::FilterMode::Linear,
                id,
            ),
            None => {
                self.texture_id = Some(egui_renderer.register_native_texture(
                    device,
                    &output,
                    wgpu::FilterMode::Linear,
                ));
            }
        }
        drop(egui_renderer);

        self.targets = Some(Targets {
            size,
            scene_source: self.source_bind(device, &scene),
            multisampled,
            depth,
            scene,
            output,
            bloom,
            bloom_source,
            finish,
        });
    }

    /// Replaces the geometry that stays the same from frame to frame: the board and the parts.
    pub fn set_board(&mut self, device: &wgpu::Device, vertices: &[Vertex], opaque: &[u32], transparent: &[u32]) {
        if vertices.is_empty() || opaque.is_empty() {
            self.board = None;
            return;
        }
        let mut indices = Vec::with_capacity(opaque.len() + transparent.len());
        indices.extend_from_slice(opaque);
        indices.extend_from_slice(transparent);
        self.board = Some(Mesh {
            vertices: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("kislap board vertices"),
                contents: bytemuck::cast_slice(vertices),
                usage: wgpu::BufferUsages::VERTEX,
            }),
            indices: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("kislap board indices"),
                contents: bytemuck::cast_slice(&indices),
                usage: wgpu::BufferUsages::INDEX,
            }),
            opaque: opaque.len() as u32,
            transparent: transparent.len() as u32,
        });
    }

    /// Replaces the copper traces, which change every frame as the current pulses move.
    pub fn set_traces(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, vertices: &[Vertex], indices: &[u32]) {
        self.trace_vertices
            .write(device, queue, bytemuck::cast_slice(vertices));
        self.trace_indices
            .write(device, queue, bytemuck::cast_slice(indices));
        self.trace_count = indices.len() as u32;
    }

    /// Replaces the see-through geometry that changes every frame. An empty list takes it
    /// away.
    pub fn set_waves(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, vertices: &[Vertex], indices: &[u32]) {
        self.wave_vertices
            .write(device, queue, bytemuck::cast_slice(vertices));
        self.wave_indices
            .write(device, queue, bytemuck::cast_slice(indices));
        self.wave_count = indices.len() as u32;
    }

    /// Draws one frame. `post` is bloom strength, exposure, the thermal flag and the vignette.
    pub fn render(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, globals: &Globals, post: [f32; 4], clear: [f64; 3]) {
        let Some(targets) = &self.targets else {
            return;
        };
        queue.write_buffer(&self.globals_buffer, 0, bytemuck::bytes_of(globals));
        queue.write_buffer(&self.post_buffer, 0, bytemuck::cast_slice(&post));
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("kislap frame"),
        });

        // Shadows: the solid geometry as the key light sees it.
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("kislap shadow"),
                color_attachments: &[],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.shadow_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(&self.shadow_pipeline);
            pass.set_bind_group(0, &self.globals_bind, &[]);
            if let Some(board) = &self.board {
                pass.set_vertex_buffer(0, board.vertices.slice(..));
                pass.set_index_buffer(board.indices.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(0..board.opaque, 0, 0..1);
            }
        }

        // The scene.
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("kislap scene"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &targets.multisampled,
                    resolve_target: Some(&targets.scene),
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: clear[0],
                            g: clear[1],
                            b: clear[2],
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &targets.depth,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_bind_group(0, &self.globals_bind, &[]);
            pass.set_bind_group(1, &self.shadow_bind, &[]);
            pass.set_pipeline(&self.opaque_pipeline);
            if let Some(board) = &self.board {
                pass.set_vertex_buffer(0, board.vertices.slice(..));
                pass.set_index_buffer(board.indices.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(0..board.opaque, 0, 0..1);
            }
            if self.trace_count > 0 {
                pass.set_vertex_buffer(0, self.trace_vertices.buffer.slice(..));
                pass.set_index_buffer(
                    self.trace_indices.buffer.slice(..),
                    wgpu::IndexFormat::Uint32,
                );
                pass.draw_indexed(0..self.trace_count, 0, 0..1);
            }
            if let Some(board) = &self.board {
                if board.transparent > 0 {
                    pass.set_pipeline(&self.transparent_pipeline);
                    pass.set_vertex_buffer(0, board.vertices.slice(..));
                    pass.set_index_buffer(board.indices.slice(..), wgpu::IndexFormat::Uint32);
                    pass.draw_indexed(board.opaque..board.opaque + board.transparent, 0, 0..1);
                }
            }
            if self.wave_count > 0 {
                pass.set_pipeline(&self.transparent_pipeline);
                pass.set_vertex_buffer(0, self.wave_vertices.buffer.slice(..));
                pass.set_index_buffer(self.wave_indices.buffer.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(0..self.wave_count, 0, 0..1);
            }
        }

        // Bloom: what is brighter than white, blurred down and added back up.
        let black = wgpu::LoadOp::Clear(wgpu::Color::BLACK);
        {
            let mut pass = color_pass(&mut encoder, "kislap bright", &targets.bloom[0], black);
            pass.set_pipeline(&self.bright_pipeline);
            pass.set_bind_group(0, &targets.scene_source, &[]);
            pass.draw(0..3, 0..1);
        }
        for level in 1..BLOOM_LEVELS {
            let mut pass = color_pass(&mut encoder, "kislap down", &targets.bloom[level], black);
            pass.set_pipeline(&self.down_pipeline);
            pass.set_bind_group(0, &targets.bloom_source[level - 1], &[]);
            pass.draw(0..3, 0..1);
        }
        for level in (0..BLOOM_LEVELS - 1).rev() {
            let mut pass = color_pass(
                &mut encoder,
                "kislap up",
                &targets.bloom[level],
                wgpu::LoadOp::Load,
            );
            pass.set_pipeline(&self.up_pipeline);
            pass.set_bind_group(0, &targets.bloom_source[level + 1], &[]);
            pass.draw(0..3, 0..1);
        }

        // For the screen.
        {
            let mut pass = color_pass(&mut encoder, "kislap final", &targets.output, black);
            pass.set_pipeline(&self.final_pipeline);
            pass.set_bind_group(0, &targets.scene_source, &[]);
            pass.set_bind_group(1, &targets.finish, &[]);
            pass.draw(0..3, 0..1);
        }
        queue.submit([encoder.finish()]);
    }
}
