//! The pane: the picture painted on the back of a sheet of glass, the way Central Java's gambar kaca
//! painters worked. Seen from the front through the glass, the first paint laid is the frontmost: "the
//! first colour laid becomes the colour at the very front" (Nizam and Wicaksono, ISI Yogyakarta, 2015), so
//! the painter starts with the finishing touches, the black outlines and highlights, and lays the flat
//! colours behind them, then the background last.
//!
//! So here: every mark is laid in the glass painter's order, front first, and the GPU keeps the first paint
//! that reached each point (a depth test that lets nothing later through: `pane.wgsl`). The colours are
//! flat blocks, each dry before the next (the fast-drying enamel the source names), with gradations made as
//! steps of flat colour, as nyungging does on wayang and the painters did on glass. Marks are shapes in a
//! player's own frame (`Brush::frame`), points from their left and up from their edge, turned onto the pane.

use bytemuck::{Pod, Zeroable};
use toy_kit::layer::Layer;
use toy_kit::Gpu;

/// One corner of a painted triangle: where (px), how early it was laid (0 first), its colour.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug, Default)]
pub struct Vert {
    pub pos: [f32; 2],
    pub order: f32,
    pub _pad: f32,
    pub color: [f32; 4],
}

/// The most corners one painting holds: what is past it is left unpainted (the background, laid last).
pub const MOST: usize = 150_000;
/// Marks one painting can be laid in (the order's resolution).
const ORDERS: f32 = 1_048_576.0;
const SAMPLES: u32 = 4;

/// The marks of the next painting, laid in order, and the frame they're laid in.
pub struct Brush {
    pub verts: Vec<Vert>,
    order: u32,
    /// local points -> px: x' = a x + b y + c, y' = d x + e y + f
    xf: [f32; 6],
    /// px a local point (for how finely to cut a curve)
    px: f32,
    pub color: [f32; 4],
}

impl Default for Brush {
    fn default() -> Brush {
        Brush::new()
    }
}

impl Brush {
    pub fn new() -> Brush {
        Brush {
            verts: Vec::with_capacity(MOST),
            order: 0,
            xf: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0],
            px: 1.0,
            color: [0.0, 0.0, 0.0, 1.0],
        }
    }

    pub fn clear(&mut self) {
        self.verts.clear();
        self.order = 0;
    }

    /// Lays marks in a frame whose origin is `o` (px), x along `ex` and y along `ey` (px a unit each).
    pub fn frame(&mut self, o: [f64; 2], ex: [f64; 2], ey: [f64; 2]) {
        self.xf = [
            ex[0] as f32,
            ey[0] as f32,
            o[0] as f32,
            ex[1] as f32,
            ey[1] as f32,
            o[1] as f32,
        ];
        self.px = (ex[0].hypot(ex[1]) as f32).max(0.01);
    }

    fn at(&self, p: [f32; 2]) -> [f32; 2] {
        let x = &self.xf;
        [
            x[0] * p[0] + x[1] * p[1] + x[2],
            x[3] * p[0] + x[4] * p[1] + x[5],
        ]
    }

    pub fn paint(&mut self, c: [f32; 3]) -> &mut Self {
        self.color = [c[0], c[1], c[2], 1.0];
        self
    }

    /// The next mark (all its triangles one coat).
    fn coat(&mut self) -> f32 {
        self.order = self.order.saturating_add(1);
        (self.order as f32 / ORDERS).min(0.999)
    }

    fn tri_at(&mut self, a: [f32; 2], b: [f32; 2], c: [f32; 2], order: f32) {
        if self.verts.len() + 3 > MOST {
            return;
        }
        let color = self.color;
        for p in [a, b, c] {
            let pos = self.at(p);
            self.verts.push(Vert {
                pos,
                order,
                _pad: 0.0,
                color,
            });
        }
    }

    /// A convex shape (its corners in order, either way round).
    pub fn poly(&mut self, pts: &[[f32; 2]]) {
        if pts.len() < 3 {
            return;
        }
        let o = self.coat();
        for k in 1..pts.len() - 1 {
            self.tri_at(pts[0], pts[k], pts[k + 1], o);
        }
    }

    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.poly(&[[x, y], [x + w, y], [x + w, y + h], [x, y + h]]);
    }

    fn steps(&self, r: f32) -> usize {
        ((r * self.px * 0.6) as usize).clamp(10, 72)
    }

    /// An ellipse, turned `turn` radians.
    pub fn ellipse(&mut self, c: [f32; 2], rx: f32, ry: f32, turn: f32) {
        let n = self.steps(rx.max(ry));
        let o = self.coat();
        let (s, co) = turn.sin_cos();
        let pt = |k: usize| {
            let a = k as f32 / n as f32 * std::f32::consts::TAU;
            let (x, y) = (a.cos() * rx, a.sin() * ry);
            [c[0] + x * co - y * s, c[1] + x * s + y * co]
        };
        for k in 0..n {
            self.tri_at(c, pt(k), pt(k + 1), o);
        }
    }

    pub fn disc(&mut self, c: [f32; 2], r: f32) {
        self.ellipse(c, r, r, 0.0);
    }

    /// A band of a ring from angle `a0` to `a1` (radians, x toward 0, y toward π/2).
    pub fn arc(&mut self, c: [f32; 2], r0: f32, r1: f32, a0: f32, a1: f32) {
        let n = ((self.steps(r1) as f32 * ((a1 - a0).abs() / std::f32::consts::TAU)).ceil()
            as usize)
            .max(2);
        let o = self.coat();
        let p = |r: f32, a: f32| [c[0] + a.cos() * r, c[1] + a.sin() * r];
        for k in 0..n {
            let (u, v) = (
                a0 + (a1 - a0) * k as f32 / n as f32,
                a0 + (a1 - a0) * (k + 1) as f32 / n as f32,
            );
            self.tri_at(p(r0, u), p(r1, u), p(r1, v), o);
            self.tri_at(p(r0, u), p(r1, v), p(r0, v), o);
        }
    }

    pub fn ring(&mut self, c: [f32; 2], r: f32, w: f32) {
        self.arc(
            c,
            (r - w * 0.5).max(0.0),
            r + w * 0.5,
            0.0,
            std::f32::consts::TAU,
        );
    }

    /// A line `w` wide with round ends.
    pub fn line(&mut self, a: [f32; 2], b: [f32; 2], w: f32) {
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let l = dx.hypot(dy).max(1e-4);
        let (nx, ny) = (-dy / l * w * 0.5, dx / l * w * 0.5);
        self.poly(&[
            [a[0] + nx, a[1] + ny],
            [b[0] + nx, b[1] + ny],
            [b[0] - nx, b[1] - ny],
            [a[0] - nx, a[1] - ny],
        ]);
        self.disc(a, w * 0.5);
        self.disc(b, w * 0.5);
    }

    /// A line through points, `w` wide.
    pub fn stroke(&mut self, pts: &[[f32; 2]], w: f32) {
        for p in pts.windows(2) {
            self.line(p[0], p[1], w);
        }
    }

    /// A ring of an ellipse's outline (`w` wide), for outlining what an ellipse fills.
    pub fn outline(&mut self, c: [f32; 2], rx: f32, ry: f32, w: f32) {
        self.outline_turned(c, rx, ry, w, 0.0);
    }

    /// An ellipse's outline, turned `turn` radians.
    pub fn outline_turned(&mut self, c: [f32; 2], rx: f32, ry: f32, w: f32, turn: f32) {
        let n = self.steps(rx.max(ry));
        let o = self.coat();
        let (s, co) = turn.sin_cos();
        let p = |k: usize, r: f32| {
            let a = k as f32 / n as f32 * std::f32::consts::TAU;
            let (x, y) = (a.cos() * (rx + r), a.sin() * (ry + r));
            [c[0] + x * co - y * s, c[1] + x * s + y * co]
        };
        for k in 0..n {
            let (a0, a1, b0, b1) = (
                p(k, -w * 0.5),
                p(k, w * 0.5),
                p(k + 1, w * 0.5),
                p(k + 1, -w * 0.5),
            );
            self.tri_at(a0, a1, b0, o);
            self.tri_at(a0, b0, b1, o);
        }
    }

    /// A rectangle's outline.
    pub fn frame_rect(&mut self, x: f32, y: f32, w: f32, h: f32, lw: f32) {
        let s = [[x, y], [x + w, y], [x + w, y + h], [x, y + h], [x, y]];
        self.stroke(&s, lw);
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Uniform {
    size: [f32; 2],
    _pad: [f32; 2],
}

/// The glass: the painting's pipeline and the sheet it paints, which the front of the glass then shows.
pub struct Pane {
    pub layer: Layer,
    msaa: wgpu::TextureView,
    depth: wgpu::TextureView,
    pipeline: wgpu::RenderPipeline,
    bind: wgpu::BindGroup,
    uniform: wgpu::Buffer,
    buffer: wgpu::Buffer,
}

fn targets(gpu: &Gpu, size: [u32; 2]) -> (wgpu::TextureView, wgpu::TextureView) {
    let extent = wgpu::Extent3d {
        width: size[0].max(1),
        height: size[1].max(1),
        depth_or_array_layers: 1,
    };
    let make = |label, format| {
        gpu.texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: extent,
            mip_level_count: 1,
            sample_count: SAMPLES,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        })
        .create_view(&Default::default())
    };
    (
        make("gamelan paint", gpu.format),
        make("gamelan order", wgpu::TextureFormat::Depth32Float),
    )
}

impl Pane {
    pub fn new(gpu: &Gpu, size: [u32; 2]) -> Pane {
        let dev = &gpu.device;
        let shader = gpu.shader("gamelan pane", include_str!("pane.wgsl"));
        let uniform = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("gamelan pane u"),
            size: std::mem::size_of::<Uniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let buffer = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("gamelan marks"),
            size: (MOST * std::mem::size_of::<Vert>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("gamelan pane"),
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
            label: Some("gamelan pane"),
            layout: &bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            }],
        });
        let layout = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("gamelan pane"),
            bind_group_layouts: &[Some(&bgl)],
            immediate_size: 0,
        });
        let attrs = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x4];
        let pipeline = dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("gamelan pane"),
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
            // the first paint laid at a point is the one seen through the glass
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: wgpu::MultisampleState {
                count: SAMPLES,
                ..Default::default()
            },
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
        let (msaa, depth) = targets(gpu, size);
        Pane {
            layer: Layer::new(gpu, size),
            msaa,
            depth,
            pipeline,
            bind,
            uniform,
            buffer,
        }
    }

    pub fn resize(&mut self, gpu: &Gpu, size: [u32; 2]) {
        if size != self.layer.size {
            self.layer = Layer::new(gpu, size);
            let (m, d) = targets(gpu, size);
            self.msaa = m;
            self.depth = d;
        }
    }

    /// Paints the brush's marks onto the sheet, over a sheet of `bare` (the glass where no paint is).
    pub fn paint(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        brush: &Brush,
        bare: [f32; 3],
    ) {
        let size = self.layer.size;
        gpu.queue.write_buffer(
            &self.uniform,
            0,
            bytemuck::bytes_of(&Uniform {
                size: [size[0] as f32, size[1] as f32],
                _pad: [0.0; 2],
            }),
        );
        let n = brush.verts.len().min(MOST);
        if n > 0 {
            gpu.queue
                .write_buffer(&self.buffer, 0, bytemuck::cast_slice(&brush.verts[..n]));
        }
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("gamelan pane"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &self.msaa,
                resolve_target: Some(&self.layer.view),
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: bare[0] as f64,
                        g: bare[1] as f64,
                        b: bare[2] as f64,
                        a: 1.0,
                    }),
                    store: wgpu::StoreOp::Discard,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &self.depth,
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
        if n > 0 {
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.bind, &[]);
            pass.set_vertex_buffer(
                0,
                self.buffer
                    .slice(..(n * std::mem::size_of::<Vert>()) as u64),
            );
            pass.draw(0..n as u32, 0..1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn laid_out_for_the_shader() {
        assert_eq!(std::mem::size_of::<Vert>(), 32);
    }

    #[test]
    fn the_first_paint_is_frontmost() {
        let mut b = Brush::new();
        b.disc([0.0, 0.0], 5.0);
        b.rect(-10.0, -10.0, 20.0, 20.0);
        let first = b.verts[0].order;
        let last = b.verts.last().unwrap().order;
        assert!(first < last);
    }
}
