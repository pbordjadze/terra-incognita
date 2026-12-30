//! A cel and what is inked and painted on it. Every mark is a rounded box (a tile, a pip, an arm, a hat's
//! brim: a disc is a box with its corners all the way round), its line inked on the cel's face and its
//! colour painted flat behind the line, as a cel was inked on the front and painted on the back so the
//! paint never covered the line. One instanced draw a cel, in the order the marks were made, into a plain
//! 8-bit picture (its colours as painted, never converted).

use bytemuck::{Pod, Zeroable};
use toy_kit::Gpu;

/// One mark: a box `half` (px) about `c`, turned so its x runs along `axis` (cos, sin), its corners
/// rounded by `round`, an inked line `ink` px wide inside its edge, its edge softened over `soft` px.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct Mark {
    pub c: [f32; 2],
    pub half: [f32; 2],
    pub axis: [f32; 2],
    pub round: f32,
    pub ink: f32,
    pub soft: f32,
    pub _p: f32,
    pub fill: [f32; 4],
    pub line: [f32; 4],
}

const WGSL: &str = r#"
// seed: the drawing's number (each drawing inked anew, so its line boils); ppp: pixels a point
struct U { size: vec2<f32>, seed: f32, ppp: f32 };
@group(0) @binding(0) var<uniform> u: U;
struct M {
  @location(0) c: vec2<f32>, @location(1) half: vec2<f32>, @location(2) axis: vec2<f32>,
  @location(3) ris: vec4<f32>, @location(4) fill: vec4<f32>, @location(5) line: vec4<f32>,
};
struct O {
  @builtin(position) pos: vec4<f32>, @location(0) q: vec2<f32>, @location(1) half: vec2<f32>,
  @location(2) ris: vec4<f32>, @location(3) fill: vec4<f32>, @location(4) line: vec4<f32>,
  @location(5) p: vec2<f32>, @location(6) reg: vec2<f32>,
};
fn hash2(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn noise2(p: vec2<f32>) -> f32 {
  let i = floor(p); let f = fract(p); let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash2(i), hash2(i + vec2(1.0, 0.0)), w.x), mix(hash2(i + vec2(0.0, 1.0)), hash2(i + vec2(1.0, 1.0)), w.x), w.y);
}
@vertex fn vs_main(@builtin(vertex_index) vi: u32, m: M) -> O {
  let corner = array<vec2<f32>, 6>(vec2(-1.0,-1.0), vec2(1.0,-1.0), vec2(1.0,1.0), vec2(-1.0,-1.0), vec2(1.0,1.0), vec2(-1.0,1.0))[vi];
  let pad = m.ris.z * 1.5 + 1.5 + 2.0 * u.ppp;
  let q = corner * (m.half + vec2(pad));
  let ax = m.axis;
  let p = m.c + vec2(q.x * ax.x - q.y * ax.y, q.x * ax.y + q.y * ax.x);
  var o: O;
  o.pos = vec4<f32>(p.x / u.size.x * 2.0 - 1.0, 1.0 - p.y / u.size.y * 2.0, 0.0, 1.0);
  o.q = q; o.half = m.half; o.ris = m.ris; o.fill = m.fill; o.line = m.line; o.p = p;
  // the paint laid on the back by another hand, never quite in register with the line: up to a point off
  let h = vec2(hash2(m.c * 0.37 + vec2(u.seed, 1.7)), hash2(m.c * 0.53 + vec2(3.1, u.seed))) - vec2(0.5);
  o.reg = h * 2.2 * u.ppp;
  // the brush's pressure for this one stroke: each mark is laid by the hand a little heavier or lighter
  o.ris.w = hash2(m.c * 0.71 + vec2(u.seed * 0.13, 5.3));
  return o;
}
fn box(q: vec2<f32>, half: vec2<f32>, r: f32) -> f32 {
  let b = abs(q) - half + vec2(r);
  return length(max(b, vec2(0.0))) + min(max(b.x, b.y), 0.0) - r;
}
@fragment fn fs_main(i: O) -> @location(0) vec4<f32> {
  let r = min(i.ris.x, min(i.half.x, i.half.y));
  let s = max(i.ris.z, 0.7);
  let hard = i.ris.z < 2.0;
  let pt = i.p / max(u.ppp, 0.5);
  // the pen's hand: the edge wanders a little, and the line swells and thins along its length
  let boil = vec2(u.seed * 17.31, u.seed * 5.13);
  let wob = (noise2(pt / 5.0 + boil) - 0.5) * select(0.0, 1.1 * u.ppp, hard);
  let d = box(i.q, i.half, r) + wob;
  // which way the edge faces on the screen, for the brush's weight (taken before any branch)
  let g = vec2(dpdx(d), dpdy(d));
  if (i.ris.y <= 0.0) {
    let cov = clamp(0.5 - d / s, 0.0, 1.0);
    return vec4(i.fill.rgb * i.fill.a, i.fill.a) * cov;
  }
  // a brush, not a pen: the line is heavy on the side away from the light (below and to the right) and
  // thins to a hair on the lit side, and now and then the brush lifts and the line tapers away to nothing
  let nrm = g / max(length(g), 1e-4);
  let shade = smoothstep(-0.75, 0.85, dot(nrm, vec2(0.45, 0.89)));
  let lift = smoothstep(0.18, 0.42, noise2(pt / 11.0 + boil.yx * 0.7));
  let swell = mix(0.55, 1.45, noise2(pt / 38.0 + boil.yx * 0.3));
  let press = mix(0.7, 1.3, i.ris.w);
  let weight = min(mix(0.3, 1.6, shade) * swell * press, 2.2) * mix(0.08, 1.0, lift);
  let ink = i.ris.y * weight;
  // the line: a band just inside the edge; the paint behind it, off register
  let line_a = clamp(0.5 - (abs(d + ink * 0.5) - ink * 0.5) / s, 0.0, 1.0) * i.line.a;
  let qf = i.q - i.reg;
  let df = box(qf, i.half, r) + wob * 0.5 + i.ris.y * 0.5;
  let paint_a = clamp(0.5 - df / s, 0.0, 1.0) * i.fill.a;
  let paint = vec4(i.fill.rgb * paint_a, paint_a);
  return vec4(i.line.rgb * line_a, line_a) + paint * (1.0 - line_a);
}
"#;

/// An 8-bit picture the size of the screen that marks are drawn into.
pub struct Sheet {
    pub texture: wgpu::Texture,
    pub view: wgpu::TextureView,
    pub size: [u32; 2],
}

pub const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

impl Sheet {
    pub fn new(gpu: &Gpu, size: [u32; 2], label: &str) -> Sheet {
        let size = [size[0].max(1), size[1].max(1)];
        let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width: size[0],
                height: size[1],
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let view = texture.create_view(&Default::default());
        Sheet {
            texture,
            view,
            size,
        }
    }
}

/// The inker and painter: marks pushed in order, drawn into a sheet.
pub struct Cels {
    pipeline: wgpu::RenderPipeline,
    /// a uniform, a bind group, a buffer and its capacity for each sheet drawn in one frame (the queue's
    /// writes all land before the frame's passes run, so each sheet's marks need their own buffer)
    slots: Vec<Slot>,
    pub marks: Vec<Mark>,
    /// the next render's drawing (its line boils from one to the next) and pixels a point
    pub seed: f32,
    pub ppp: f32,
}

struct Slot {
    bind: wgpu::BindGroup,
    uniform: wgpu::Buffer,
    buffer: wgpu::Buffer,
    cap: usize,
}

/// The sheets drawn in a frame: the background, the held cel, the action cel.
pub const SLOTS: usize = 3;

impl Cels {
    pub fn new(gpu: &Gpu) -> Cels {
        let dev = &gpu.device;
        let shader = gpu.shader("dominoes cel", WGSL);
        let bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("cel"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let layout = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("cel"),
            bind_group_layouts: &[Some(&bgl)],
            immediate_size: 0,
        });
        let attrs = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x2, 3 => Float32x4, 4 => Float32x4, 5 => Float32x4];
        let pipeline = dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("cel"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Mark>() as u64,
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
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: FORMAT,
                    blend: Some(Gpu::over()),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            multiview_mask: None,
            cache: None,
        });
        let slots = (0..SLOTS)
            .map(|_| {
                let uniform = dev.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("cel u"),
                    size: 16,
                    usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
                let bind = dev.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("cel"),
                    layout: &bgl,
                    entries: &[wgpu::BindGroupEntry {
                        binding: 0,
                        resource: uniform.as_entire_binding(),
                    }],
                });
                Slot {
                    bind,
                    uniform,
                    buffer: Cels::make_buffer(gpu, 1024),
                    cap: 1024,
                }
            })
            .collect();
        Cels {
            pipeline,
            slots,
            marks: Vec::with_capacity(1024),
            seed: 0.0,
            ppp: 1.0,
        }
    }

    fn make_buffer(gpu: &Gpu, cap: usize) -> wgpu::Buffer {
        gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("cel marks"),
            size: (cap * std::mem::size_of::<Mark>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    /// Draws (and forgets) the marks into `sheet` through slot `slot` (one a sheet a frame), cleared first
    /// to `clear` (straight RGBA).
    pub fn render(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        (sheet, slot): (&Sheet, usize),
        clear: [f64; 4],
    ) {
        // (a storm can't grow it past this: what's beyond is left off)
        self.marks.truncate(40_000);
        let sl = &mut self.slots[slot.min(SLOTS - 1)];
        if self.marks.len() > sl.cap {
            sl.cap = self.marks.len().next_power_of_two();
            sl.buffer = Cels::make_buffer(gpu, sl.cap);
        }
        gpu.queue.write_buffer(
            &sl.uniform,
            0,
            bytemuck::cast_slice(&[
                sheet.size[0] as f32,
                sheet.size[1] as f32,
                self.seed.rem_euclid(997.0),
                self.ppp,
            ]),
        );
        if !self.marks.is_empty() {
            gpu.queue
                .write_buffer(&sl.buffer, 0, bytemuck::cast_slice(&self.marks));
        }
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("cel"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &sheet.view,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: clear[0] * clear[3],
                        g: clear[1] * clear[3],
                        b: clear[2] * clear[3],
                        a: clear[3],
                    }),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        if !self.marks.is_empty() {
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &sl.bind, &[]);
            pass.set_vertex_buffer(0, sl.buffer.slice(..));
            pass.draw(0..6, 0..self.marks.len() as u32);
        }
        drop(pass);
        self.marks.clear();
    }
}

/// A brush: marks in points, turned to pixels.
pub struct Brush<'a> {
    pub marks: &'a mut Vec<Mark>,
    pub ppp: f32,
    /// the inked line's width (points)
    pub line: f32,
    pub ink: [f32; 4],
}

impl Brush<'_> {
    /// A box `half` (points) about `c`, along `axis`, its corners rounded `round`; inked when `inked`.
    pub fn rbox(
        &mut self,
        c: [f64; 2],
        half: [f64; 2],
        axis: [f64; 2],
        round: f64,
        fill: [f32; 4],
        inked: bool,
    ) {
        let k = self.ppp;
        let n = (axis[0] * axis[0] + axis[1] * axis[1]).sqrt().max(1e-9);
        self.marks.push(Mark {
            c: [c[0] as f32 * k, c[1] as f32 * k],
            half: [half[0] as f32 * k, half[1] as f32 * k],
            axis: [(axis[0] / n) as f32, (axis[1] / n) as f32],
            round: round as f32 * k,
            ink: if inked { self.line * k } else { 0.0 },
            soft: 0.8,
            _p: 0.0,
            fill,
            line: self.ink,
        });
    }

    /// A disc of radius `r`.
    pub fn disc(&mut self, c: [f64; 2], r: f64, fill: [f32; 4], inked: bool) {
        self.rbox(c, [r, r], [1.0, 0.0], r, fill, inked);
    }

    /// A stroke from `a` to `b`, `r` thick either side, round at the ends.
    pub fn stroke(&mut self, a: [f64; 2], b: [f64; 2], r: f64, fill: [f32; 4], inked: bool) {
        let d = [b[0] - a[0], b[1] - a[1]];
        let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
        let axis = if len > 1e-9 { d } else { [1.0, 0.0] };
        let c = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
        self.rbox(c, [len * 0.5 + r, r], axis, r, fill, inked);
    }

    /// A soft, unlined mark (a shadow, a glow): `soft` points of blur.
    pub fn soft(
        &mut self,
        c: [f64; 2],
        half: [f64; 2],
        axis: [f64; 2],
        round: f64,
        soft: f64,
        fill: [f32; 4],
    ) {
        self.rbox(c, half, axis, round, fill, false);
        if let Some(m) = self.marks.last_mut() {
            m.soft = (soft as f32 * self.ppp).max(0.8);
        }
    }
}
