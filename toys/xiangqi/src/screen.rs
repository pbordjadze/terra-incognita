//! The screen, as passes: the hide pieces laid into a layer of what they let through (screen.wgsl, the
//! shadows multiplying where they overlap), then the lamp and the cloth showing it (lamp.wgsl).

use bytemuck::{Pod, Zeroable};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::gpu::textures::Loading;
use toy_kit::Gpu;

/// One piece of hide laid on the screen: its centre (px), its half-width and half-height as vectors (px,
/// turned as it lies), its rectangle on the sheet (uv), the mip to read and how much shadow it casts.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug, Default)]
pub struct Laid {
    pub pos: [f32; 2],
    pub ax: [f32; 2],
    pub ay: [f32; 2],
    pub uv: [f32; 4],
    pub look: [f32; 2],
}

/// The most pieces on the screen at once (32 discs, 17 marks, the board, hands and rods, lamps and flames).
pub const MOST: usize = 160;
const LAYER: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const PIECES: &str = include_str!("screen.wgsl");
const LAMP: &str = include_str!("lamp.wgsl");

pub struct Screen {
    hide: Loading,
    hide_bind: Option<wgpu::BindGroup>,
    tex_bgl: wgpu::BindGroupLayout,
    screen_bgl: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    pieces: toy_kit::later::Later<wgpu::RenderPipeline>,
    uniform: wgpu::Buffer,
    screen_bind: wgpu::BindGroup,
    laid: wgpu::Buffer,
    layer: Option<Layer>,
    srgb: bool,
}

/// What depends on the screen's size: the layer and the lamp's view of it.
struct Layer {
    size: [u32; 2],
    view: wgpu::TextureView,
    lamp: Backdrop,
}

fn layout(gpu: &Gpu, label: &str, entries: &[wgpu::BindGroupLayoutEntry]) -> wgpu::BindGroupLayout {
    gpu.device
        .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some(label),
            entries,
        })
}

fn pieces_pipeline(
    gpu: &Gpu,
    layouts: [&wgpu::BindGroupLayout; 2],
) -> toy_kit::later::Later<wgpu::RenderPipeline> {
    let (gpu, a, b) = (gpu.clone(), layouts[0].clone(), layouts[1].clone());
    toy_kit::later::Later::new(move || {
        let dev = &gpu.device;
        let shader = gpu.shader("xiangqi pieces", PIECES);
        let layout = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("xiangqi pieces"),
            bind_group_layouts: &[Some(&a), Some(&b)],
            immediate_size: 0,
        });
        let attrs = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x2, 3 => Float32x4, 4 => Float32x2];
        // each piece multiplies what is under it by what it lets through
        let multiply = wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::Dst,
            dst_factor: wgpu::BlendFactor::Zero,
            operation: wgpu::BlendOperation::Add,
        };
        dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("xiangqi pieces"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_piece"),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Laid>() as u64,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &attrs,
                })],
                compilation_options: Default::default(),
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_piece"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: LAYER,
                    blend: Some(wgpu::BlendState {
                        color: multiply,
                        alpha: multiply,
                    }),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            multiview_mask: None,
            cache: None,
        })
    })
}

impl Screen {
    pub fn new(gpu: &Gpu, hide_png: Vec<u8>) -> Screen {
        let screen_bgl = layout(
            gpu,
            "xiangqi screen",
            &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        );
        let tex_bgl = layout(
            gpu,
            "xiangqi hide",
            &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        );
        let uniform = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("xiangqi screen"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let screen_bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("xiangqi screen"),
            layout: &screen_bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            }],
        });
        let laid = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("xiangqi laid"),
            size: (MOST * std::mem::size_of::<Laid>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let sampler = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("xiangqi hide"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            ..Default::default()
        });
        Screen {
            hide: Loading::new("xiangqi hide", hide_png, 4, false),
            hide_bind: None,
            pieces: pieces_pipeline(gpu, [&screen_bgl, &tex_bgl]),
            tex_bgl,
            screen_bgl,
            sampler,
            uniform,
            screen_bind,
            laid,
            layer: None,
            srgb: gpu.format.is_srgb(),
        }
    }

    /// One piece of the setting-up (`Toy::warm`); true once everything is made.
    pub fn warm(&mut self, gpu: &Gpu) -> bool {
        if self.hide_bind.is_none() {
            match self.hide.step(gpu) {
                Ok(true) => {
                    let t = self.hide.texture().expect("made");
                    self.hide_bind =
                        Some(gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                            label: Some("xiangqi hide"),
                            layout: &self.tex_bgl,
                            entries: &[
                                wgpu::BindGroupEntry {
                                    binding: 0,
                                    resource: wgpu::BindingResource::TextureView(&t.view),
                                },
                                wgpu::BindGroupEntry {
                                    binding: 1,
                                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                                },
                            ],
                        }));
                }
                Ok(false) => return false,
                Err(e) => {
                    log::error!("xiangqi: the hide sheet would not load: {e}");
                    return true;
                }
            }
        }
        let lamp = self.layer.as_mut().is_none_or(|l| l.lamp.ready());
        self.pieces.ready() && lamp
    }

    fn layer_for(&mut self, gpu: &Gpu, size: [u32; 2]) -> &mut Layer {
        if self.layer.as_ref().is_none_or(|l| l.size != size) {
            let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("xiangqi light"),
                size: wgpu::Extent3d {
                    width: size[0].max(1),
                    height: size[1].max(1),
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: LAYER,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            });
            let view = texture.create_view(&Default::default());
            let body = format!(
                "const SRGB: f32 = {};\n{LAMP}",
                if self.srgb { "1.0" } else { "0.0" }
            );
            let lamp = Backdrop::textured(gpu, "xiangqi lamp", &body, &view);
            self.layer = Some(Layer { size, view, lamp });
        }
        self.layer.as_mut().expect("made")
    }

    /// Makes the layer for a new size now (from `resize`), so its lamp's pipeline is warming.
    pub fn resized(&mut self, gpu: &Gpu, size: [u32; 2]) {
        self.layer_for(gpu, size);
    }

    /// The pieces laid on the cloth, and the lamp behind it, drawn to `target`.
    pub fn draw(
        &mut self,
        gpu: &Gpu,
        target: &wgpu::TextureView,
        size: [u32; 2],
        laid: &[Laid],
        lamp: &BackdropParams,
    ) {
        let n = laid.len().min(MOST);
        gpu.queue
            .write_buffer(&self.laid, 0, bytemuck::cast_slice(&laid[..n]));
        let s = [size[0] as f32, size[1] as f32, 0.0, 0.0];
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::cast_slice(&s));
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        let pipeline = self.pieces.get().cloned();
        let hide = self.hide_bind.clone();
        let (screen_bind, laid_buf) = (self.screen_bind.clone(), self.laid.clone());
        let layer = self.layer_for(gpu, size);
        {
            let mut rp = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("xiangqi light"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &layer.view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::WHITE),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            if let (Some(p), Some(h)) = (pipeline, hide) {
                if n > 0 {
                    rp.set_pipeline(&p);
                    rp.set_bind_group(0, &screen_bind, &[]);
                    rp.set_bind_group(1, &h, &[]);
                    rp.set_vertex_buffer(0, laid_buf.slice(..));
                    rp.draw(0..6, 0..n as u32);
                }
            }
        }
        layer.lamp.render(gpu, &mut enc, target, size, lamp);
        gpu.queue.submit([enc.finish()]);
    }

    pub fn screen_layout(&self) -> &wgpu::BindGroupLayout {
        &self.screen_bgl
    }
}
