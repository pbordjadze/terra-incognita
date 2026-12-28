//! The painter's hand and its brushes. Every mark on the sheet is a stroke of gouache (`brush.wgsl`) laid by
//! the hand here: shapes are filled as a painter fills them, in rows of strokes that follow a direction,
//! each a little off the last, each of its own mix of the colour, so no two sheets are painted alike.
//! Everything is in pixels from the top left.

use bytemuck::{Pod, Zeroable};
use toy_kit::Gpu;

/// One stroke (the shader's instance).
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug, Default)]
pub struct Stroke {
    pub a: [f32; 2],
    pub b: [f32; 2],
    /// half-width (px), seed, dryness, raggedness
    pub wsdr: [f32; 4],
    /// straight linear colour, alpha its cover
    pub color: [f32; 4],
    /// how it was laid: x 1 a flat wash (0 a dry stroke), y the wash's fine bristle marks
    pub look: [f32; 4],
}

impl Stroke {
    fn finite(&self) -> bool {
        self.a
            .iter()
            .chain(&self.b)
            .chain(&self.wsdr)
            .chain(&self.color)
            .chain(&self.look)
            .all(|v| v.is_finite())
    }
}

/// A small, fast, seeded random source.
#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    pub fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    /// −1..1
    pub fn signed(&mut self) -> f64 {
        self.unit() * 2.0 - 1.0
    }
    pub fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.unit()
    }
}

/// A colour from its sRGB hex.
pub fn hex(c: u32) -> [f32; 3] {
    let f = |v: u32| {
        let x = v as f32 / 255.0;
        if x <= 0.04045 {
            x / 12.92
        } else {
            ((x + 0.055) / 1.055).powf(2.4)
        }
    };
    [f((c >> 16) & 255), f((c >> 8) & 255), f(c & 255)]
}

pub fn mix(a: [f32; 3], b: [f32; 3], t: f64) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0) as f32;
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

pub fn scale(a: [f32; 3], k: f64) -> [f32; 3] {
    let k = k as f32;
    [a[0] * k, a[1] * k, a[2] * k]
}

/// The hand: what it has painted so far, and its unsteadiness.
pub struct Hand {
    pub strokes: Vec<Stroke>,
    pub rng: Rng,
    /// pixels a point (a brush's size follows the screen's density)
    pub ppp: f64,
    /// how far apart the hand lays its rows, as a share of the brush (less: denser)
    pub row: f64,
    /// how much each stroke's colour wanders from what was asked (hand-mixed paint)
    pub mixing: f64,
    /// how dry the brush runs at the ends of strokes (0 wet, 1 dry)
    pub dry: f64,
    /// how ragged the brush's edges (0 clean, 1 splayed)
    pub rag: f64,
    /// shifts every stroke (px): the sheet's place on the scanner
    pub shift: [f64; 2],
    /// 1 to lay flat washes (the film's large areas), 0 for dry broken strokes
    pub wash: f64,
    /// how much of the bristles' fine marks a wash keeps
    pub grain: f64,
}

impl Hand {
    pub fn new(seed: u64, ppp: f64) -> Hand {
        Hand {
            strokes: Vec::new(),
            rng: Rng::new(seed),
            ppp,
            row: 0.75,
            mixing: 0.08,
            dry: 0.35,
            rag: 0.5,
            shift: [0.0, 0.0],
            wash: 0.0,
            grain: 0.06,
        }
    }

    pub fn reseed(&mut self, seed: u64) {
        self.rng = Rng::new(seed);
    }

    /// This stroke's own mix of `c`.
    fn mixed(&mut self, c: [f32; 3]) -> [f32; 3] {
        let m = self.mixing;
        let v = 1.0 + self.rng.signed() * m;
        let warm = self.rng.signed() * m * 0.5;
        [
            (c[0] as f64 * (v + warm)) as f32,
            (c[1] as f64 * v) as f32,
            (c[2] as f64 * (v - warm)) as f32,
        ]
    }

    /// One stroke from `a` to `b`, `w` px half-wide.
    pub fn stroke(&mut self, a: [f64; 2], b: [f64; 2], w: f64, c: [f32; 3], cover: f64) {
        let col = self.mixed(c);
        let seed = self.rng.unit() * 97.0;
        let dry = (self.dry * self.rng.range(0.5, 1.3)).clamp(0.0, 1.0);
        let s = Stroke {
            a: [(a[0] + self.shift[0]) as f32, (a[1] + self.shift[1]) as f32],
            b: [(b[0] + self.shift[0]) as f32, (b[1] + self.shift[1]) as f32],
            wsdr: [w.max(0.3) as f32, seed as f32, dry as f32, self.rag as f32],
            color: [col[0], col[1], col[2], cover.clamp(0.0, 1.0) as f32],
            look: [self.wash as f32, self.grain as f32, 0.0, 0.0],
        };
        if s.finite() {
            self.strokes.push(s);
        }
    }

    /// A short dab (a touch of the brush's tip).
    pub fn dab(&mut self, c: [f64; 2], r: f64, dir: [f64; 2], col: [f32; 3], cover: f64) {
        // a touch of the tip: barely moved, so its ends make it round
        let l = r * self.rng.range(0.15, 0.8);
        let a = [c[0] - dir[0] * l * 0.5, c[1] - dir[1] * l * 0.5];
        let b = [c[0] + dir[0] * l * 0.5, c[1] + dir[1] * l * 0.5];
        self.stroke(a, b, r * 0.75, col, cover);
    }

    /// A line along `pts`, a stroke a segment (a loaded round brush drawn along a contour).
    pub fn line(&mut self, pts: &[[f64; 2]], w: f64, c: [f32; 3], cover: f64) {
        for p in pts.windows(2) {
            let j = w * 0.25;
            let a = [
                p[0][0] + self.rng.signed() * j,
                p[0][1] + self.rng.signed() * j,
            ];
            let ww = w * self.rng.range(0.8, 1.15);
            // each stroke runs on a little past the next's start, so a line never breaks
            let d = [p[1][0] - a[0], p[1][1] - a[1]];
            let b = [p[1][0] + d[0] * 0.35, p[1][1] + d[1] * 0.35];
            self.stroke(a, b, ww, c, cover);
        }
    }

    /// Fills the polygon `pts` (px) with rows of strokes laid along `dir` (unit), the brush `w` px half
    /// wide, each stroke's colour from `col` at its middle.
    pub fn fill(
        &mut self,
        pts: &[[f64; 2]],
        dir: [f64; 2],
        w: f64,
        mut col: impl FnMut(&mut Rng, [f64; 2]) -> [f32; 3],
        cover: f64,
    ) {
        if pts.len() < 3 || w.is_nan() || w <= 0.2 {
            return;
        }
        let n = [-dir[1], dir[0]];
        let along = |p: &[f64; 2]| p[0] * dir[0] + p[1] * dir[1];
        let off = |p: &[f64; 2]| p[0] * n[0] + p[1] * n[1];
        let (lo, hi) = pts.iter().fold((f64::MAX, f64::MIN), |(lo, hi), p| {
            (lo.min(off(p)), hi.max(off(p)))
        });
        let step = (w * 2.0 * self.row).max(0.6);
        if (hi - lo) / step >= 4000.0 || (hi - lo).is_nan() {
            return;
        }
        let mut o = lo + step * 0.5 * self.rng.unit();
        let mut xs: Vec<f64> = Vec::with_capacity(8);
        while o < hi {
            let oo = o + self.rng.signed() * step * 0.2;
            xs.clear();
            for k in 0..pts.len() {
                let (p, q) = (&pts[k], &pts[(k + 1) % pts.len()]);
                let (op, oq) = (off(p), off(q));
                if (op <= oo) != (oq <= oo) {
                    let u = (oo - op) / (oq - op);
                    xs.push(along(p) + (along(q) - along(p)) * u);
                }
            }
            xs.sort_by(|a, b| a.total_cmp(b));
            for span in xs.as_chunks::<2>().0 {
                self.span(span[0], span[1], oo, dir, n, w, &mut col, cover);
            }
            o += step;
        }
    }

    /// One row of a fill, from `x0` to `x1` along `dir` at `o` across: broken into strokes as long as a
    /// brushload goes, each overlapping the last.
    #[allow(clippy::too_many_arguments)] // a row's geometry: its ends, its place and the brush
    fn span(
        &mut self,
        x0: f64,
        x1: f64,
        o: f64,
        dir: [f64; 2],
        n: [f64; 2],
        w: f64,
        col: &mut impl FnMut(&mut Rng, [f64; 2]) -> [f32; 3],
        cover: f64,
    ) {
        let at = |x: f64, o: f64| [dir[0] * x + n[0] * o, dir[1] * x + n[1] * o];
        // the brush lands a little inside the edge and lifts a little past it, as a hand fills a shape
        let (x0, x1) = (x0 + w * 0.35, x1 - w * 0.2);
        if x1 <= x0 {
            let m = (x0 + x1) * 0.5;
            let c = at(m, o);
            let colour = col(&mut self.rng, c);
            self.stroke(
                at(m - w * 0.3, o),
                at(m + w * 0.3, o),
                w * 0.8,
                colour,
                cover,
            );
            return;
        }
        let mut x = x0;
        let load = w * self.rng.range(12.0, 22.0);
        while x < x1 {
            let len = load * self.rng.range(0.7, 1.2);
            let e = (x + len).min(x1);
            let tilt = self.rng.signed() * w * 0.25;
            let a = at(x, o - tilt);
            let b = at(e, o + tilt);
            let colour = col(&mut self.rng, at((x + e) * 0.5, o));
            let ww = w * self.rng.range(0.85, 1.1);
            self.stroke(a, b, ww, colour, cover);
            x = e - w * 1.6;
            if e >= x1 {
                break;
            }
        }
    }

    /// A shape painted flat, as the film's large areas are: the edge cut in first along the outline with a
    /// small brush, then the inside laid in wide wash strokes along `dir` that stop short of it, so the
    /// edge is clean and the inside even. `col` gives each stroke's colour at its middle.
    pub fn shape(
        &mut self,
        pts: &[[f64; 2]],
        dir: [f64; 2],
        w: f64,
        mut col: impl FnMut(&mut Rng, [f64; 2]) -> [f32; 3],
        cover: f64,
    ) {
        if pts.len() < 3 || !(w > 0.2) {
            return;
        }
        let (wash, rag, dry, row) = (self.wash, self.rag, self.dry, self.row);
        self.wash = 1.0;
        self.dry = 0.0;
        self.row = 0.55;
        let inner = inset(pts, w);
        self.rag = rag.min(0.2);
        self.fill(&inner, dir, w, &mut col, cover);
        self.row = row;
        // the edge: a smaller brush drawn along the outline, just inside it
        let e = (w * 0.55).max(0.8 * self.ppp);
        let edge = inset(pts, e * 0.85);
        self.rag = rag.min(0.12);
        let n = edge.len();
        for k in 0..n {
            let (a, b) = (edge[k], edge[(k + 1) % n]);
            let m = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
            let c = col(&mut self.rng, m);
            let d = [b[0] - a[0], b[1] - a[1]];
            self.stroke(a, [b[0] + d[0] * 0.2, b[1] + d[1] * 0.2], e, c, cover);
        }
        self.wash = wash;
        self.rag = rag;
        self.dry = dry;
    }

    /// An ellipse (`c`, half-axes `r` along `dir` and across) filled in rows along `dir`.
    #[allow(clippy::too_many_arguments)] // an ellipse and the brush that fills it
    pub fn ellipse(
        &mut self,
        c: [f64; 2],
        r: [f64; 2],
        dir: [f64; 2],
        w: f64,
        col: impl FnMut(&mut Rng, [f64; 2]) -> [f32; 3],
        cover: f64,
    ) {
        let n = [-dir[1], dir[0]];
        let pts: Vec<[f64; 2]> = (0..18)
            .map(|k| {
                let a = k as f64 / 18.0 * std::f64::consts::TAU;
                let (x, y) = (a.cos() * r[0], a.sin() * r[1]);
                [c[0] + dir[0] * x + n[0] * y, c[1] + dir[1] * x + n[1] * y]
            })
            .collect();
        self.fill(&pts, dir, w, col, cover);
    }

    /// A capsule from `a` to `b` of radius `r` (px), filled in rows along its length.
    pub fn capsule(
        &mut self,
        a: [f64; 2],
        b: [f64; 2],
        r: f64,
        w: f64,
        col: impl FnMut(&mut Rng, [f64; 2]) -> [f32; 3],
        cover: f64,
    ) {
        let d = [b[0] - a[0], b[1] - a[1]];
        let l = (d[0] * d[0] + d[1] * d[1]).sqrt();
        let dir = if l > 1e-6 {
            [d[0] / l, d[1] / l]
        } else {
            [1.0, 0.0]
        };
        let c = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
        self.ellipse(c, [l * 0.5 + r, r], dir, w.min(r * 0.9), col, cover);
    }
}

/// The polygon `pts` moved in by `d` (px) at every corner, along the mean of its two sides' inward normals
/// (for the smooth outlines here; a sharp corner moves in a little more).
pub fn inset(pts: &[[f64; 2]], d: f64) -> Vec<[f64; 2]> {
    let n = pts.len();
    if n < 3 {
        return pts.to_vec();
    }
    let area: f64 = (0..n)
        .map(|k| {
            let (p, q) = (pts[k], pts[(k + 1) % n]);
            p[0] * q[1] - q[0] * p[1]
        })
        .sum();
    // the inward side of a direction: left of it for a clockwise outline (y down), right for the other
    let sgn = if area > 0.0 { 1.0 } else { -1.0 };
    let normal = |p: [f64; 2], q: [f64; 2]| {
        let (dx, dy) = (q[0] - p[0], q[1] - p[1]);
        let l = (dx * dx + dy * dy).sqrt().max(1e-9);
        [-dy / l * sgn, dx / l * sgn]
    };
    (0..n)
        .map(|k| {
            let (a, p, b) = (pts[(k + n - 1) % n], pts[k], pts[(k + 1) % n]);
            let (n0, n1) = (normal(a, p), normal(p, b));
            let m = [n0[0] + n1[0], n0[1] + n1[1]];
            let l = (m[0] * m[0] + m[1] * m[1]).sqrt();
            if l < 1e-6 {
                return p;
            }
            // as far in as `d` from both sides, held so a sharp corner doesn't fly off
            let k = (2.0 * d / l).min(2.5 * d);
            [p[0] + m[0] / l * k, p[1] + m[1] / l * k]
        })
        .collect()
}

const WGSL: &str = include_str!("brush.wgsl");

/// The brushes on the GPU: one instanced draw of every stroke, laid over what the sheet holds.
pub struct Brushes {
    pipeline: wgpu::RenderPipeline,
    bind: wgpu::BindGroup,
    uniform: wgpu::Buffer,
    buf: Option<wgpu::Buffer>,
    cap: usize,
}

impl Brushes {
    pub fn new(gpu: &Gpu, format: wgpu::TextureFormat) -> Brushes {
        let dev = &gpu.device;
        let shader = gpu.shader("rams brush", WGSL);
        let uniform = dev.create_buffer(&wgpu::BufferDescriptor {
            label: Some("rams brush u"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("rams brush"),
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
        let bind = dev.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("rams brush"),
            layout: &bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            }],
        });
        let layout = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("rams brush"),
            bind_group_layouts: &[Some(&bgl)],
            immediate_size: 0,
        });
        let attrs = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x4, 3 => Float32x4, 4 => Float32x4];
        let pipeline = dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("rams brush"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Stroke>() as u64,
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
                    format,
                    blend: Some(Gpu::over()),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            multiview_mask: None,
            cache: None,
        });
        Brushes {
            pipeline,
            bind,
            uniform,
            buf: None,
            cap: 0,
        }
    }

    /// Lays `strokes` on `view` (`size` px), clearing it to `clear` first if asked.
    #[allow(clippy::too_many_arguments)] // a pass's target, its size and density, the strokes and the clear
    pub fn render(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        size: [u32; 2],
        ppp: f64,
        strokes: &[Stroke],
        clear: Option<[f64; 4]>,
    ) {
        self.upload(gpu, size, ppp, strokes);
        self.draw(enc, view, 0..strokes.len() as u32, clear);
    }

    /// Puts `strokes` on the GPU, for one or more `draw`s of parts of them in the passes that follow.
    pub fn upload(&mut self, gpu: &Gpu, size: [u32; 2], ppp: f64, strokes: &[Stroke]) {
        gpu.queue.write_buffer(
            &self.uniform,
            0,
            bytemuck::cast_slice(&[size[0] as f32, size[1] as f32, ppp as f32, 0.0]),
        );
        if strokes.len() > self.cap || self.buf.is_none() {
            let cap = strokes.len().max(1024).next_power_of_two();
            self.buf = Some(gpu.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("rams strokes"),
                size: (cap * std::mem::size_of::<Stroke>()) as u64,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
            self.cap = cap;
        }
        if let Some(buf) = &self.buf {
            if !strokes.is_empty() {
                gpu.queue
                    .write_buffer(buf, 0, bytemuck::cast_slice(strokes));
            }
        }
    }

    /// Lays the uploaded strokes `range` on `view`, clearing it to `clear` first if asked.
    pub fn draw(
        &self,
        enc: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        range: std::ops::Range<u32>,
        clear: Option<[f64; 4]>,
    ) {
        let Some(buf) = &self.buf else { return };
        let load = match clear {
            Some(c) => wgpu::LoadOp::Clear(wgpu::Color {
                r: c[0],
                g: c[1],
                b: c[2],
                a: c[3],
            }),
            None => wgpu::LoadOp::Load,
        };
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("rams paint"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        let range = range.start.min(self.cap as u32)..range.end.min(self.cap as u32);
        if range.end > range.start {
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.bind, &[]);
            pass.set_vertex_buffer(0, buf.slice(..));
            pass.draw(0..6, range);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inset_moves_in_either_winding() {
        let sq = vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]];
        for pts in [sq.clone(), sq.iter().rev().copied().collect()] {
            for p in inset(&pts, 1.0) {
                assert!(
                    p[0] > 0.5 && p[0] < 9.5 && p[1] > 0.5 && p[1] < 9.5,
                    "{p:?}"
                );
            }
        }
    }
}
