//! The paper: every shape on the screen is a piece cut from a sheet with scissors (its edge a run of short
//! straight cuts, the same cut every time for the same piece) and laid on the brown wrapping paper, a hair
//! above it, so it throws a small shadow. Grainger and Cross built their machines from "wood, paper,
//! cardboard, string, and other found objects"; the graphs were coloured paper sewn to an 80-inch roll of
//! light brown wrapping paper. This file cuts the pieces into triangles; `paper.wgsl` shades each sheet.

use crate::plate::Plate;
use toy_kit::Gpu;

/// What a piece is cut from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sheet {
    /// Coloured paper: flat colour, a fine fibre.
    Paper = 0,
    /// Brown wrapping paper: coarse fibre, creases.
    Kraft = 1,
    /// Tissue: pale, thin, streaked along its length (the lyrebird's filamentary feathers).
    Tissue = 2,
    /// Thread: a running stitch, dashed along the piece's length.
    Thread = 3,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vert {
    /// Where on the screen, in pixels.
    pub pos: [f32; 2],
    /// Where on the piece's own sheet, in pixels (its fibre moves with it).
    pub sheet: [f32; 2],
    /// The paper's colour, premultiplied by nothing; alpha.
    pub color: [f32; 4],
    /// The sheet's kind, its seed.
    pub look: [f32; 2],
}

/// A tiny deterministic noise for a piece's scissor edge.
pub fn hash(a: f32, b: f32) -> f32 {
    let x = (a * 127.1 + b * 311.7).sin() * 43_758.547;
    x - x.floor()
}

/// The most corners an outline keeps after the scissors' resampling.
const MAX_CORNERS: usize = 240;
/// The most corners laid in one frame: a pointer storm can't grow the table past this.
pub const MAX_VERTS: usize = 40_000;
pub const MAX_IDX: usize = 120_000;

/// The pieces of one frame, lowest first.
pub struct Table {
    pub verts: Vec<Vert>,
    pub idx: Vec<u32>,
    /// Pixels a point.
    pub ppp: f32,
    work: Vec<[f32; 2]>,
    moved: Vec<[f32; 2]>,
    ring: Vec<usize>,
    /// An outline being made (a strip's two sides), kept so a frame allocates nothing new.
    pub outline: Vec<[f32; 2]>,
}

impl Table {
    pub fn new(ppp: f32) -> Table {
        Table {
            verts: Vec::with_capacity(MAX_VERTS),
            idx: Vec::with_capacity(MAX_IDX),
            ppp,
            work: Vec::with_capacity(MAX_CORNERS),
            moved: Vec::with_capacity(MAX_CORNERS),
            ring: Vec::with_capacity(MAX_CORNERS),
            outline: Vec::with_capacity(MAX_CORNERS),
        }
    }

    pub fn clear(&mut self) {
        self.verts.clear();
        self.idx.clear();
    }

    fn room(&self, n: usize) -> bool {
        self.verts.len() + n <= MAX_VERTS && self.idx.len() + 3 * n <= MAX_IDX
    }

    /// A piece cut along `outline` (pixels), lifted off the paper below it by `lift` points (its shadow
    /// that far down and right; 0 for none). `wobble` is how unsteady the scissors were (points).
    pub fn piece(
        &mut self,
        outline: &[[f32; 2]],
        sheet: Sheet,
        color: [f32; 4],
        seed: f32,
        lift: f32,
        wobble: f32,
    ) {
        let mut pts = std::mem::take(&mut self.work);
        cut(outline, seed, 4.0 * self.ppp, wobble * self.ppp, &mut pts);
        if pts.len() >= 3 && self.room(2 * pts.len()) {
            let o = pts[0];
            if lift > 0.0 {
                let d = lift * self.ppp;
                let mut m = std::mem::take(&mut self.moved);
                m.clear();
                m.extend(pts.iter().map(|p| [p[0] + 0.6 * d, p[1] + d]));
                let a = (0.10 + 0.05 * lift.min(3.0)) * color[3];
                self.lay(&m, o, [0.08, 0.05, 0.02, a], Sheet::Paper, seed);
                self.moved = m;
            }
            self.lay(&pts, o, color, sheet, seed);
        }
        self.work = pts;
    }

    /// A strip of paper `w` points wide along a path of points (pixels): a stem, a leg, a feather's shaft.
    #[allow(clippy::too_many_arguments)] // a strip is its path, its two widths and a piece's four
    pub fn strip(
        &mut self,
        path: &[[f32; 2]],
        w0: f32,
        w1: f32,
        sheet: Sheet,
        color: [f32; 4],
        seed: f32,
        lift: f32,
    ) {
        let n = path.len();
        if !(2..=MAX_CORNERS / 2).contains(&n) {
            return;
        }
        let mut out = std::mem::take(&mut self.outline);
        out.clear();
        let mut back = [[0.0f32; 2]; MAX_CORNERS / 2];
        for i in 0..n {
            let a = path[i.saturating_sub(1)];
            let b = path[(i + 1).min(n - 1)];
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let l = dx.hypot(dy).max(1e-4);
            let s = i as f32 / (n - 1) as f32;
            let half = 0.5 * (w0 + (w1 - w0) * s) * self.ppp;
            let (nx, ny) = (-dy / l * half, dx / l * half);
            out.push([path[i][0] + nx, path[i][1] + ny]);
            back[i] = [path[i][0] - nx, path[i][1] - ny];
        }
        for i in (0..n).rev() {
            out.push(back[i]);
        }
        if self.room(4 * n) {
            if lift > 0.0 {
                let d = lift * self.ppp;
                let a = (0.10 + 0.05 * lift.min(3.0)) * color[3];
                self.ladder(
                    &out,
                    [0.6 * d, d],
                    [0.08, 0.05, 0.02, a],
                    Sheet::Paper,
                    seed,
                );
            }
            self.ladder(&out, [0.0, 0.0], color, sheet, seed);
        }
        self.outline = out;
    }

    /// A strip's outline (one side, then the other back) laid as the ladder of quads between its sides:
    /// no clipping needed, a strip being two rows of points.
    fn ladder(
        &mut self,
        pts: &[[f32; 2]],
        off: [f32; 2],
        color: [f32; 4],
        sheet: Sheet,
        seed: f32,
    ) {
        let m = pts.len();
        let n = m / 2;
        let base = self.verts.len() as u32;
        let o = pts[0];
        for p in pts {
            let q = [p[0] + off[0], p[1] + off[1]];
            self.verts.push(Vert {
                pos: q,
                sheet: [q[0] - o[0] + seed * 97.0, q[1] - o[1] + seed * 53.0],
                color,
                look: [sheet as u32 as f32, seed],
            });
        }
        for i in 0..n.saturating_sub(1) {
            let (a, b) = (i as u32, i as u32 + 1);
            let (c, d) = ((m - 1 - i) as u32, (m - 2 - i) as u32);
            self.idx
                .extend([base + a, base + b, base + c, base + b, base + d, base + c]);
        }
    }

    /// Copies what another table holds onto this one (a layer laid once and kept).
    pub fn extend_from(&mut self, other: &Table) {
        let base = self.verts.len() as u32;
        if self.verts.len() + other.verts.len() > MAX_VERTS
            || self.idx.len() + other.idx.len() > MAX_IDX
        {
            return;
        }
        self.verts.extend_from_slice(&other.verts);
        self.idx.extend(other.idx.iter().map(|i| i + base));
    }

    /// A running stitch of thread from `a` to `b` (pixels), `w` points thick.
    pub fn stitch(&mut self, a: [f32; 2], b: [f32; 2], w: f32, color: [f32; 4], seed: f32) {
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let l = dx.hypot(dy);
        if !(l.is_finite() && l > 0.5) || !self.room(4) {
            return;
        }
        let h = 0.5 * w * self.ppp;
        let (nx, ny) = (-dy / l * h, dx / l * h);
        let q = [
            [a[0] + nx, a[1] + ny],
            [b[0] + nx, b[1] + ny],
            [b[0] - nx, b[1] - ny],
            [a[0] - nx, a[1] - ny],
        ];
        let base = self.verts.len() as u32;
        let (c, s) = (dx / l, dy / l);
        for p in q {
            let (rx, ry) = (p[0] - a[0], p[1] - a[1]);
            self.verts.push(Vert {
                pos: p,
                sheet: [rx * c + ry * s, -rx * s + ry * c],
                color,
                look: [Sheet::Thread as u32 as f32, seed],
            });
        }
        self.idx
            .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    fn lay(&mut self, pts: &[[f32; 2]], o: [f32; 2], color: [f32; 4], sheet: Sheet, seed: f32) {
        let base = self.verts.len() as u32;
        for p in pts {
            self.verts.push(Vert {
                pos: *p,
                sheet: [p[0] - o[0] + seed * 97.0, p[1] - o[1] + seed * 53.0],
                color,
                look: [sheet as u32 as f32, seed],
            });
        }
        let mut ring = std::mem::take(&mut self.ring);
        triangulate(pts, base, &mut self.idx, &mut ring);
        self.ring = ring;
    }
}

/// The outline as the scissors cut it: straight cuts about `step` long, each corner nudged off the line by
/// up to `wobble`, the same for the same seed.
fn cut(outline: &[[f32; 2]], seed: f32, step: f32, wobble: f32, out: &mut Vec<[f32; 2]>) {
    out.clear();
    let n = outline.len();
    if !(3..=MAX_CORNERS).contains(&n) {
        return;
    }
    let mut perim = 0.0;
    for i in 0..n {
        let (a, b) = (outline[i], outline[(i + 1) % n]);
        perim += (b[0] - a[0]).hypot(b[1] - a[1]);
    }
    if !perim.is_finite() || perim < 1.0 {
        return;
    }
    let step = step.max(perim / MAX_CORNERS as f32);
    let mut k = 0usize;
    for i in 0..n {
        let (a, b) = (outline[i], outline[(i + 1) % n]);
        let len = (b[0] - a[0]).hypot(b[1] - a[1]);
        if len < 1e-3 {
            continue;
        }
        let (ux, uy) = ((b[0] - a[0]) / len, (b[1] - a[1]) / len);
        let cuts = (len / step).ceil().max(1.0) as usize;
        for c in 0..cuts {
            if out.len() >= MAX_CORNERS {
                return;
            }
            let s = len * c as f32 / cuts as f32;
            // the corners the outline was given are kept where they are: only the cuts between wander
            let j = if c == 0 {
                0.0
            } else {
                (hash(seed, k as f32) - 0.5) * 2.0 * wobble
            };
            k += 1;
            out.push([a[0] + ux * s - uy * j, a[1] + uy * s + ux * j]);
        }
    }
}

fn area(p: &[[f32; 2]]) -> f32 {
    let n = p.len();
    (0..n)
        .map(|i| {
            let (a, b) = (p[i], p[(i + 1) % n]);
            a[0] * b[1] - b[0] * a[1]
        })
        .sum::<f32>()
        * 0.5
}

fn cross(o: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
}

fn inside(p: [f32; 2], a: [f32; 2], b: [f32; 2], c: [f32; 2]) -> bool {
    cross(a, b, p) >= 0.0 && cross(b, c, p) >= 0.0 && cross(c, a, p) >= 0.0
}

/// Ear clipping: a simple polygon's triangles. One that defeats it (a self-crossing outline) is finished as
/// a fan, at worst a sliver.
pub fn triangulate(p: &[[f32; 2]], base: u32, out: &mut Vec<u32>, ring: &mut Vec<usize>) {
    let n = p.len();
    if n < 3 {
        return;
    }
    ring.clear();
    if area(p) > 0.0 {
        ring.extend(0..n);
    } else {
        ring.extend((0..n).rev());
    }
    let mut start = 0;
    let mut guard = 0;
    while ring.len() > 3 && guard < 4 * n {
        guard += 1;
        let m = ring.len();
        let mut clipped = false;
        for step in 0..m {
            let i = (start + step) % m;
            let (ia, ib, ic) = (ring[(i + m - 1) % m], ring[i], ring[(i + 1) % m]);
            let (a, b, c) = (p[ia], p[ib], p[ic]);
            if cross(a, b, c) <= 0.0 {
                continue;
            }
            let blocked = ring
                .iter()
                .any(|&j| j != ia && j != ib && j != ic && inside(p[j], a, b, c));
            if blocked {
                continue;
            }
            out.extend([base + ia as u32, base + ib as u32, base + ic as u32]);
            ring.remove(i);
            start = i;
            clipped = true;
            break;
        }
        if !clipped {
            break;
        }
    }
    for k in 1..ring.len().saturating_sub(1) {
        out.extend([
            base + ring[0] as u32,
            base + ring[k] as u32,
            base + ring[k + 1] as u32,
        ]);
    }
}

/// An ellipse's outline: `n` corners round `c` with radii `r`, turned by `a0`.
pub fn ellipse(c: [f32; 2], r: [f32; 2], n: usize, a0: f32, out: &mut Vec<[f32; 2]>) {
    out.clear();
    let (s0, c0) = a0.sin_cos();
    for i in 0..n {
        let a = std::f32::consts::TAU * i as f32 / n as f32;
        let (x, y) = (r[0] * a.cos(), r[1] * a.sin());
        out.push([c[0] + x * c0 - y * s0, c[1] + x * s0 + y * c0]);
    }
}

/// What the still table is drawn under: the frame's size, points to pixels, the lamp and the bare table's colour.
#[derive(Clone, Copy)]
pub struct Under {
    pub size: [u32; 2],
    pub ppp: f32,
    pub light: f32,
    pub clear: [f64; 3],
}

/// The GPU side: one pipeline, buffers made once at their most.
pub struct Press {
    pipe: wgpu::RenderPipeline,
    ubuf: wgpu::Buffer,
    bind: wgpu::BindGroup,
    vbuf: wgpu::Buffer,
    ibuf: wgpu::Buffer,
    n: u32,
    plate: Plate,
}

impl Press {
    pub fn new(gpu: &Gpu) -> Press {
        let dev = &gpu.device;
        let shader = gpu.shader("lyrebirds paper", include_str!("paper.wgsl"));
        let ubuf = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("lyrebirds u"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let vbuf = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("lyrebirds verts"),
            size: (MAX_VERTS * std::mem::size_of::<Vert>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let ibuf = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("lyrebirds idx"),
            size: (MAX_IDX * 4) as u64,
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("lyrebirds"),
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
            label: Some("lyrebirds"),
            layout: &bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: ubuf.as_entire_binding(),
            }],
        });
        let layout = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("lyrebirds"),
            bind_group_layouts: &[Some(&bgl)],
            immediate_size: 0,
        });
        let attrs = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x4, 3 => Float32x2];
        let pipe = dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("lyrebirds"),
            layout: Some(&layout),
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
        Press {
            pipe,
            ubuf,
            bind,
            vbuf,
            ibuf,
            n: 0,
            plate: Plate::new(gpu),
        }
    }

    /// Draw the still table `back` onto the plate over `clear`, if it is stale (`fresh`: laid again since).
    /// Its pieces then come down as one picture each frame, and the table given to `load` is only what moves.
    pub fn bake(&mut self, gpu: &Gpu, back: &Table, at: Under, fresh: bool) {
        let Under {
            size,
            ppp,
            light,
            clear,
        } = at;
        if !self.plate.stale(size, light, fresh) {
            return;
        }
        self.load(gpu, back, size, ppp, light);
        let n = self.n;
        let Some(view) = self.plate.make(gpu, size, light) else {
            return;
        };
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        {
            let mut rp = pass(&mut enc, view, clear);
            if n > 0 {
                rp.set_pipeline(&self.pipe);
                rp.set_bind_group(0, &self.bind, &[]);
                rp.set_vertex_buffer(0, self.vbuf.slice(..));
                rp.set_index_buffer(self.ibuf.slice(..), wgpu::IndexFormat::Uint32);
                rp.draw_indexed(0..n, 0, 0..1);
            }
        }
        gpu.queue.submit([enc.finish()]);
    }

    /// The table as it lies now.
    pub fn load(&mut self, gpu: &Gpu, t: &Table, size: [u32; 2], ppp: f32, light: f32) {
        let nv = t.verts.len().min(MAX_VERTS);
        let ni = t.idx.len().min(MAX_IDX);
        gpu.queue.write_buffer(
            &self.ubuf,
            0,
            bytemuck::cast_slice(&[size[0] as f32, size[1] as f32, ppp, light]),
        );
        if ni == 0 {
            self.n = 0;
            return;
        }
        gpu.queue
            .write_buffer(&self.vbuf, 0, bytemuck::cast_slice(&t.verts[..nv]));
        // (indices past the vertices laid can't be: the table stops laying at its room)
        gpu.queue
            .write_buffer(&self.ibuf, 0, bytemuck::cast_slice(&t.idx[..ni]));
        self.n = ni as u32;
    }

    /// The plate (if there is one), then the table, drawn over `clear` on `out`.
    pub fn draw(&self, gpu: &Gpu, out: &wgpu::TextureView, clear: [f64; 3]) {
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        {
            let mut rp = pass(&mut enc, out, clear);
            self.plate.lay(&mut rp);
            if self.n > 0 {
                rp.set_pipeline(&self.pipe);
                rp.set_bind_group(0, &self.bind, &[]);
                rp.set_vertex_buffer(0, self.vbuf.slice(..));
                rp.set_index_buffer(self.ibuf.slice(..), wgpu::IndexFormat::Uint32);
                rp.draw_indexed(0..self.n, 0, 0..1);
            }
        }
        gpu.queue.submit([enc.finish()]);
    }
}

/// A pass on `out`, cleared to `clear`.
fn pass<'a>(
    enc: &'a mut wgpu::CommandEncoder,
    out: &'a wgpu::TextureView,
    clear: [f64; 3],
) -> wgpu::RenderPass<'a> {
    enc.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("lyrebirds"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: out,
            resolve_target: None,
            depth_slice: None,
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
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_concave_piece_is_covered_once() {
        let p = [[0.0, 0.0], [10.0, 0.0], [6.0, 8.0], [5.0, 6.0], [4.0, 8.0]];
        let mut idx = Vec::new();
        let mut ring = Vec::new();
        triangulate(&p, 0, &mut idx, &mut ring);
        assert_eq!(idx.len(), 9);
        let tri: f32 = idx
            .chunks(3)
            .map(|t| cross(p[t[0] as usize], p[t[1] as usize], p[t[2] as usize]).abs() * 0.5)
            .sum();
        assert!((tri - area(&p).abs()).abs() < 1e-3);
    }

    #[test]
    fn a_storm_of_pieces_stops_at_the_tables_room() {
        let mut t = Table::new(3.0);
        let mut o = Vec::new();
        ellipse([50.0, 50.0], [40.0, 20.0], 24, 0.0, &mut o);
        for i in 0..5000 {
            t.piece(&o, Sheet::Paper, [1.0; 4], i as f32, 1.0, 0.4);
        }
        assert!(t.verts.len() <= MAX_VERTS && t.idx.len() <= MAX_IDX);
        assert!(t.idx.iter().all(|&i| (i as usize) < t.verts.len()));
    }
}
