//! The projector on the GPU (`lantern.wgsl`): the painted slides, the glass disc and the lamp, in two
//! passes: the fixed slide with its slips under the lamp, then the disc's figures laid over it,
//! multiplied in, as one more glass in the beam. The figures are drawn nearest first over a depth buffer,
//! so where two overlap only the nearer one's paint is in the beam: on a disc, figures never overlap,
//! and stacked washes would muddy into clots.

use bytemuck::{Pod, Zeroable};
use toy_kit::gpu::textures::{Pixels, Texture};
use toy_kit::Gpu;

use crate::disc::{RINGS, SIZE, SLOTS, STRETCH};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default)]
pub struct Uniform {
    pub screen: [f32; 4],
    pub sun: [f32; 4],
    pub shade: [f32; 4],
    pub field: [f32; 4],
    pub misc: [f32; 4],
    pub rings: [[f32; 4]; 4],
    pub ring_y1: [f32; 4],
    pub stretch: [f32; 4],
}

/// One figure in the gate: where (px), how large (px a unit) and leaning (rad), which ring and slot, how
/// pale with distance.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default, Debug)]
pub struct Figure {
    pub at: [f32; 2],
    pub scale_lean: [f32; 2],
    pub ring_slot_haze: [f32; 3],
}

pub const MAX_FIGURES: usize = 1024;
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth16Unorm;

pub struct Lantern {
    uniform: wgpu::Buffer,
    figures: wgpu::Buffer,
    bgl: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    bind: Option<wgpu::BindGroup>,
    slide_pipe: wgpu::RenderPipeline,
    jelly_pipe: wgpu::RenderPipeline,
    water: Option<Texture>,
    rays: Option<Texture>,
    grain: Texture,
    disc: Option<Texture>,
    depth: Option<(u32, u32, wgpu::TextureView)>,
    pub count: u32,
}

fn entry(binding: u32, ty: wgpu::BindingType, vertex: bool) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: if vertex {
            wgpu::ShaderStages::VERTEX_FRAGMENT
        } else {
            wgpu::ShaderStages::FRAGMENT
        },
        ty,
        count: None,
    }
}

fn tex() -> wgpu::BindingType {
    wgpu::BindingType::Texture {
        sample_type: wgpu::TextureSampleType::Float { filterable: true },
        view_dimension: wgpu::TextureViewDimension::D2,
        multisampled: false,
    }
}

/// Multiplying: the destination's light through the figure's glass.
fn through() -> wgpu::BlendState {
    let c = wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::Dst,
        dst_factor: wgpu::BlendFactor::Zero,
        operation: wgpu::BlendOperation::Add,
    };
    wgpu::BlendState { color: c, alpha: c }
}

/// A texture of RGBA8 texels with its mips.
pub fn picture(gpu: &Gpu, label: &str, w: usize, h: usize, data: Vec<u8>) -> Texture {
    let p = Pixels {
        width: w as u32,
        height: h as u32,
        channels: 4,
        data,
    };
    Texture::from_pixels(gpu, label, &p, false)
}

impl Lantern {
    pub fn new(gpu: &Gpu) -> Lantern {
        let uniform = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("jellylake uniform"),
            size: std::mem::size_of::<Uniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let figures = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("jellylake figures"),
            size: (MAX_FIGURES * std::mem::size_of::<Figure>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let sampler = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("jellylake glass"),
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            ..Default::default()
        });
        let bgl = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("jellylake"),
                entries: &[
                    entry(
                        0,
                        wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                        true,
                    ),
                    entry(
                        1,
                        wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                        false,
                    ),
                    entry(2, tex(), false),
                    entry(3, tex(), false),
                    entry(4, tex(), false),
                    entry(5, tex(), false),
                ],
            });
        let shader = gpu.shader("jellylake lantern", include_str!("lantern.wgsl"));
        let slide_pipe = gpu.fullscreen_pipeline("jellylake slides", &shader, &[&bgl], None);
        let jelly_pipe = jelly_pipeline(gpu, &shader, &bgl);
        let grain = picture(
            gpu,
            "jellylake grain",
            crate::slides::GRAIN,
            crate::slides::GRAIN,
            crate::slides::grain(),
        );
        Lantern {
            uniform,
            figures,
            bgl,
            sampler,
            bind: None,
            slide_pipe,
            jelly_pipe,
            water: None,
            rays: None,
            grain,
            disc: None,
            depth: None,
            count: 0,
        }
    }

    /// The water slide's height in texels, once it's set (its width is `slides::WATER_W`).
    #[cfg(test)]
    pub fn water_height(&self) -> Option<u32> {
        self.water.as_ref().map(|t| t.height)
    }

    pub fn set_water(&mut self, gpu: &Gpu, t: Texture) {
        self.water = Some(t);
        self.rebind(gpu);
    }
    pub fn set_rays(&mut self, gpu: &Gpu, t: Texture) {
        self.rays = Some(t);
        self.rebind(gpu);
    }
    pub fn set_disc(&mut self, gpu: &Gpu, t: Texture) {
        self.disc = Some(t);
        self.rebind(gpu);
    }
    pub fn ready(&self) -> bool {
        self.bind.is_some()
    }

    fn rebind(&mut self, gpu: &Gpu) {
        let (Some(w), Some(r), Some(d)) = (&self.water, &self.rays, &self.disc) else {
            return;
        };
        fn tv(b: u32, v: &wgpu::TextureView) -> wgpu::BindGroupEntry<'_> {
            wgpu::BindGroupEntry {
                binding: b,
                resource: wgpu::BindingResource::TextureView(v),
            }
        }
        self.bind = Some(gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("jellylake"),
            layout: &self.bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.uniform.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
                tv(2, &w.view),
                tv(3, &r.view),
                tv(4, &self.grain.view),
                tv(5, &d.view),
            ],
        }));
    }

    /// The figures in the gate this flash.
    pub fn figures(&mut self, gpu: &Gpu, figs: &[Figure]) {
        let n = figs.len().min(MAX_FIGURES);
        gpu.queue
            .write_buffer(&self.figures, 0, bytemuck::cast_slice(&figs[..n]));
        self.count = n as u32;
    }

    /// The depth buffer for a target `w` by `h`, made again when the size changes.
    fn depth_for(&mut self, gpu: &Gpu, w: u32, h: u32) {
        if matches!(&self.depth, Some((dw, dh, _)) if *dw == w && *dh == h) {
            return;
        }
        let t = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("jellylake depth"),
            size: wgpu::Extent3d {
                width: w.max(1),
                height: h.max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: DEPTH,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        self.depth = Some((w, h, t.create_view(&Default::default())));
    }

    pub fn draw(&mut self, gpu: &Gpu, target: &wgpu::TextureView, mut u: Uniform) {
        self.depth_for(gpu, u.screen[0] as u32, u.screen[1] as u32);
        for (i, r) in RINGS.iter().enumerate() {
            u.rings[i] = [r.r_in, r.unit, r.half, r.y0];
            u.ring_y1[i] = r.y1;
        }
        u.stretch = [STRETCH, SIZE as f32, SLOTS as f32, 0.0];
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::bytes_of(&u));
        let Some(bind) = &self.bind else {
            return;
        };
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        let colour = |load| {
            [Some(wgpu::RenderPassColorAttachment {
                view: target,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load,
                    store: wgpu::StoreOp::Store,
                },
            })]
        };
        {
            // the fixed slide and its slips, under the lamp
            let room = wgpu::Color {
                r: 0.03,
                g: 0.026,
                b: 0.024,
                a: 1.0,
            };
            let mut p = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("jellylake slides"),
                color_attachments: &colour(wgpu::LoadOp::Clear(room)),
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            p.set_bind_group(0, bind, &[]);
            p.set_pipeline(&self.slide_pipe);
            p.draw(0..3, 0..1);
        }
        if let (true, Some((_, _, view))) = (self.count > 0, &self.depth) {
            // the disc's figures, nearest first
            let mut p = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("jellylake figures"),
                color_attachments: &colour(wgpu::LoadOp::Load),
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            p.set_bind_group(0, bind, &[]);
            p.set_pipeline(&self.jelly_pipe);
            p.set_vertex_buffer(0, self.figures.slice(..));
            p.draw(0..6, 0..self.count);
        }
        gpu.queue.submit([enc.finish()]);
    }
}

fn jelly_pipeline(
    gpu: &Gpu,
    shader: &wgpu::ShaderModule,
    bgl: &wgpu::BindGroupLayout,
) -> wgpu::RenderPipeline {
    let layout = gpu
        .device
        .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("jellylake figures"),
            bind_group_layouts: &[Some(bgl)],
            immediate_size: 0,
        });
    let attrs = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x3];
    gpu.device
        .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("jellylake figures"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: shader,
                entry_point: Some("vs_jelly"),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Figure>() as u64,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &attrs,
                })],
                compilation_options: Default::default(),
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: shader,
                entry_point: Some("fs_jelly"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: gpu.format,
                    blend: Some(through()),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            multiview_mask: None,
            cache: None,
        })
}
