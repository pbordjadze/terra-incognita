//! Pen and paper: what a page is drawn with. Every mark is ink (black) or paper (white, the white of a
//! cutting laid over what is under it), laid on the CPU as triangles in the order they go down, and drawn
//! in one pass into the plate (`plate.rs` lays the pages, `figure.rs` the runners) that the camera then
//! shoots (`film.wgsl`).
//!
//! A pen line is a band along a polyline whose width swells and thins as a quill's does (`Pen`), its two
//! sides antialiased; a fill is a fan. A transform (`at`) places a piece: a cut-out moved and turned on its
//! pin, as the pieces of a stop-motion plate are moved between frames.

use toy_kit::Gpu;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Vert {
    pos: [f32; 2],
    /// x: how black (0 paper, 1 ink), y: across a stroke (-1..1; 0 for a fill), z: the stroke's width in
    /// pixels (0 for a fill), w: opacity.
    k: [f32; 4],
}

/// The most vertices a frame lays (more are left off).
pub const MOST: usize = 1 << 18;

/// The ink (1) and the paper (0).
pub const INK: f32 = 1.0;
pub const PAPER: f32 = 0.0;

/// A piece's place: where its pin is on the page (pixels), its turn, its scale (pixels a unit) and
/// whether it is drawn facing left.
#[derive(Clone, Copy, Debug)]
pub struct At {
    pub o: [f32; 2],
    pub turn: f32,
    pub s: f32,
    pub flip: bool,
}

impl At {
    pub fn new(o: [f32; 2], s: f32) -> At {
        At {
            o,
            turn: 0.0,
            s,
            flip: false,
        }
    }

    /// A point of the piece (units, y up) on the page.
    pub fn p(&self, q: [f32; 2]) -> [f32; 2] {
        let x = if self.flip { -q[0] } else { q[0] };
        let (s, c) = self.turn.sin_cos();
        let (x, y) = (x * c - q[1] * s, x * s + q[1] * c);
        [self.o[0] + x * self.s, self.o[1] - y * self.s]
    }

    /// A piece pinned at `q` of this one, turned `turn` more (a limb on its joint).
    pub fn child(&self, q: [f32; 2], turn: f32) -> At {
        At {
            o: self.p(q),
            turn: self.turn + if self.flip { -turn } else { turn },
            s: self.s,
            flip: self.flip,
        }
    }
}

/// The grey of a cutting's shadow on the plate: the high-contrast stock breaks it into grain.
pub const SHADE: f32 = 0.5;

/// How a cutting is laid: the paper left round its drawing by the scissors (pixels), and the shadow it
/// casts on what is under it, lifted on its acetate under the stand's lamp (pixels across and down).
#[derive(Clone, Copy, Debug)]
pub struct Cut {
    pub margin: f32,
    pub shadow: [f32; 2],
    pub seed: f32,
}

impl Cut {
    /// A figure's cutting at `s` pixels a unit: a margin of paper round it and a shadow under it.
    pub fn figure(s: f32, seed: f32) -> Cut {
        Cut {
            margin: (s * 0.014).max(2.0),
            shadow: [(s * 0.02).max(2.5), (s * 0.014).max(2.0)],
            seed,
        }
    }

    /// A layer of scenery: cut close to its line, lying nearly flat on the one below.
    pub fn layer(pen: f32, seed: f32) -> Cut {
        Cut {
            margin: 0.0,
            shadow: [pen * 2.2, pen * 1.4],
            seed,
        }
    }
}

/// What is laid now: as drawn, or the cutting's shadow or its paper edge (every mark forced to one
/// colour, grown by the margin, moved by the shadow's offset).
#[derive(Clone, Copy, Debug, Default)]
struct Lay {
    force: Option<f32>,
    grow: f32,
    shift: [f32; 2],
    seed: f32,
}

/// A frame's marks.
pub struct Ink {
    v: Vec<Vert>,
    /// How opaque what is laid now is (a figure dissolving in or out).
    pub alpha: f32,
    lay: Lay,
    /// What a cutting laid last (the close-up) must leave in sight: the names and the runners, the
    /// huts, as boxes (left, top, right, bottom) in page pixels.
    pub keep: Vec<[f32; 4]>,
    /// The runners' names asked for while the scene is laid, lettered together once it is
    /// (`marks::names`), so none crowds another or runs past the frame.
    pub labels: Vec<Label>,
    /// Where those names' slips were laid (left, top, right, bottom), in page pixels.
    pub slips: Vec<[f32; 4]>,
    /// What the names must keep off besides each other (the quipu held up, the keeper's head).
    pub off: Vec<[f32; 4]>,
}

/// A runner's name to letter over his head: whose, where his feet are, his height, how opaque.
#[derive(Clone, Copy, Debug)]
pub struct Label {
    pub seat: u8,
    pub feet: [f32; 2],
    pub s: f32,
    pub alpha: f32,
}

/// The most boxes kept in sight on one page.
const KEPT: usize = 48;
/// The most names on one page.
pub const LABELS: usize = 16;

impl Default for Ink {
    fn default() -> Ink {
        Ink {
            v: Vec::with_capacity(MOST / 2),
            alpha: 1.0,
            lay: Lay::default(),
            keep: Vec::with_capacity(KEPT),
            labels: Vec::with_capacity(LABELS),
            slips: Vec::with_capacity(LABELS),
            off: Vec::with_capacity(4),
        }
    }
}

impl Ink {
    pub fn clear(&mut self) {
        self.v.clear();
        self.alpha = 1.0;
        self.lay = Lay::default();
        self.keep.clear();
        self.labels.clear();
        self.slips.clear();
        self.off.clear();
    }

    /// Asks the close-up to leave this box in sight.
    pub fn keep_clear(&mut self, b: [f32; 4]) {
        if self.keep.len() < KEPT && b.iter().all(|v| v.is_finite()) {
            self.keep.push(b);
        }
    }

    /// Asks the names to keep off this box.
    pub fn keep_off(&mut self, b: [f32; 4]) {
        if self.off.len() < 4 && b.iter().all(|v| v.is_finite()) {
            self.off.push(b);
        }
    }

    /// Lays a cutting as it lies under the camera: first the shadow it casts, then the paper the scissors
    /// left round its lines (a ragged edge), then the drawing itself. `draw` is called once for each.
    pub fn cut<R>(&mut self, c: Cut, mut draw: impl FnMut(&mut Ink) -> R) -> R {
        let alpha = self.alpha;
        self.lay = Lay {
            force: Some(SHADE),
            grow: c.margin,
            shift: c.shadow,
            seed: c.seed,
        };
        draw(self);
        self.alpha = alpha;
        if c.margin > 0.0 {
            self.lay = Lay {
                force: Some(PAPER),
                grow: c.margin,
                shift: [0.0, 0.0],
                seed: c.seed,
            };
            draw(self);
            self.alpha = alpha;
        }
        self.lay = Lay::default();
        draw(self)
    }

    /// The scissors' margin `along` pixels into a line: never even, as a hand cuts.
    fn grow(&self, along: f32) -> f32 {
        let l = &self.lay;
        if l.grow <= 0.0 {
            return 0.0;
        }
        let s = l.seed * 3.7;
        let w = (along * 0.09 + s).sin() * 0.3 + (along * 0.31 + s * 2.3).sin() * 0.18;
        l.grow * (0.95 + w)
    }

    pub fn len(&self) -> usize {
        self.v.len()
    }

    pub fn is_empty(&self) -> bool {
        self.v.is_empty()
    }

    fn push(&mut self, p: [f32; 2], mut k: [f32; 4]) {
        if let Some(c) = self.lay.force {
            k[0] = c;
        }
        let p = [p[0] + self.lay.shift[0], p[1] + self.lay.shift[1]];
        if p[0].is_finite() && p[1].is_finite() {
            self.v.push(Vert { pos: p, k });
        } else {
            self.v.push(Vert {
                pos: [0.0, 0.0],
                k: [0.0, 0.0, 0.0, 0.0],
            });
        }
    }

    fn room(&self, n: usize) -> bool {
        self.v.len() + n <= MOST
    }

    /// A filled triangle (page pixels).
    pub fn tri(&mut self, a: [f32; 2], b: [f32; 2], c: [f32; 2], ink: f32) {
        if !self.room(3) {
            return;
        }
        let k = [ink, 0.0, 0.0, self.alpha];
        self.push(a, k);
        self.push(b, k);
        self.push(c, k);
    }

    /// A filled polygon, fanned from its first point (convex, or star-shaped about it).
    pub fn fill(&mut self, pts: &[[f32; 2]], ink: f32) {
        for i in 1..pts.len().saturating_sub(1) {
            self.tri(pts[0], pts[i], pts[i + 1], ink);
        }
    }

    /// The band between two lines of points (a strip of quads), filled.
    pub fn band(&mut self, top: &[[f32; 2]], bottom: &[[f32; 2]], ink: f32) {
        for i in 1..top.len().min(bottom.len()) {
            self.tri(top[i - 1], top[i], bottom[i], ink);
            self.tri(top[i - 1], bottom[i], bottom[i - 1], ink);
        }
    }

    /// A disc.
    pub fn dot(&mut self, c: [f32; 2], r: f32, ink: f32) {
        let r = r + self.grow(c[0] + c[1]);
        let n = ((r * 0.8) as usize).clamp(6, 20);
        let mut prev = [c[0] + r, c[1]];
        for i in 1..=n {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            let p = [c[0] + r * a.cos(), c[1] + r * a.sin()];
            self.tri(c, prev, p, ink);
            prev = p;
        }
    }

    /// A pen line along `pts` (page pixels), `w` wide, its width swelling by `pen` along it.
    pub fn line(&mut self, pts: &[[f32; 2]], w: f32, ink: f32, pen: Pen) {
        let n = pts.len();
        if n < 2 || !self.room(6 * n) {
            return;
        }
        let mut along = 0.0;
        let mut sides: Option<([f32; 2], [f32; 2], f32)> = None;
        for i in 0..n {
            let prev = pts[i.saturating_sub(1)];
            let next = pts[(i + 1).min(n - 1)];
            let d = [next[0] - prev[0], next[1] - prev[1]];
            let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-4);
            if i > 0 {
                let s = [pts[i][0] - pts[i - 1][0], pts[i][1] - pts[i - 1][1]];
                along += (s[0] * s[0] + s[1] * s[1]).sqrt();
            }
            let ww = (w * pen.at(along)).max(0.6) + 2.0 * self.grow(along + pts[0][0]);
            let half = ww * 0.5 + 0.75;
            let nrm = [-d[1] / l * half, d[0] / l * half];
            let a = [pts[i][0] + nrm[0], pts[i][1] + nrm[1]];
            let b = [pts[i][0] - nrm[0], pts[i][1] - nrm[1]];
            if let Some((pa, pb, pw)) = sides {
                let k0 = [ink, 1.0, pw, self.alpha];
                let k1 = [ink, -1.0, pw, self.alpha];
                let k2 = [ink, 1.0, ww, self.alpha];
                let k3 = [ink, -1.0, ww, self.alpha];
                self.push(pa, k0);
                self.push(a, k2);
                self.push(b, k3);
                self.push(pa, k0);
                self.push(b, k3);
                self.push(pb, k1);
            }
            sides = Some((a, b, ww));
        }
        // round the ends, as a quill's dab does
        let r0 = (w * pen.at(0.0) * 0.5).max(0.3);
        let r1 = (w * pen.at(along) * 0.5).max(0.3);
        self.dot(pts[0], r0, ink);
        self.dot(pts[n - 1], r1, ink);
    }

    /// A ring of pen.
    pub fn circle(&mut self, c: [f32; 2], r: f32, w: f32, ink: f32, pen: Pen) {
        let n = ((r * 0.5) as usize).clamp(10, 40);
        let pts: Vec<[f32; 2]> = (0..=n)
            .map(|i| {
                let a = i as f32 / n as f32 * std::f32::consts::TAU;
                [c[0] + r * a.cos(), c[1] + r * a.sin()]
            })
            .collect();
        self.line(&pts, w, ink, pen);
    }

    /// A piece outlined in pen and filled with paper (a cutting): `pts` in the piece's units.
    pub fn piece(&mut self, at: &At, pts: &[[f32; 2]], w: f32, fill: f32, pen: Pen) {
        let page: Vec<[f32; 2]> = pts.iter().map(|q| at.p(*q)).collect();
        self.fill(&page, fill);
        let mut closed = page.clone();
        closed.push(page[0]);
        self.line(&closed, w, INK, pen);
    }
}

/// How a quill's line swells and thins along its length: a seed (the line's own hand) and how much.
#[derive(Clone, Copy, Debug)]
pub struct Pen {
    pub seed: f32,
    pub swell: f32,
}

impl Pen {
    pub fn steady() -> Pen {
        Pen {
            seed: 0.0,
            swell: 0.0,
        }
    }
    pub fn hand(seed: f32) -> Pen {
        Pen { seed, swell: 0.35 }
    }
    /// The width's scale `along` pixels into the line.
    pub fn at(&self, along: f32) -> f32 {
        let s = self.seed * 12.9898;
        1.0 + self.swell * ((along * 0.021 + s).sin() * 0.6 + (along * 0.057 + s * 1.7).sin() * 0.4)
    }
}

/// The plate's pass: the frame's marks drawn into the plate texture.
pub struct InkPass {
    buf: wgpu::Buffer,
    uniform: wgpu::Buffer,
    bind: wgpu::BindGroup,
    pipe: toy_kit::later::Later<wgpu::RenderPipeline>,
}

const WGSL: &str = r#"
struct U { size: vec2<f32>, _p: vec2<f32> };
@group(0) @binding(0) var<uniform> u: U;
struct VI { @location(0) pos: vec2<f32>, @location(1) k: vec4<f32> };
struct VO { @builtin(position) pos: vec4<f32>, @location(0) k: vec4<f32> };
@vertex fn vs_main(v: VI) -> VO {
  var o: VO;
  o.pos = vec4<f32>(v.pos.x / u.size.x * 2.0 - 1.0, 1.0 - v.pos.y / u.size.y * 2.0, 0.0, 1.0);
  o.k = v.k;
  return o;
}
@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  var a = i.k.w;
  if (i.k.z > 0.0) {
    // a stroke: covered to within half a pixel of its sides
    let half = i.k.z * 0.5 + 0.75;
    let d = (1.0 - abs(i.k.y)) * half;
    a = a * clamp(d - 0.25, 0.0, 1.0);
  }
  let c = 1.0 - i.k.x;
  return vec4<f32>(vec3<f32>(c) * a, a);
}
"#;

impl InkPass {
    pub fn new(gpu: &Gpu, format: wgpu::TextureFormat) -> InkPass {
        let dev = &gpu.device;
        let uniform = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("chasqui ink"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("chasqui ink"),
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
        });
        let bind = dev.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("chasqui ink"),
            layout: &bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            }],
        });
        let shader = gpu.shader("chasqui ink", WGSL);
        let device = dev.clone();
        let pipe = toy_kit::later::Later::new(move || {
            let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("chasqui ink"),
                bind_group_layouts: &[Some(&bgl)],
                immediate_size: 0,
            });
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("chasqui ink"),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs_main"),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: std::mem::size_of::<Vert>() as u64,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x4],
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
                        format,
                        blend: Some(Gpu::over()),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                    compilation_options: Default::default(),
                }),
                multiview_mask: None,
                cache: None,
            })
        });
        InkPass {
            buf: gpu.buffer(&wgpu::BufferDescriptor {
                label: Some("chasqui marks"),
                size: (MOST * std::mem::size_of::<Vert>()) as u64,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
            uniform,
            bind,
            pipe,
        }
    }

    pub fn ready(&mut self) -> bool {
        self.pipe.ready()
    }

    /// Clears the plate to paper and lays the marks on it.
    pub fn draw(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        size: [u32; 2],
        ink: &Ink,
    ) {
        let n = ink.v.len().min(MOST);
        let u = [size[0] as f32, size[1] as f32, 0.0, 0.0];
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::cast_slice(&u));
        if n > 0 {
            gpu.queue
                .write_buffer(&self.buf, 0, bytemuck::cast_slice(&ink.v[..n]));
        }
        let pipe = self.pipe.wait();
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("chasqui plate"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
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
            pass.set_pipeline(pipe);
            pass.set_bind_group(0, &self.bind, &[]);
            pass.set_vertex_buffer(0, self.buf.slice(..));
            pass.draw(0..n as u32, 0..1);
        }
    }
}
