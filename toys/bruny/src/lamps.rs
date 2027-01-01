//! The apparatus on the GPU, in the order the light goes through it (SOURCES.md has what is attested of
//! Hirschfeld-Mack's apparatus and what is our reading):
//!
//! 1. Each lamp's shadows: for every lamp a picture of what its light gets through, cleared white and the
//!    cards (`cards.rs`) painted black into it, each scaled about that lamp's foot and softened by the
//!    lamp's size as far as the card is held from the screen (`shadows`).
//! 2. The screen (`screen.wgsl`): what is seen from the front of the translucent screen in the dark room:
//!    each lamp through its own stencil (sky, the band of the Earth's shadow, the slatted sea, the sand,
//!    the torch's round lens), times its shadows, added up in coloured light, on the weave of the cloth.

use crate::cards::{Piece, FLAT};
use toy_kit::paint::Painter;
use toy_kit::Gpu;

/// The lamps: the sky's, the pink band's, the sea's, the sand's, and the torch.
pub const LAMPS: usize = 5;
pub const SKY: usize = 0;
pub const BAND: usize = 1;
pub const SEA: usize = 2;
pub const SAND: usize = 3;
pub const TORCH: usize = 4;

/// One channel is all a shadow picture needs: how much of its lamp's light gets through.
const SHADOW: wgpu::TextureFormat = wgpu::TextureFormat::R8Unorm;
/// The shadow pictures' size, at most this on their long side: near the screen's own, so a card's edge is
/// crisp, and still small on the GPU (R8, about 1.5 MB each on a phone, four of them).
const SHADOW_MAX: f64 = 1800.0;
/// Which shadow picture each lamp reads: the band's and the sea's lamps cast nothing aside, so their
/// pictures (the cards alone) are the same one.
const SLOT: [usize; LAMPS] = [0, 1, 1, 2, 3];
const PICTURES: usize = 4;

/// One lamp as the frame has it: where its foot is on the screen (px), how large its bulb (the shadows'
/// softness a unit of `k`, px), how bright, and its gel's colour.
#[derive(Clone, Copy, Debug, Default)]
pub struct Lamp {
    pub foot: [f64; 2],
    pub size: f64,
    pub on: f64,
    pub color: [f32; 3],
}

/// Everything the screen's shader is told each frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct Frame {
    pub t: f64,
    pub light: f64,
    pub edge: f64,
    pub band: f64,
    pub torch: [f64; 3],
    pub still: bool,
    pub ppp: f64,
    pub lamps: [Lamp; LAMPS],
}

struct Sized {
    size: [u32; 2],
    small: [u32; 2],
    views: Vec<wgpu::TextureView>,
    bind: wgpu::BindGroup,
}

pub struct Lamps {
    painter: Painter,
    uniform: wgpu::Buffer,
    sampler: wgpu::Sampler,
    bgl: wgpu::BindGroupLayout,
    pipe: wgpu::RenderPipeline,
    format: wgpu::TextureFormat,
    sized: Option<Sized>,
}

const WGSL: &str = include_str!("screen.wgsl");

impl Lamps {
    pub fn new(gpu: &Gpu) -> Lamps {
        let dev = &gpu.device;
        let painter = Painter::with_format(gpu, SHADOW);
        let uniform = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("bruny screen"),
            size: 16 * 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let sampler = dev.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let mut entries = vec![wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        }];
        entries.push(wgpu::BindGroupLayoutEntry {
            binding: 1,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
            count: None,
        });
        for i in 0..LAMPS {
            entries.push(wgpu::BindGroupLayoutEntry {
                binding: 2 + i as u32,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            });
        }
        let bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("bruny screen"),
            entries: &entries,
        });
        let shader = gpu.shader("bruny screen", WGSL);
        let layout = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("bruny screen"),
            bind_group_layouts: &[Some(&bgl)],
            immediate_size: 0,
        });
        let pipe = dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("bruny screen"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: gpu.format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            multiview_mask: None,
            cache: None,
        });
        Lamps {
            painter,
            uniform,
            sampler,
            bgl,
            pipe,
            format: gpu.format,
            sized: None,
        }
    }

    fn sized(&mut self, gpu: &Gpu, size: [u32; 2]) -> &Sized {
        if self.sized.as_ref().map(|s| s.size) != Some(size) {
            let sc = (SHADOW_MAX / size[0].max(size[1]) as f64).min(1.0);
            let small = [
                ((size[0] as f64 * sc).round() as u32).max(1),
                ((size[1] as f64 * sc).round() as u32).max(1),
            ];
            let views: Vec<wgpu::TextureView> = (0..PICTURES)
                .map(|_| {
                    gpu.texture(&wgpu::TextureDescriptor {
                        label: Some("bruny shadows"),
                        size: wgpu::Extent3d {
                            width: small[0],
                            height: small[1],
                            depth_or_array_layers: 1,
                        },
                        mip_level_count: 1,
                        sample_count: 1,
                        dimension: wgpu::TextureDimension::D2,
                        format: SHADOW,
                        usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                            | wgpu::TextureUsages::TEXTURE_BINDING,
                        view_formats: &[],
                    })
                    .create_view(&Default::default())
                })
                .collect();
            let mut entries = vec![
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.uniform.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ];
            for (i, slot) in SLOT.iter().enumerate() {
                entries.push(wgpu::BindGroupEntry {
                    binding: 2 + i as u32,
                    resource: wgpu::BindingResource::TextureView(&views[*slot]),
                });
            }
            let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("bruny screen"),
                layout: &self.bgl,
                entries: &entries,
            });
            self.sized = Some(Sized {
                size,
                small,
                views,
                bind,
            });
        }
        self.sized.as_ref().expect("just made")
    }

    /// Draws the frame: each lamp's shadows, then the screen.
    pub fn draw(
        &mut self,
        gpu: &Gpu,
        target: &wgpu::TextureView,
        size: [u32; 2],
        f: &Frame,
        pieces: &[Piece],
        mouths: &[Piece],
    ) {
        let (small, sc) = {
            let s = self.sized(gpu, size);
            (s.small, s.small[0] as f64 / size[0].max(1) as f64)
        };
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        for (i, lamp) in f.lamps.iter().enumerate() {
            if i == SEA {
                // the same picture as the band's: both stand square behind, so neither casts aside
                continue;
            }
            let busy = i != TORCH || f.torch[2] > 0.0;
            if busy {
                shadows(&mut self.painter, lamp, i, pieces, sc);
                if i == SAND || i == TORCH {
                    // the burrows are hollows in the dark, not cut holes: some of the light
                    shadows(&mut self.painter, lamp, BAND, mouths, sc);
                }
            }
            let view = &self.sized.as_ref().expect("sized").views[SLOT[i]];
            self.painter
                .render(gpu, &mut enc, view, small, Some([1.0, 1.0, 1.0, 1.0]));
        }
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::cast_slice(&uniform(f, size)));
        {
            let s = self.sized.as_ref().expect("sized");
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("bruny screen"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.pipe);
            pass.set_bind_group(0, &s.bind, &[]);
            pass.draw(0..3, 0..1);
        }
        gpu.queue.submit([enc.finish()]);
        let _ = self.format;
    }
}

/// How far each lamp throws its own shadow of a card off the card: the sky's and the sand's lamps (and the
/// torch) stand well off to the side and throw one crisp shadow each onto the screen behind the figure; the
/// band's and the sea's stand square behind, their shadows hidden under the card.
const CAST: [f64; LAMPS] = [1.0, 0.0, 0.0, 1.0, 1.0];

/// One lamp's shadows of the cards, into the painter (shadow-picture pixels: `sc` of the screen's): the
/// card itself, crisp, where no lamp's light gets through, and the lamp's cast shadow of it, offset away
/// from the lamp's foot as far as the card is held from the screen, the other lamps' colours filling it.
fn shadows(p: &mut Painter, lamp: &Lamp, i: usize, pieces: &[Piece], sc: f64) {
    let l = lamp.foot;
    let mut one = |c: &Piece, m: f64, soft: f64| {
        // thrown away from the lamp's foot as far as the card is held back, but never further than its cap
        let off = |q: [f64; 2]| {
            let o = [(q[0] - l[0]) * (m - 1.0), (q[1] - l[1]) * (m - 1.0)];
            let n = o[0].hypot(o[1]);
            let k = if n > c.cap { c.cap / n } else { 1.0 };
            [q[0] + o[0] * k, q[1] + o[1] * k]
        };
        let (pa, pb) = (off(c.a), off(c.b));
        p.line(
            [(pa[0] * sc) as f32, (pa[1] * sc) as f32],
            [(pb[0] * sc) as f32, (pb[1] * sc) as f32],
            (c.r * m * sc).max(0.35) as f32,
            (soft * sc).max(0.5) as f32,
            [0.0, 0.0, 0.0, c.o as f32],
        );
    };
    if CAST[i] > 0.0 {
        for c in pieces {
            // a hair softer the further back the card is held
            one(
                c,
                1.0 + c.k * CAST[i],
                0.8 + 0.01 * lamp.size * (c.k - FLAT).max(0.0),
            );
        }
    }
    for c in pieces {
        one(c, 1.0, 0.7);
    }
}

fn uniform(f: &Frame, size: [u32; 2]) -> [f32; 64] {
    let mut u = [0.0f32; 64];
    let put = |u: &mut [f32; 64], i: usize, v: [f64; 4]| {
        for j in 0..4 {
            u[i * 4 + j] = v[j] as f32;
        }
    };
    put(&mut u, 0, [size[0] as f64, size[1] as f64, f.t, f.light]);
    put(
        &mut u,
        1,
        [crate::world::YH, f.edge, f.band, f.t.rem_euclid(4000.0)],
    );
    put(&mut u, 2, [f.torch[0], f.torch[1], f.torch[2], 0.0]);
    put(
        &mut u,
        3,
        [
            if f.still { 1.0 } else { 0.0 },
            f.ppp,
            ((0.4 - f.light) / 0.28).clamp(0.0, 1.0),
            0.0,
        ],
    );
    for (i, l) in f.lamps.iter().enumerate() {
        put(&mut u, 4 + i, [l.foot[0], l.foot[1], l.size, l.on]);
        let c = l.color;
        put(&mut u, 9 + i, [c[0] as f64, c[1] as f64, c[2] as f64, 0.0]);
    }
    u
}
