//! The zinc plates. Rivière's figures were cut from sheet zinc and slid on runners in a wooden frame at
//! three distances from the screen; the lamp behind threw them on it as shadows. Here every plate is a
//! polygon in screen pixels, filled flat and given a soft rim (`feather`, px): sharp for the runner next to
//! the screen, wider for the ones nearer the lamp, whose shadows the flame's width blurs. They are drawn
//! into one picture whose channels say which runner darkens each pixel (red the nearest, green the middle,
//! blue the far one) and whose alpha says how much is covered; a plate with a window of coloured gel cut in
//! it (the fruit, an eye) covers without darkening, and the screen's shader lets the gel's light through
//! there (`screen.wgsl`). Nearer plates are drawn last and hide what is behind them, as on the screen.

use bytemuck::{Pod, Zeroable};
use toy_kit::Gpu;
use wgpu::util::DeviceExt;

/// Which runner a plate rides on, or a window of gel.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Plane {
    Near,
    Mid,
    Far,
    /// the argan's crown, its own plate between the middle runner and the near one: half middle, half far
    /// in the picture, which the screen's shader reads as leaves
    Leaf,
    Gel,
}

impl Plane {
    fn colour(self) -> [f32; 3] {
        match self {
            Plane::Near => [1.0, 0.0, 0.0],
            Plane::Mid => [0.0, 1.0, 0.0],
            Plane::Far => [0.0, 0.0, 1.0],
            Plane::Leaf => [0.0, 0.5, 0.5],
            Plane::Gel => [0.0, 0.0, 0.0],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct V {
    p: [f32; 2],
    c: [f32; 4],
}

const WGSL: &str = r#"
struct U { size: vec2<f32>, _p: vec2<f32> };
@group(0) @binding(0) var<uniform> u: U;
struct O { @builtin(position) pos: vec4<f32>, @location(0) c: vec4<f32> };
@vertex fn vs_main(@location(0) p: vec2<f32>, @location(1) c: vec4<f32>) -> O {
  var o: O;
  o.pos = vec4<f32>(p.x / u.size.x * 2.0 - 1.0, 1.0 - p.y / u.size.y * 2.0, 0.0, 1.0);
  o.c = c;
  return o;
}
@fragment fn fs_main(i: O) -> @location(0) vec4<f32> { return i.c; }
"#;

/// The most vertices a frame keeps room for: past it, plates are left out (a pointer storm can't grow it).
const MAX_VERTS: usize = 120_000;

pub struct Zinc {
    pipeline: wgpu::RenderPipeline,
    bind: wgpu::BindGroup,
    uniform: wgpu::Buffer,
    verts: Vec<V>,
    idx: Vec<u32>,
    /// scratch for one polygon: its ear-clipping ring and its outward normals
    ring: Vec<usize>,
    out: Vec<[f32; 2]>,
}

impl Zinc {
    pub fn new(gpu: &Gpu) -> Zinc {
        let dev = &gpu.device;
        let shader = gpu.shader("zinc", WGSL);
        let uniform = dev.create_buffer(&wgpu::BufferDescriptor {
            label: Some("zinc u"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("zinc"),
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
            label: Some("zinc"),
            layout: &bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            }],
        });
        let layout = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("zinc"),
            bind_group_layouts: &[Some(&bgl)],
            immediate_size: 0,
        });
        let attrs = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x4];
        let pipeline = dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("zinc"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<V>() as u64,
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
        Zinc {
            pipeline,
            bind,
            uniform,
            verts: Vec::new(),
            idx: Vec::new(),
            ring: Vec::new(),
            out: Vec::new(),
        }
    }

    /// One plate: the outline `pts` (px, either winding, simple), on `plane`, its rim `feather` px wide,
    /// `shade` how much of a full plate it covers (1 for zinc; less for a plate seen through gauze).
    pub fn plate(&mut self, pts: &[[f32; 2]], plane: Plane, feather: f32, shade: f32) {
        let n = pts.len();
        if n < 3 || self.verts.len() + 3 * n > MAX_VERTS {
            return;
        }
        if pts.iter().any(|p| !p[0].is_finite() || !p[1].is_finite()) {
            return;
        }
        let area: f32 = (0..n)
            .map(|i| {
                let (a, b) = (pts[i], pts[(i + 1) % n]);
                a[0] * b[1] - b[0] * a[1]
            })
            .sum::<f32>()
            * 0.5;
        if area.abs() < 1e-3 {
            return;
        }
        let k = plane.colour();
        let a = shade.clamp(0.0, 1.0);
        let full = [k[0] * a, k[1] * a, k[2] * a, a];
        let base = self.verts.len() as u32;
        for &p in pts {
            self.verts.push(V { p, c: full });
        }
        self.fill(pts, base, area > 0.0);
        // the rim: each edge pushed outward by the feather, fading to nothing
        let w = feather.max(0.5);
        let sgn = if area > 0.0 { 1.0 } else { -1.0 };
        self.out.clear();
        for i in 0..n {
            let p = pts[(i + n - 1) % n];
            let c = pts[i];
            let q = pts[(i + 1) % n];
            let e0 = norm([c[0] - p[0], c[1] - p[1]]);
            let e1 = norm([q[0] - c[0], q[1] - c[1]]);
            // outward: (e.y, -e.x) for a ring whose shoelace area is positive in y-down pixels
            let n0 = [e0[1] * sgn, -e0[0] * sgn];
            let n1 = [e1[1] * sgn, -e1[0] * sgn];
            let m = norm([n0[0] + n1[0], n0[1] + n1[1]]);
            let cos = (m[0] * n1[0] + m[1] * n1[1]).max(0.5);
            self.out.push([m[0] * w / cos, m[1] * w / cos]);
        }
        let rim = self.verts.len() as u32;
        for i in 0..n {
            let o = self.out[i];
            self.verts.push(V {
                p: [pts[i][0] + o[0], pts[i][1] + o[1]],
                c: [0.0; 4],
            });
        }
        for i in 0..n as u32 {
            let j = (i + 1) % n as u32;
            self.idx
                .extend_from_slice(&[base + i, base + j, rim + j, base + i, rim + j, rim + i]);
        }
    }

    /// Ear clipping: a plate's outline is a few dozen points, so the simple way is quick enough.
    fn fill(&mut self, pts: &[[f32; 2]], base: u32, ccw: bool) {
        let n = pts.len();
        self.ring.clear();
        self.ring.extend(0..n);
        let cross = |a: [f32; 2], b: [f32; 2], c: [f32; 2]| {
            let v = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
            if ccw {
                v
            } else {
                -v
            }
        };
        let mut guard = 0;
        while self.ring.len() > 3 && guard < 4 * n {
            guard += 1;
            let m = self.ring.len();
            let mut clipped = false;
            for i in 0..m {
                let (ia, ib, ic) = (
                    self.ring[(i + m - 1) % m],
                    self.ring[i],
                    self.ring[(i + 1) % m],
                );
                let (a, b, c) = (pts[ia], pts[ib], pts[ic]);
                if cross(a, b, c) <= 0.0 {
                    continue;
                }
                let inside = self.ring.iter().any(|&j| {
                    j != ia
                        && j != ib
                        && j != ic
                        && cross(a, b, pts[j]) > 0.0
                        && cross(b, c, pts[j]) > 0.0
                        && cross(c, a, pts[j]) > 0.0
                });
                if inside {
                    continue;
                }
                self.idx
                    .extend_from_slice(&[base + ia as u32, base + ib as u32, base + ic as u32]);
                self.ring.remove(i);
                clipped = true;
                break;
            }
            if !clipped {
                break;
            }
        }
        if self.ring.len() >= 3 {
            // what's left (three points, or a knot a bad outline made): a fan
            for k in 1..self.ring.len() - 1 {
                self.idx.extend_from_slice(&[
                    base + self.ring[0] as u32,
                    base + self.ring[k] as u32,
                    base + self.ring[k + 1] as u32,
                ]);
            }
        }
    }

    /// A strip of zinc from `a` to `b`, `wa` px wide at `a` and `wb` at `b` (a leg, a branch, a staff).
    pub fn strip(
        &mut self,
        a: [f32; 2],
        b: [f32; 2],
        wa: f32,
        wb: f32,
        plane: Plane,
        feather: f32,
    ) {
        let d = norm([b[0] - a[0], b[1] - a[1]]);
        let n = [-d[1], d[0]];
        let (ha, hb) = (wa * 0.5, wb * 0.5);
        let pts = [
            [a[0] + n[0] * ha, a[1] + n[1] * ha],
            [b[0] + n[0] * hb, b[1] + n[1] * hb],
            [b[0] - n[0] * hb, b[1] - n[1] * hb],
            [a[0] - n[0] * ha, a[1] - n[1] * ha],
        ];
        self.plate(&pts, plane, feather, 1.0);
    }

    /// A round plate of radius `r` px (a joint, a fruit), as many sides as it needs to look round.
    pub fn disc(&mut self, c: [f32; 2], r: f32, plane: Plane, feather: f32) {
        let sides = (r * 0.9).clamp(6.0, 28.0) as usize;
        let mut pts = [[0.0f32; 2]; 28];
        for (i, p) in pts.iter_mut().take(sides).enumerate() {
            let a = i as f32 / sides as f32 * std::f32::consts::TAU;
            *p = [c[0] + r * a.cos(), c[1] + r * a.sin()];
        }
        self.plate(&pts[..sides], plane, feather, 1.0);
    }

    /// Draws (and forgets) the plates into `view`, cleared first.
    pub fn render(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        size: [u32; 2],
    ) {
        gpu.queue.write_buffer(
            &self.uniform,
            0,
            bytemuck::cast_slice(&[size[0] as f32, size[1] as f32, 0.0, 0.0]),
        );
        let bufs = (!self.idx.is_empty()).then(|| {
            let v = gpu
                .device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("zinc v"),
                    contents: bytemuck::cast_slice(&self.verts),
                    usage: wgpu::BufferUsages::VERTEX,
                });
            let i = gpu
                .device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("zinc i"),
                    contents: bytemuck::cast_slice(&self.idx),
                    usage: wgpu::BufferUsages::INDEX,
                });
            (v, i)
        });
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("zinc"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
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
            if let Some((v, i)) = &bufs {
                pass.set_pipeline(&self.pipeline);
                pass.set_bind_group(0, &self.bind, &[]);
                pass.set_vertex_buffer(0, v.slice(..));
                pass.set_index_buffer(i.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(0..self.idx.len() as u32, 0, 0..1);
            }
        }
        self.verts.clear();
        self.idx.clear();
    }
}

fn norm(v: [f32; 2]) -> [f32; 2] {
    let l = (v[0] * v[0] + v[1] * v[1]).sqrt();
    if l > 1e-6 {
        [v[0] / l, v[1] / l]
    } else {
        [1.0, 0.0]
    }
}
