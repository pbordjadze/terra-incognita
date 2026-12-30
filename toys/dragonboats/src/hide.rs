//! The hides and the lamp: how a figure reaches the gauze. Every figure is cut from shapes (`Shapes`: each
//! an outline in its own units, the hide's), and each frame the pieces are laid where the puppeteers hold
//! them (`Piece`: where, how turned and how large, its dye, its carving, how far back from the screen).
//! They are multiplied into a white layer (`hide.wgsl`), as light through hide is, and the lamp's pass
//! (`lamp.wgsl`) lights the gauze through that layer.

use bytemuck::{Pod, Zeroable};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::later::Later;
use toy_kit::Gpu;

const WGSL: &str = include_str!("hide.wgsl");
const LAMP: &str = include_str!("lamp.wgsl");

/// One shape's outline in the vertex list, and its bounds.
#[derive(Clone, Copy, Debug, Default)]
pub struct Shape {
    pub off: u32,
    pub n: u32,
    pub bbox: [f32; 4],
    /// an open polyline (a carved word's strokes), not an outline
    pub open: bool,
}

/// Every shape the figures are cut from, in one list of vertices.
#[derive(Default)]
pub struct Shapes {
    pub verts: Vec<[f32; 2]>,
}

/// A break between strokes in an open polyline.
pub const BREAK: [f32; 2] = [2e5, 2e5];

impl Shapes {
    /// Adds an outline (a closed polygon in its own units, y up).
    pub fn add(&mut self, pts: &[[f32; 2]]) -> Shape {
        self.put(pts, false)
    }

    /// Adds strokes (an open polyline, `BREAK` between strokes).
    pub fn strokes(&mut self, pts: &[[f32; 2]]) -> Shape {
        self.put(pts, true)
    }

    fn put(&mut self, pts: &[[f32; 2]], open: bool) -> Shape {
        let off = self.verts.len() as u32;
        let mut b = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
        for p in pts.iter().filter(|p| p[0] < 1e5) {
            b = [
                b[0].min(p[0]),
                b[1].min(p[1]),
                b[2].max(p[0]),
                b[3].max(p[1]),
            ];
        }
        if pts.is_empty() {
            b = [0.0; 4];
        }
        self.verts.extend_from_slice(pts);
        Shape {
            off,
            n: pts.len() as u32,
            bbox: b,
            open,
        }
    }
}

/// One piece of hide where it is held now (the vertex shader's instance); `dye`'s fourth is 1 for a separate
/// piece and 0 for a set piece's part (`Look::inlay`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Pod, Zeroable)]
pub struct Piece {
    pub pos: [f32; 2],
    pub axis: [f32; 2],
    pub bbox: [f32; 4],
    pub poly: [u32; 2],
    pub dye: [f32; 4],
    pub pat: [f32; 4],
}

/// The carvings (`hide.wgsl` › carving), and painted ones (the negative).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cut {
    Plain = 0,
    Scales = 1,
    Waves = 2,
    Coins = 3,
    Comb = 4,
    Dots = 5,
    Cloth = 6,
    Lattice = 7,
}

/// How a piece looks: its dye (the light it lets through), how dark its cut rim reads, its carving and
/// the carving's size (in the shape's units), and how far back from the gauze it is held (0 pressed flat).
#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub dye: [f32; 3],
    pub rim: f32,
    pub cut: Cut,
    pub painted: bool,
    pub cell: f32,
    pub back: f32,
    /// a part of a set piece's one hide (the far bank's hills, temple, willows and crowd are one long
    /// piece): it lies over what was laid before it, not through it
    pub inlay: bool,
}

impl Look {
    pub const fn new(dye: [f32; 3]) -> Look {
        Look {
            dye,
            rim: 0.05,
            cut: Cut::Plain,
            painted: false,
            cell: 0.3,
            back: 0.0,
            inlay: false,
        }
    }
    pub const fn cut(mut self, cut: Cut, cell: f32) -> Look {
        self.cut = cut;
        self.cell = cell;
        self
    }
    pub const fn painted(mut self, cut: Cut, cell: f32) -> Look {
        self.cut = cut;
        self.cell = cell;
        self.painted = true;
        self
    }
    pub const fn rim(mut self, rim: f32) -> Look {
        self.rim = rim;
        self
    }
    pub const fn back(mut self, back: f32) -> Look {
        self.back = back;
        self
    }
    pub const fn inlay(mut self) -> Look {
        self.inlay = true;
        self
    }
}

/// The pieces laid this frame, in screen pixels.
#[derive(Default)]
pub struct Table {
    pub pieces: Vec<Piece>,
    /// the softness a unit of `back` gives (px)
    pub blur_px: f32,
    /// the target's size (px), to leave out what lies off it
    pub w: f32,
    pub h: f32,
}

impl Table {
    /// Lays `shape` with its origin at `at` (px), turned `angle` (radians, anticlockwise), `scale` px a
    /// unit, mirrored left to right when `flip`.
    pub fn lay(&mut self, shape: Shape, at: [f32; 2], angle: f32, scale: f32, look: &Look) {
        let (s, c) = angle.sin_cos();
        let blur = look.back * self.blur_px;
        // a piece held back throws a larger shadow, as from a lamp close behind
        let k = scale * (1.0 + 0.08 * look.back);
        let pat0 = if look.painted {
            -(look.cut as i32 as f32)
        } else {
            look.cut as i32 as f32
        };
        // (painted with nothing is plain)
        let pat0 = if look.painted && look.cut == Cut::Plain {
            0.0
        } else {
            pat0
        };
        let rim = if shape.open { -look.rim } else { look.rim };
        let b = shape.bbox;
        // off the screen altogether: leave it out
        let far = b.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        let r = far * 1.5 * k + blur * 3.0 + 4.0;
        if at[0] + r < 0.0 || at[1] + r < 0.0 || at[0] - r > self.w || at[1] - r > self.h {
            return;
        }
        self.pieces.push(Piece {
            pos: at,
            axis: [c * k, s * k],
            bbox: shape.bbox,
            poly: [shape.off, shape.n],
            dye: [
                look.dye[0],
                look.dye[1],
                look.dye[2],
                if look.inlay { 0.0 } else { 1.0 },
            ],
            pat: [pat0, look.cell, blur, rim],
        });
    }
}

impl Table {
    pub fn begin(&mut self, w: f32, h: f32, blur_px: f32) {
        self.pieces.clear();
        self.w = w;
        self.h = h;
        self.blur_px = blur_px;
    }
}

/// The lamp's free numbers (`lamp.wgsl`): its flicker, the night's warmth, a still frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct LampLight {
    pub flicker: f32,
    pub glow: f32,
    pub ppp: f32,
    pub shake: f32,
}

/// The GPU's part: the pieces' pipeline, their buffers, the layer they go into and the lamp.
pub struct Hides {
    pipeline: Later<[wgpu::RenderPipeline; 2]>,
    bind: wgpu::BindGroup,
    bgl: wgpu::BindGroupLayout,
    uniform: wgpu::Buffer,
    verts: wgpu::Buffer,
    instances: wgpu::Buffer,
    room: usize,
    layer: wgpu::TextureView,
    size: [u32; 2],
    lamp: Backdrop,
}

fn make_layer(gpu: &Gpu, size: [u32; 2]) -> wgpu::TextureView {
    gpu.texture(&wgpu::TextureDescriptor {
        label: Some("hides"),
        size: wgpu::Extent3d {
            width: size[0].max(1),
            height: size[1].max(1),
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    })
    .create_view(&Default::default())
}

fn instance_buffer(gpu: &Gpu, n: usize) -> wgpu::Buffer {
    gpu.buffer(&wgpu::BufferDescriptor {
        label: Some("pieces"),
        size: (n * std::mem::size_of::<Piece>()) as u64,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

impl Hides {
    pub fn new(gpu: &Gpu, shapes: &Shapes, size: [u32; 2]) -> Hides {
        let dev = &gpu.device;
        let uniform = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("hides u"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bytes: &[u8] = bytemuck::cast_slice(&shapes.verts);
        let verts = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("hide outlines"),
            size: (bytes.len().max(16) as u64).next_multiple_of(16),
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        gpu.queue.write_buffer(&verts, 0, bytes);
        let bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("hides"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: true },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });
        let bind = dev.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("hides"),
            layout: &bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniform.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: verts.as_entire_binding(),
                },
            ],
        });
        let pipeline = {
            let (gpu, bgl) = (gpu.clone(), bgl.clone());
            Later::new(move || [pipeline(&gpu, &bgl, false), pipeline(&gpu, &bgl, true)])
        };
        let layer = make_layer(gpu, size);
        let lamp = Backdrop::textured(gpu, "dragonboats lamp", LAMP, &layer);
        let room = 256;
        Hides {
            pipeline,
            bind,
            bgl,
            uniform,
            verts,
            instances: instance_buffer(gpu, room),
            room,
            layer,
            size,
            lamp,
        }
    }

    pub fn ready(&mut self) -> bool {
        // (both, so neither is made on the frame)
        let a = self.pipeline.ready();
        let b = self.lamp.ready();
        a && b
    }

    pub fn resize(&mut self, gpu: &Gpu, size: [u32; 2]) {
        if size != self.size {
            self.size = size;
            self.layer = make_layer(gpu, size);
            self.lamp = Backdrop::textured(gpu, "dragonboats lamp", LAMP, &self.layer);
        }
    }

    /// Lays the table's pieces into the layer, then lights the gauze through it onto `target`.
    pub fn render(
        &mut self,
        gpu: &Gpu,
        target: &wgpu::TextureView,
        table: &Table,
        time: f32,
        light: LampLight,
    ) {
        let n = table.pieces.len();
        if n > self.room {
            self.room = n.next_power_of_two();
            self.instances = instance_buffer(gpu, self.room);
        }
        let size = self.size;
        gpu.queue.write_buffer(
            &self.uniform,
            0,
            bytemuck::cast_slice(&[size[0] as f32, size[1] as f32, time, light.ppp]),
        );
        if n > 0 {
            gpu.queue
                .write_buffer(&self.instances, 0, bytemuck::cast_slice(&table.pieces));
        }
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("hides"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.layer,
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
            if n > 0 {
                let pipes = self.pipeline.wait();
                pass.set_bind_group(0, &self.bind, &[]);
                pass.set_vertex_buffer(0, self.instances.slice(..));
                // in order, each run of separate pieces or of a set piece's parts with its own blend
                let mut from = 0;
                while from < n {
                    let inlay = table.pieces[from].dye[3] < 0.5;
                    let to = table.pieces[from..]
                        .iter()
                        .position(|p| (p.dye[3] < 0.5) != inlay)
                        .map_or(n, |k| from + k);
                    pass.set_pipeline(&pipes[inlay as usize]);
                    pass.draw(0..6, from as u32..to as u32);
                    from = to;
                }
            }
        }
        let p = BackdropParams {
            time,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                light.flicker,
                light.glow,
                light.ppp,
                light.shake,
                0.0,
                0.0,
                0.0,
                0.0,
            ],
        };
        self.lamp.render(gpu, &mut enc, target, size, &p);
        gpu.queue.submit([enc.finish()]);
        let _ = &self.bgl;
        let _ = &self.verts;
    }
}

fn pipeline(gpu: &Gpu, bgl: &wgpu::BindGroupLayout, inlay: bool) -> wgpu::RenderPipeline {
    let dev = &gpu.device;
    let shader = gpu.shader("dragonboats hides", WGSL);
    let layout = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("hides"),
        bind_group_layouts: &[Some(bgl)],
        immediate_size: 0,
    });
    let attrs = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x4, 3 => Uint32x2, 4 => Float32x4, 5 => Float32x4];
    // light through two hides is light through both: the layer is multiplied by each piece
    let multiply = wgpu::BlendState {
        color: wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::Dst,
            dst_factor: wgpu::BlendFactor::Zero,
            operation: wgpu::BlendOperation::Add,
        },
        alpha: wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::Zero,
            dst_factor: wgpu::BlendFactor::One,
            operation: wgpu::BlendOperation::Add,
        },
    };
    // a set piece's part takes the place of the hide under it, by how much of the pixel it covers
    let over = wgpu::BlendState {
        color: wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::SrcAlpha,
            dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
            operation: wgpu::BlendOperation::Add,
        },
        alpha: multiply.alpha,
    };
    dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("hides"),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs_main"),
            buffers: &[Some(wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<Piece>() as u64,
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
            entry_point: Some(if inlay { "fs_inlay" } else { "fs_main" }),
            targets: &[Some(wgpu::ColorTargetState {
                format: wgpu::TextureFormat::Rgba8Unorm,
                blend: Some(if inlay { over } else { multiply }),
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: Default::default(),
        }),
        multiview_mask: None,
        cache: None,
    })
}
