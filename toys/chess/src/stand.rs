//! The animation table and its camera. The cards (`cards.rs`) are drawn and cut out once, a few each frame
//! while the toy warms, into one sheet (the atlas); each exposure lays the background (`scene.rs`, painted
//! with the kit's painter) and then every card where it lies, its thin shadow under the lamps, a card held
//! up off the table throwing a longer one; and the camera shoots it onto black-and-white 16 mm and prints
//! it (`print.wgsl` on `toy_kit::film`).

use crate::cards;
use toy_kit::film::Film;
use toy_kit::Gpu;
use wgpu::util::DeviceExt;

/// A card's pixels on the sheet.
pub const CELL: usize = 192;
const COLS: usize = 5;
const ROWS: usize = 4;
/// Exposures a second: the sound film's 24.
pub const HZ: f64 = 24.0;

/// The atlas's cells: the twelve pieces, then three candles, three flames, the smoke and the lamp.
pub const CANDLE: usize = 12;
pub const FLAME: usize = 15;
pub const SMOKE: usize = 18;
pub const LAMP: usize = 19;
pub const CELLS: usize = 20;

/// The cell of a piece.
pub fn piece_cell(piece: u8) -> usize {
    ((piece >> 3) as usize) * 6 + ((piece & 7) as usize).clamp(1, 6) - 1
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vert {
    pos: [f32; 2],
    uv: [f32; 2],
    /// mode (0 card, 1 shadow), strength, brightness, the shadow's blur (uv)
    k: [f32; 4],
}

/// One card to lay: its cell, its middle (px), its size (px, the cell's square), its turn (radians,
/// clockwise), how bright, and its shadow's offset (px) and softness.
#[derive(Clone, Copy, Debug)]
pub struct Sprite {
    pub cell: usize,
    pub at: [f32; 2],
    pub size: f32,
    pub angle: f32,
    pub bright: f32,
    pub shadow: [f32; 2],
    pub soft: f32,
    pub dark: f32,
}

/// The cards being drawn and cut, a few a slice, before the sheet goes to the GPU.
struct Cutting {
    next: usize,
    pixels: Vec<u8>,
}

pub struct Stand {
    pipe: wgpu::RenderPipeline,
    ubuf: wgpu::Buffer,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    bind: Option<wgpu::BindGroup>,
    cutting: Option<Cutting>,
    verts: Vec<Vert>,
    pub film: Film,
    size: [u32; 2],
}

fn film(gpu: &Gpu, size: [u32; 2]) -> Film {
    // one cell a pixel: the grain is the film's, the screen's own resolution
    let short = size[0].min(size[1]).max(1) as f32;
    Film::new(
        gpu,
        "chess print",
        include_str!("print.wgsl"),
        short,
        HZ,
        size,
    )
}

impl Stand {
    pub fn new(gpu: &Gpu, size: [u32; 2]) -> Stand {
        let dev = &gpu.device;
        let shader = gpu.shader("chess stand", include_str!("stand.wgsl"));
        let ubuf = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("stand u"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let entry = |binding, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty,
            count: None,
        };
        let layout = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("stand"),
            entries: &[
                entry(
                    0,
                    wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                ),
                entry(
                    1,
                    wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                ),
                entry(
                    2,
                    wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                ),
            ],
        });
        let pl = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("stand"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let attrs = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x4];
        let pipe = dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("stand"),
            layout: Some(&pl),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Vert>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &attrs,
                })],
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
                    blend: Some(Gpu::over()),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            multiview_mask: None,
            cache: None,
        });
        let sampler = dev.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        Stand {
            pipe,
            ubuf,
            layout,
            sampler,
            bind: None,
            cutting: Some(Cutting {
                next: 0,
                pixels: vec![0; COLS * CELL * ROWS * CELL * 2],
            }),
            verts: Vec::with_capacity(6 * 80),
            film: film(gpu, size),
            size,
        }
    }

    /// Draws and cuts the next card (a warm slice); true once the sheet is on the GPU and the print's
    /// pipelines are made.
    pub fn warm(&mut self, gpu: &Gpu) -> bool {
        if let Some(c) = &mut self.cutting {
            if c.next < CELLS {
                let i = c.next;
                let (tone, alpha) = if i < 12 {
                    let piece = ((i / 6) as u8) * 8 + (i % 6) as u8 + 1;
                    cards::draw(piece, CELL)
                } else {
                    crate::lights::draw_other(i - 12, CELL)
                };
                let (cx, cy) = ((i % COLS) * CELL, (i / COLS) * CELL);
                let w = COLS * CELL;
                for y in 0..CELL {
                    for x in 0..CELL {
                        let o = ((cy + y) * w + cx + x) * 2;
                        c.pixels[o] = (tone[y * CELL + x].clamp(0.0, 1.0) * 255.0).round() as u8;
                        c.pixels[o + 1] =
                            (alpha[y * CELL + x].clamp(0.0, 1.0) * 255.0).round() as u8;
                    }
                }
                c.next += 1;
                return false;
            }
            let pixels = std::mem::take(&mut c.pixels);
            self.cutting = None;
            self.upload(gpu, &pixels);
        }
        self.film.ready()
    }

    fn upload(&mut self, gpu: &Gpu, pixels: &[u8]) {
        let size = wgpu::Extent3d {
            width: (COLS * CELL) as u32,
            height: (ROWS * CELL) as u32,
            depth_or_array_layers: 1,
        };
        let tex = gpu.device.create_texture_with_data(
            &gpu.queue,
            &wgpu::TextureDescriptor {
                label: Some("chessmen"),
                size,
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rg8Unorm,
                usage: wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            },
            wgpu::util::TextureDataOrder::LayerMajor,
            pixels,
        );
        let view = tex.create_view(&Default::default());
        self.bind = Some(gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("stand"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.ubuf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        }));
    }

    pub fn resize(&mut self, gpu: &Gpu, size: [u32; 2]) {
        if size != self.size {
            self.film = film(gpu, size);
            self.size = size;
        }
        self.film.drawn = None;
    }

    /// The quads of the cards to lay this exposure, shadows first.
    pub fn lay(&mut self, sprites: &[Sprite]) {
        self.verts.clear();
        for s in sprites {
            if s.dark > 0.0 {
                self.quad(s, 1.0);
            }
            self.quad(s, 0.0);
        }
    }

    fn quad(&mut self, s: &Sprite, mode: f32) {
        let (cw, ch) = (1.0 / COLS as f32, 1.0 / ROWS as f32);
        let (u0, v0) = ((s.cell % COLS) as f32 * cw, (s.cell / COLS) as f32 * ch);
        let (c, sn) = (s.angle.cos(), s.angle.sin());
        let h = s.size * 0.5;
        let off = if mode > 0.5 { s.shadow } else { [0.0, 0.0] };
        let corner = |x: f32, y: f32| {
            // the card's own x right, y down; turned clockwise by `angle` on the screen (y down)
            let p = [x * c - y * sn, x * sn + y * c];
            [s.at[0] + off[0] + p[0], s.at[1] + off[1] + p[1]]
        };
        let k = if mode > 0.5 {
            [1.0, s.dark, 0.0, s.soft * cw]
        } else {
            [0.0, 1.0, s.bright, 0.0]
        };
        let v = |x: f32, y: f32, u: f32, w: f32| Vert {
            pos: corner(x, y),
            uv: [u0 + u * cw, v0 + w * ch],
            k,
        };
        let q = [
            v(-h, -h, 0.0, 0.0),
            v(h, -h, 1.0, 0.0),
            v(h, h, 1.0, 1.0),
            v(-h, -h, 0.0, 0.0),
            v(h, h, 1.0, 1.0),
            v(-h, h, 0.0, 1.0),
        ];
        self.verts.extend_from_slice(&q);
    }

    /// Whether the cards are cut and on the GPU.
    pub fn cut(&self) -> bool {
        self.bind.is_some()
    }

    /// Exposure `d`: the background the painter drew into the film's scene, the cards laid on it, shot
    /// and printed, then shown on `out`. `gate`: the print's weave, flicker and scratch (`print.wgsl`).
    pub fn expose(&mut self, gpu: &Gpu, enc: &mut wgpu::CommandEncoder, d: i64, gate: [f32; 4]) {
        let size = [self.size[0] as f32, self.size[1] as f32];
        gpu.queue.write_buffer(
            &self.ubuf,
            0,
            bytemuck::cast_slice(&[size[0], size[1], 0.0, 0.0]),
        );
        if let (Some(bind), false) = (&self.bind, self.verts.is_empty()) {
            let vb = gpu
                .device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("cards"),
                    contents: bytemuck::cast_slice(&self.verts),
                    usage: wgpu::BufferUsages::VERTEX,
                });
            let mut rp = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("cards"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.film.scene,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            rp.set_pipeline(&self.pipe);
            rp.set_bind_group(0, bind, &[]);
            rp.set_vertex_buffer(0, vb.slice(..));
            rp.draw(0..self.verts.len() as u32, 0..1);
        }
        self.film.read(gpu, enc, d, gate);
    }
}
