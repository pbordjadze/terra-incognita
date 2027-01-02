//! The plates. An offset label is printed from one plate for each ink, and each plate holds only where its ink
//! goes and how much (solid, or a tint the halftone screen breaks into dots). Here the picture is made as its
//! separations directly: every shape says how much of each ink it carries, and is drawn into two textures
//! side by side (`A`: yellow, red, blue; `B`: black, pink, buff). A shape knocks out what is under it on the plates
//! it is drawn on (as a separator cut each colour's shape out of the others), and on the plates it isn't on it
//! leaves what is there: black key lines overprint the colours beneath, as a printer's black does.
//!
//! The shapes are signed distances: capsules (a disc when its two ends meet), tapered strokes (a capsule
//! with a radius at each end, a brush's swell), rings, rounded boxes turned to any angle, and triangles (rays, star points, arrowheads), with a soft edge of about a pixel. One instanced
//! draw a plate set, into one vertex buffer kept between frames.

use bytemuck::{Pod, Zeroable};
use toy_kit::Gpu;

/// How much of each ink: yellow, red (a warm vermilion), blue, black, pink, and buff (a spot ink mixed for
/// the plywood and the skin). 0..1: 1 a solid, less a tint the screen breaks into dots.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ink {
    pub y: f32,
    pub r: f32,
    pub b: f32,
    pub k: f32,
    pub p: f32,
    pub f: f32,
}

impl Ink {
    pub const PAPER: Ink = Ink {
        y: 0.0,
        r: 0.0,
        b: 0.0,
        k: 0.0,
        p: 0.0,
        f: 0.0,
    };
    pub const fn new(y: f32, r: f32, b: f32, k: f32, p: f32) -> Ink {
        Ink {
            y,
            r,
            b,
            k,
            p,
            f: 0.0,
        }
    }
    /// The same inks with buff added.
    pub const fn buff(self, f: f32) -> Ink {
        Ink { f, ..self }
    }
    pub const fn k(k: f32) -> Ink {
        Ink::new(0.0, 0.0, 0.0, k, 0.0)
    }
}

/// Which plates a shape is drawn on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum On {
    /// Every plate: it knocks out whatever is under it.
    All,
    /// The colour plates only: the black above stays.
    Colour,
    /// The black and pink plate only: overprinted on the colours.
    Key,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
struct Shape {
    a: [f32; 2],
    b: [f32; 2],
    /// radius (capsule, ring, box corner, triangle half-width), ring width or box turn, soft, kind
    r: [f32; 4],
    color: [f32; 4],
    /// A circle the shape is cut to (centre, radius; a radius of 0 cuts nothing).
    clip: [f32; 4],
}

const CAPSULE: f32 = 0.0;
const RING: f32 = 1.0;
const BOX: f32 = 2.0;
const TRI: f32 = 3.0;
const CONE: f32 = 4.0;

const WGSL: &str = r#"
struct U { size: vec2<f32>, _p: vec2<f32> };
@group(0) @binding(0) var<uniform> u: U;
struct S { @location(0) a: vec2<f32>, @location(1) b: vec2<f32>, @location(2) r: vec4<f32>, @location(3) color: vec4<f32>, @location(4) clip: vec4<f32> };
struct O { @builtin(position) pos: vec4<f32>, @location(0) p: vec2<f32>, @location(1) a: vec2<f32>, @location(2) b: vec2<f32>, @location(3) r: vec4<f32>, @location(4) color: vec4<f32>, @location(5) clip: vec4<f32> };

fn reach(s: S) -> vec4<f32> {
  // the quad's corners: min and max, covering the shape and its soft edge
  let k = s.r.w;
  let pad = s.r.z * 2.0 + 2.0;
  if (k < 0.5) { let m = s.r.x + pad; return vec4<f32>(min(s.a, s.b) - m, max(s.a, s.b) + m); }
  if (k < 1.5) { let m = s.r.x + s.r.y + pad; return vec4<f32>(s.a - m, s.a + m); }
  if (k < 2.5) { let m = length(s.b) + s.r.x + pad; return vec4<f32>(s.a - m, s.a + m); }
  let m = max(s.r.x, s.r.y) + pad;
  return vec4<f32>(min(s.a, s.b) - m, max(s.a, s.b) + m);
}

@vertex fn vs_main(@builtin(vertex_index) vi: u32, s: S) -> O {
  let box = reach(s);
  let c = array<vec2<f32>, 6>(vec2(0.0,0.0), vec2(1.0,0.0), vec2(1.0,1.0), vec2(0.0,0.0), vec2(1.0,1.0), vec2(0.0,1.0))[vi];
  let p = mix(box.xy, box.zw, c);
  var o: O;
  o.pos = vec4<f32>(p.x / u.size.x * 2.0 - 1.0, 1.0 - p.y / u.size.y * 2.0, 0.0, 1.0);
  o.p = p; o.a = s.a; o.b = s.b; o.r = s.r; o.color = s.color; o.clip = s.clip;
  return o;
}

fn sd_capsule(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>, r: f32) -> f32 {
  let ab = b - a;
  let h = clamp(dot(p - a, ab) / max(dot(ab, ab), 1e-6), 0.0, 1.0);
  return length(p - a - ab * h) - r;
}

@fragment fn fs_main(i: O) -> @location(0) vec4<f32> {
  let k = i.r.w;
  var d = 0.0;
  if (k < 0.5) {
    d = sd_capsule(i.p, i.a, i.b, i.r.x);
  } else if (k < 1.5) {
    d = abs(length(i.p - i.a) - i.r.x) - i.r.y * 0.5;
  } else if (k < 2.5) {
    // a box: half extents b, corner radius r.x, turned by r.y
    let cs = cos(i.r.y); let sn = sin(i.r.y);
    let q0 = i.p - i.a;
    let q = vec2<f32>(cs * q0.x + sn * q0.y, -sn * q0.x + cs * q0.y);
    let e = abs(q) - i.b + vec2<f32>(i.r.x, i.r.x);
    d = length(max(e, vec2<f32>(0.0, 0.0))) + min(max(e.x, e.y), 0.0) - i.r.x;
  } else if (k > 3.5) {
    // a tapered stroke: radius r.x at a, r.y at b (an uneven capsule)
    let ax = i.b - i.a;
    let h = length(ax);
    let r1 = i.r.x; let r2 = i.r.y;
    if (h <= abs(r1 - r2) + 1e-3) {
      d = length(i.p - select(i.b, i.a, r1 >= r2)) - max(r1, r2);
    } else {
      let t = ax / h;
      let n = vec2<f32>(-t.y, t.x);
      let q = vec2<f32>(abs(dot(i.p - i.a, n)), dot(i.p - i.a, t));
      let bb = (r1 - r2) / h;
      let aa = sqrt(max(1.0 - bb * bb, 0.0));
      let kk = dot(q, vec2<f32>(-bb, aa));
      if (kk < 0.0) { d = length(q) - r1; }
      else if (kk > aa * h) { d = length(q - vec2<f32>(0.0, h)) - r2; }
      else { d = dot(q, vec2<f32>(aa, bb)) - r1; }
    }
  } else {
    // a triangle: apex a, base centred on b, half-width r.x at the base
    let ax = i.b - i.a;
    let l = max(length(ax), 1e-4);
    let t = ax / l;
    let n = vec2<f32>(-t.y, t.x);
    let q = vec2<f32>(dot(i.p - i.a, t), abs(dot(i.p - i.a, n)));
    // the slanted side, from the apex (0,0) to (l, w)
    let w = i.r.x;
    let e = vec2<f32>(l, w);
    let h = clamp(dot(q, e) / dot(e, e), 0.0, 1.0);
    let side = length(q - e * h);
    let inside = q.x <= l && q.y * l <= w * q.x;
    let base = select(1e9, length(q - vec2<f32>(l, min(q.y, w))), q.x > l);
    d = min(side, base);
    if (inside) { d = -min(side, l - q.x); }
  }
  if (i.clip.z > 0.0) { d = max(d, length(i.p - i.clip.xy) - i.clip.z); }
  let s = max(i.r.z, 0.6);
  let a = clamp(0.5 - d / s, 0.0, 1.0);
  return i.color * a;
}
"#;

/// A frame's plates: the shapes asked for, drawn into the two halves of one texture.
pub struct Plates {
    shapes: Vec<(Shape, On, Ink)>,
    /// The circle shapes are cut to now (plate pixels), if any.
    clip: [f32; 4],
    pending: Vec<Shape>,
    /// The draw's runs: instances `start..end`, and whether they print only the buff of plate set B (a colour
    /// shape: it knocks out the buff under it, as it does the yellow, red and blue, but not the black or pink).
    runs: Vec<(u32, u32, bool)>,
    pipeline: wgpu::RenderPipeline,
    buff_only: wgpu::RenderPipeline,
    bind: wgpu::BindGroup,
    uniform: wgpu::Buffer,
    buffer: wgpu::Buffer,
    capacity: usize,
    /// Pixels of the plate a point of the screen.
    pub k: f32,
    /// One plate set's size in pixels, and the gutter between the two.
    pub size: [u32; 2],
    pub texture: wgpu::Texture,
    pub view: wgpu::TextureView,
}

/// The gutter between the two halves (px), wider than any shape's soft edge.
pub const GUTTER: u32 = 16;
pub const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

impl Plates {
    /// Plates for a screen of `points`, made at `k` pixels a point.
    pub fn new(gpu: &Gpu, points: [f64; 2], k: f32) -> Plates {
        let dev = &gpu.device;
        let shader = gpu.shader("carrom plates", WGSL);
        let uniform = dev.create_buffer(&wgpu::BufferDescriptor {
            label: Some("carrom plates u"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("carrom plates"),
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
            label: Some("carrom plates"),
            layout: &bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            }],
        });
        let layout = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("carrom plates"),
            bind_group_layouts: &[Some(&bgl)],
            immediate_size: 0,
        });
        let attrs = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x4, 3 => Float32x4, 4 => Float32x4];
        let make = |mask: wgpu::ColorWrites| {
            dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("carrom plates"),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs_main"),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: std::mem::size_of::<Shape>() as u64,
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
                        write_mask: mask,
                    })],
                    compilation_options: Default::default(),
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let pipeline = make(wgpu::ColorWrites::ALL);
        let buff_only = make(wgpu::ColorWrites::BLUE | wgpu::ColorWrites::ALPHA);
        let capacity = 1024;
        let buffer = Self::buffer(gpu, capacity);
        let (size, texture, view) = Self::texture(gpu, points, k);
        Plates {
            shapes: Vec::with_capacity(capacity),
            clip: [0.0; 4],
            pending: Vec::with_capacity(capacity * 2),
            runs: Vec::with_capacity(64),
            pipeline,
            buff_only,
            bind,
            uniform,
            buffer,
            capacity,
            k,
            size,
            texture,
            view,
        }
    }

    fn buffer(gpu: &Gpu, n: usize) -> wgpu::Buffer {
        gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("carrom shapes"),
            size: (n * std::mem::size_of::<Shape>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    fn texture(
        gpu: &Gpu,
        points: [f64; 2],
        k: f32,
    ) -> ([u32; 2], wgpu::Texture, wgpu::TextureView) {
        let size = [
            ((points[0] * k as f64).ceil() as u32).max(1),
            ((points[1] * k as f64).ceil() as u32).max(1),
        ];
        let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("carrom plates"),
            size: wgpu::Extent3d {
                width: size[0] * 2 + GUTTER,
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
        (size, texture, view)
    }

    fn push(&mut self, mut s: Shape, on: On, ink: Ink) {
        if !(s.a.iter().chain(&s.b).chain(&s.r).all(|x| x.is_finite())) {
            return;
        }
        for v in s.a.iter_mut().chain(s.b.iter_mut()) {
            *v *= self.k;
        }
        s.r[0] *= self.k;
        if s.r[3] == RING || s.r[3] == CONE {
            s.r[1] *= self.k;
        }
        s.r[2] = (s.r[2] * self.k).max(0.7);
        s.clip = self.clip;
        self.shapes.push((s, on, ink));
    }

    /// Cuts the shapes drawn from now on to the circle at `c` (points) of radius `r`; None stops cutting.
    pub fn clip(&mut self, circle: Option<([f64; 2], f64)>) {
        self.clip = match circle {
            Some((c, r)) if c.iter().all(|x| x.is_finite()) && r.is_finite() && r > 0.0 => [
                c[0] as f32 * self.k,
                c[1] as f32 * self.k,
                r as f32 * self.k,
                0.0,
            ],
            _ => [0.0; 4],
        };
    }

    /// A disc at `c` (points) of radius `r`.
    pub fn disc(&mut self, c: [f64; 2], r: f64, on: On, ink: Ink) {
        self.line(c, c, r, on, ink);
    }

    /// A round-capped stroke from `a` to `b`, `r` half its width.
    pub fn line(&mut self, a: [f64; 2], b: [f64; 2], r: f64, on: On, ink: Ink) {
        self.push(shape(a, b, [r as f32, 0.0, 0.6, CAPSULE]), on, ink);
    }

    /// A stroke from `a` (radius `ra`) to `b` (radius `rb`), swelling or tapering between, as a brush does.
    pub fn cone(&mut self, a: [f64; 2], b: [f64; 2], ra: f64, rb: f64, on: On, ink: Ink) {
        self.push(shape(a, b, [ra as f32, rb as f32, 0.6, CONE]), on, ink);
    }

    /// A ring at radius `r`, `w` wide.
    pub fn ring(&mut self, c: [f64; 2], r: f64, w: f64, on: On, ink: Ink) {
        self.push(shape(c, c, [r as f32, w as f32, 0.6, RING]), on, ink);
    }

    /// A box centred at `c`, `half` its half extents, corners rounded by `round`, turned by `angle`
    /// (radians, clockwise on the screen).
    pub fn rect(&mut self, c: [f64; 2], half: [f64; 2], round: f64, angle: f64, on: On, ink: Ink) {
        self.push(
            shape(c, half, [round as f32, -angle as f32, 0.6, BOX]),
            on,
            ink,
        );
    }

    /// A triangle from its apex to the middle of its base, `w` half the base.
    pub fn tri(&mut self, apex: [f64; 2], base: [f64; 2], w: f64, on: On, ink: Ink) {
        self.push(shape(apex, base, [w as f32, 0.0, 0.6, TRI]), on, ink);
    }

    /// Draws the frame's shapes into the plates (clearing them to bare paper first) and forgets them.
    pub fn render(&mut self, gpu: &Gpu, enc: &mut wgpu::CommandEncoder) {
        self.pending.clear();
        self.runs.clear();
        let w = self.size[0] as f32 + GUTTER as f32;
        for &(s, on, ink) in &self.shapes {
            if on != On::Key {
                self.pending.push(Shape {
                    color: [ink.y, ink.r, ink.b, 1.0],
                    ..s
                });
            }
        }
        let mut run = (0u32, false);
        for &(s, on, ink) in &self.shapes {
            let mut t = s;
            t.a[0] += w;
            t.clip[0] += w;
            if t.r[3] == CAPSULE || t.r[3] == TRI || t.r[3] == CONE {
                t.b[0] += w;
            }
            t.color = [ink.k, ink.p, ink.f, 1.0];
            let only = on == On::Colour;
            let at = self.pending.len() as u32;
            if only != run.1 {
                self.runs.push((run.0, at, run.1));
                run = (at, only);
            }
            self.pending.push(t);
        }
        self.runs.push((run.0, self.pending.len() as u32, run.1));
        self.shapes.clear();
        self.clip = [0.0; 4];
        let n = self.pending.len();
        if n > self.capacity {
            self.capacity = n.next_power_of_two();
            self.buffer = Self::buffer(gpu, self.capacity);
        }
        let full = [self.size[0] * 2 + GUTTER, self.size[1]];
        gpu.queue.write_buffer(
            &self.uniform,
            0,
            bytemuck::cast_slice(&[full[0] as f32, full[1] as f32, 0.0, 0.0]),
        );
        if n > 0 {
            gpu.queue
                .write_buffer(&self.buffer, 0, bytemuck::cast_slice(&self.pending));
        }
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("carrom plates"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &self.view,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        if n > 0 {
            pass.set_bind_group(0, &self.bind, &[]);
            pass.set_vertex_buffer(0, self.buffer.slice(..));
            for &(a, b, only) in &self.runs {
                if b > a {
                    pass.set_pipeline(if only {
                        &self.buff_only
                    } else {
                        &self.pipeline
                    });
                    pass.draw(0..6, a..b);
                }
            }
        }
    }
}

fn shape(a: [f64; 2], b: [f64; 2], r: [f32; 4]) -> Shape {
    Shape {
        a: [a[0] as f32, a[1] as f32],
        b: [b[0] as f32, b[1] as f32],
        r,
        color: [0.0; 4],
        clip: [0.0; 4],
    }
}
