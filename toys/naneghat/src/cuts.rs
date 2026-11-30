//! Cut-outs: the pieces laid on the stand's glass (SOURCES.md › The style). Each is a flat shape with a cut
//! edge, made of a material: matte card, a painted cel, white gouache on cel (the water), tracing paper (the
//! fog, drawn into the sheet's mask), or water's spray density (into the same mask). The CPU lays them out as
//! triangles each film frame, wherever the hand put them; `e`, a vertex's distance inside the cut edge, lets
//! the fragment soften the edge as far as its glass is out of focus. The texture belongs to the piece (`uv`
//! is the piece's own), so it travels with it, as paper does.

use crate::air::noise;
use toy_kit::Gpu;

pub const CARD: f32 = 0.0;
pub const CEL: f32 = 1.0;
pub const GOUACHE: f32 = 2.0;
pub const PAPER: f32 = 3.0;
pub const SPRAY: f32 = 4.0;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vert {
    pub pos: [f32; 2],
    pub uv: [f32; 2],
    pub col: [f32; 4],
    /// distance inside the edge (px), edge softness (px), material, the piece's own number
    pub ext: [f32; 4],
}

/// A strip's last cross-section, as `strip` carries it on: its left edge, centre, right edge, half-width.
type Edge = ([f32; 2], [f32; 2], [f32; 2], f32);

/// The shadows a glass's pieces cast onto the glass beneath, from the lamp above: each piece again, moved
/// `off` (px), black `a` as dark as the piece is opaque, its edge softened to at least `soft` (px), as matte
/// card. They are drawn first, under the pieces, by the vertex shader from the pieces' own vertices (a second
/// instance of the same range; cuts.wgsl), so the pieces are laid out and uploaded once, not twice.
#[derive(Clone, Copy, Default)]
pub struct Shadow {
    pub off: [f32; 2],
    pub a: f32,
    pub soft: f32,
}

/// A list of triangles being laid out.
#[derive(Default)]
pub struct Cuts {
    pub v: Vec<Vert>,
}

/// How a piece is cut and laid.
#[derive(Clone, Copy)]
pub struct Look {
    pub col: [f32; 4],
    pub soft: f32,
    pub mat: f32,
    pub seed: f32,
}

impl Look {
    pub fn new(col: [f32; 4], soft: f32, mat: f32, seed: f32) -> Look {
        Look {
            col,
            soft,
            mat,
            seed,
        }
    }
}

impl Cuts {
    pub fn clear(&mut self) {
        self.v.clear();
    }

    fn vert(&mut self, pos: [f32; 2], uv: [f32; 2], e: f32, k: &Look) {
        self.v.push(Vert {
            pos,
            uv,
            col: k.col,
            ext: [e, k.soft, k.mat, k.seed],
        });
    }

    fn tri(
        &mut self,
        a: ([f32; 2], f32),
        b: ([f32; 2], f32),
        c: ([f32; 2], f32),
        k: &Look,
        o: [f32; 2],
    ) {
        for (p, e) in [a, b, c] {
            self.vert(p, [p[0] - o[0], p[1] - o[1]], e, k);
        }
    }

    /// A piece whose cut edge runs through `edge` (in order), filled out to `far` beyond it (a direction ×
    /// distance in px): a ridge, a cliff, the plateau. `o` anchors its texture (where the piece is).
    pub fn ribbon(&mut self, edge: &[[f32; 2]], far: [f32; 2], k: &Look, o: [f32; 2]) {
        let depth = (far[0] * far[0] + far[1] * far[1]).sqrt();
        for w in edge.windows(2) {
            let (a, b) = (w[0], w[1]);
            let fa = [a[0] + far[0], a[1] + far[1]];
            let fb = [b[0] + far[0], b[1] + far[1]];
            self.tri((a, 0.0), (b, 0.0), (fa, depth), k, o);
            self.tri((b, 0.0), (fb, depth), (fa, depth), k, o);
        }
    }

    /// A piece between two lines of points (a band, its two edges cut), its texture anchored at `o`.
    pub fn quads(&mut self, a: &[[f32; 2]], b: &[[f32; 2]], k: &Look, o: [f32; 2]) {
        let n = a.len().min(b.len());
        for i in 1..n {
            let w0 = ((a[i - 1][0] - b[i - 1][0]).powi(2) + (a[i - 1][1] - b[i - 1][1]).powi(2))
                .sqrt()
                * 0.5;
            let w1 = ((a[i][0] - b[i][0]).powi(2) + (a[i][1] - b[i][1]).powi(2)).sqrt() * 0.5;
            let m0 = [
                (a[i - 1][0] + b[i - 1][0]) * 0.5,
                (a[i - 1][1] + b[i - 1][1]) * 0.5,
            ];
            let m1 = [(a[i][0] + b[i][0]) * 0.5, (a[i][1] + b[i][1]) * 0.5];
            self.tri((a[i - 1], 0.0), (a[i], 0.0), (m0, w0), k, o);
            self.tri((a[i], 0.0), (m1, w1), (m0, w0), k, o);
            self.tri((m0, w0), (m1, w1), (b[i - 1], 0.0), k, o);
            self.tri((m1, w1), (b[i], 0.0), (b[i - 1], 0.0), k, o);
        }
    }

    /// A piece cut round a centre: `rim` is its outline (closed, star-shaped about `c`).
    pub fn blob(&mut self, c: [f32; 2], rim: &[[f32; 2]], k: &Look) {
        let n = rim.len();
        if n < 3 {
            return;
        }
        let depth = rim
            .iter()
            .map(|p| ((p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2)).sqrt())
            .fold(f32::MAX, f32::min)
            .max(0.5);
        for i in 0..n {
            let (a, b) = (rim[i], rim[(i + 1) % n]);
            self.tri((c, depth), (a, 0.0), (b, 0.0), k, c);
        }
    }

    /// A strip along a centreline, `w` its half-width at each point (a blade of grass, a jet of water).
    pub fn strip(&mut self, line: &[[f32; 2]], w: &[f32], k: &Look) {
        let n = line.len();
        if n < 2 {
            return;
        }
        let o = line[0];
        let mut prev: Option<Edge> = None;
        for i in 0..n {
            let a = line[i.saturating_sub(1)];
            let b = line[(i + 1).min(n - 1)];
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let len = (dx * dx + dy * dy).sqrt().max(1e-4);
            let nrm = [-dy / len, dx / len];
            let c = line[i];
            let wi = w[i.min(w.len() - 1)];
            let l = [c[0] + nrm[0] * wi, c[1] + nrm[1] * wi];
            let r = [c[0] - nrm[0] * wi, c[1] - nrm[1] * wi];
            if let Some((pl, pc, pr, pw)) = prev {
                self.tri((pl, 0.0), (pc, pw), (l, 0.0), k, o);
                self.tri((l, 0.0), (pc, pw), (c, wi), k, o);
                self.tri((pc, pw), (pr, 0.0), (c, wi), k, o);
                self.tri((c, wi), (pr, 0.0), (r, 0.0), k, o);
            }
            prev = Some((l, c, r, wi));
        }
    }
}

/// A torn or scissor-cut outline round `c`: `n` points at radius `r` (px), wobbled by `rough` (0..1) with
/// the piece's own noise (`seed`), stretched by `sx`/`sy`.
pub fn outline(
    c: [f32; 2],
    r: f32,
    sx: f32,
    sy: f32,
    rough: f32,
    seed: f32,
    n: usize,
) -> Vec<[f32; 2]> {
    (0..n)
        .map(|i| {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            let (ca, sa) = (a.cos(), a.sin());
            if rough == 0.0 {
                return [c[0] + ca * r * sx, c[1] + sa * r * sy];
            }
            let m = 1.0
                + rough
                    * ((noise(ca * 1.6 + seed, sa * 1.6) - 0.5) * 1.1
                        + (noise(ca * 5.0 + seed * 3.0, sa * 5.0) - 0.5) * 0.5);
            [c[0] + ca * r * sx * m, c[1] + sa * r * sy * m]
        })
        .collect()
}

/// The GPU side: one vertex buffer for a whole film frame's pieces, drawn in ranges, into the colour targets
/// (`over`) or the sheet's mask (`add`).
pub struct CutPass {
    buf: wgpu::Buffer,
    cap: usize,
    uniform: wgpu::Buffer,
    bind: wgpu::BindGroup,
    over: wgpu::RenderPipeline,
    add: wgpu::RenderPipeline,
}

pub const MASK_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

impl CutPass {
    pub fn new(gpu: &Gpu) -> CutPass {
        let shader = gpu.shader("naneghat cuts", include_str!("cuts.wgsl"));
        let uniform = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("naneghat cuts"),
            size: 32,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bgl = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("naneghat cuts"),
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
        let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("naneghat cuts"),
            layout: &bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            }],
        });
        let layout = gpu
            .device
            .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("naneghat cuts"),
                bind_group_layouts: &[Some(&bgl)],
                immediate_size: 0,
            });
        let add = wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::One,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
            alpha: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::One,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
        };
        let pipe = |format, blend, entry: &str| {
            gpu.device
                .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                    label: Some("naneghat cuts"),
                    layout: Some(&layout),
                    vertex: wgpu::VertexState {
                        module: &shader,
                        entry_point: Some("vs_main"),
                        buffers: &[Some(wgpu::VertexBufferLayout {
                            array_stride: std::mem::size_of::<Vert>() as u64,
                            step_mode: wgpu::VertexStepMode::Vertex,
                            attributes: &wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x4, 3 => Float32x4],
                        })],
                        compilation_options: Default::default(),
                    },
                    primitive: wgpu::PrimitiveState::default(),
                    depth_stencil: None,
                    multisample: wgpu::MultisampleState::default(),
                    fragment: Some(wgpu::FragmentState {
                        module: &shader,
                        entry_point: Some(entry),
                        targets: &[Some(wgpu::ColorTargetState {
                            format,
                            blend: Some(blend),
                            write_mask: wgpu::ColorWrites::ALL,
                        })],
                        compilation_options: Default::default(),
                    }),
                    multiview_mask: None,
                    cache: None,
                })
        };
        let cap = 1 << 15;
        CutPass {
            buf: Self::make(gpu, cap),
            cap,
            uniform,
            bind,
            over: pipe(gpu.format, Gpu::over(), "fs_main"),
            add: pipe(MASK_FORMAT, add, "fs_mask"),
        }
    }

    fn make(gpu: &Gpu, cap: usize) -> wgpu::Buffer {
        gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("naneghat pieces"),
            size: (cap * std::mem::size_of::<Vert>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    /// Uploads a film frame's pieces (at most the buffer's bounded size: the rest are dropped), the screen's
    /// size and the frame's number, and the shadow that `draw` casts when asked.
    pub fn upload(&mut self, gpu: &Gpu, v: &[Vert], size: [u32; 2], frame: f32, shadow: Shadow) {
        // grows to fit, within a bound; past it the last pieces are left off this frame. It grows by a quarter
        // more than the frame needs, not to the next power of two: a full fall of water is about 130 000
        // vertices, and doubling to 262 144 kept twice the memory it uses (and the GPU's memory is the
        // process's own on a shared-memory phone)
        const MOST: usize = 1 << 18;
        if v.len() > self.cap && self.cap < MOST {
            self.cap = (v.len() + v.len() / 4).next_multiple_of(4096).min(MOST);
            self.buf = Self::make(gpu, self.cap);
        }
        let n = v.len().min(self.cap);
        gpu.queue
            .write_buffer(&self.buf, 0, bytemuck::cast_slice(&v[..n]));
        gpu.queue.write_buffer(
            &self.uniform,
            0,
            bytemuck::cast_slice(&[
                size[0] as f32,
                size[1] as f32,
                frame,
                0.0,
                shadow.off[0],
                shadow.off[1],
                shadow.a,
                shadow.soft,
            ]),
        );
    }

    /// Draws vertices `r` (a range in the uploaded list) into `target`, over it or (for a mask) added, and
    /// first, if `shadowed`, their shadows (the uploaded `Shadow`).
    pub fn draw(
        &self,
        enc: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        r: std::ops::Range<u32>,
        mask: bool,
        clear: bool,
        shadowed: bool,
    ) {
        let r = r.start.min(self.cap as u32)..r.end.min(self.cap as u32);
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("naneghat cuts"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: if clear {
                        wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT)
                    } else {
                        wgpu::LoadOp::Load
                    },
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        if r.is_empty() {
            return;
        }
        pass.set_pipeline(if mask { &self.add } else { &self.over });
        pass.set_bind_group(0, &self.bind, &[]);
        pass.set_vertex_buffer(0, self.buf.slice(..));
        // instance 0 is the shadows, 1 the pieces: all of one instance is drawn before the next
        pass.draw(r, if shadowed { 0..2 } else { 1..2 });
    }
}
