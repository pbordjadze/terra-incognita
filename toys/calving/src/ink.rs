//! The engraver's marks: filled shapes of paper and lines of ink, in pixels, drawn in the order given (so
//! a near berg's paper covers the far one's lines), one draw a frame. And the tools that lay lines as the
//! sets were lined in Zeman's studio: `hatch` rules parallel lines across a shape in the shape's own frame
//! (the paint roller ran on the prop, so the lines turn when the prop turns), their weight following a tone,
//! so a grey is only lines, closer or heavier.

use bytemuck::{Pod, Zeroable};
use toy_kit::Gpu;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Vert {
    pub p: [f32; 2],
    /// across the line (−1..1) and the line's half width in px (0 for a fill)
    pub a: [f32; 2],
    pub c: [f32; 4],
}

const WGSL: &str = r#"
struct U { size: vec2<f32>, off: vec2<f32> };
@group(0) @binding(0) var<uniform> u: U;
struct I { @location(0) p: vec2<f32>, @location(1) a: vec2<f32>, @location(2) c: vec4<f32> };
struct O { @builtin(position) pos: vec4<f32>, @location(0) a: vec2<f32>, @location(1) c: vec4<f32> };
@vertex fn vs_main(i: I) -> O {
  var o: O;
  let p = i.p + u.off;
  o.pos = vec4<f32>(p.x / u.size.x * 2.0 - 1.0, 1.0 - p.y / u.size.y * 2.0, 0.0, 1.0);
  o.a = i.a; o.c = i.c;
  return o;
}
@fragment fn fs_main(i: O) -> @location(0) vec4<f32> {
  var k = 1.0;
  if (i.a.y > 0.0) {
    // the line's edge: a pixel of antialiasing (the quad runs half a pixel past it)
    k = clamp((1.0 - abs(i.a.x)) * i.a.y, 0.0, 1.0);
  }
  return i.c * k;
}
"#;

pub struct Ink {
    pipeline: wgpu::RenderPipeline,
    bind: wgpu::BindGroup,
    uniform: wgpu::Buffer,
    buf: Option<(wgpu::Buffer, u64)>,
    pub verts: Vec<Vert>,
}

/// Paper and ink (premultiplied, opaque).
pub const PAPER: [f32; 4] = [0.93, 0.915, 0.885, 1.0];
pub const INK: [f32; 4] = [0.07, 0.065, 0.06, 1.0];

impl Ink {
    pub fn new(gpu: &Gpu) -> Ink {
        let shader = gpu.shader("calving ink", WGSL);
        let uniform = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("calving ink"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bgl = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("calving ink"),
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
        let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("calving ink"),
            layout: &bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            }],
        });
        let layout = gpu
            .device
            .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("calving ink"),
                bind_group_layouts: &[Some(&bgl)],
                immediate_size: 0,
            });
        let pipeline = gpu
            .device
            .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("calving ink"),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs_main"),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: std::mem::size_of::<Vert>() as u64,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x4],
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
        Ink {
            pipeline,
            bind,
            uniform,
            buf: None,
            verts: Vec::with_capacity(1 << 16),
        }
    }

    /// A straight line of ink from `a` to `b`, `w` px wide (a hairline under a pixel fades rather than
    /// vanishing).
    pub fn line(&mut self, a: [f32; 2], b: [f32; 2], w: f32, c: [f32; 4]) {
        if w <= 0.05 {
            return;
        }
        let d = [b[0] - a[0], b[1] - a[1]];
        let l = (d[0] * d[0] + d[1] * d[1]).sqrt();
        if l < 1e-3 || !l.is_finite() {
            return;
        }
        // the quad reaches half a pixel past the line's edge, for its antialiasing; a line under a pixel
        // is drawn a pixel wide and fainter
        let fade = w.min(1.0);
        let hw = w.max(1.0) * 0.5 + 0.5;
        let n = [-d[1] / l * hw, d[0] / l * hw];
        let t = [d[0] / l * 0.5, d[1] / l * 0.5];
        let a2 = [a[0] - t[0], a[1] - t[1]];
        let b2 = [b[0] + t[0], b[1] + t[1]];
        let c = [c[0] * fade, c[1] * fade, c[2] * fade, c[3] * fade];
        let v = |p: [f32; 2], s: f32| Vert { p, a: [s, hw], c };
        let q = [
            v([a2[0] + n[0], a2[1] + n[1]], 1.0),
            v([b2[0] + n[0], b2[1] + n[1]], 1.0),
            v([b2[0] - n[0], b2[1] - n[1]], -1.0),
            v([a2[0] - n[0], a2[1] - n[1]], -1.0),
        ];
        self.verts
            .extend_from_slice(&[q[0], q[1], q[2], q[0], q[2], q[3]]);
    }

    /// A polyline, `w` px wide.
    pub fn path(&mut self, pts: &[[f32; 2]], w: f32, c: [f32; 4]) {
        for p in pts.windows(2) {
            self.line(p[0], p[1], w, c);
        }
    }

    /// A shape of solid colour (any simple polygon: ear-clipped).
    pub fn fill(&mut self, poly: &[[f32; 2]], c: [f32; 4]) {
        let v = |p: [f32; 2]| Vert {
            p,
            a: [0.0, 0.0],
            c,
        };
        for t in triangulate(poly) {
            self.verts
                .extend_from_slice(&[v(poly[t[0]]), v(poly[t[1]]), v(poly[t[2]])]);
        }
    }

    /// A dot of ink (a short fat line).
    pub fn dot(&mut self, p: [f32; 2], r: f32, c: [f32; 4]) {
        self.line([p[0] - r * 0.5, p[1]], [p[0] + r * 0.5, p[1]], r * 1.6, c);
    }

    pub fn clear(&mut self) {
        self.verts.clear();
    }

    /// Draws what was laid this frame over `view`, shifted by `off` px (the pass's own weave in the gate).
    pub fn render(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        size: [u32; 2],
        off: [f32; 2],
    ) {
        if self.verts.is_empty() {
            return;
        }
        let bytes = (self.verts.len() * std::mem::size_of::<Vert>()) as u64;
        if self.buf.as_ref().is_none_or(|b| b.1 < bytes) {
            let cap = bytes.next_power_of_two().max(1 << 16);
            self.buf = Some((
                gpu.buffer(&wgpu::BufferDescriptor {
                    label: Some("calving ink verts"),
                    size: cap,
                    usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                }),
                cap,
            ));
        }
        let Some((buf, _)) = self.buf.as_ref() else {
            return;
        };
        gpu.queue
            .write_buffer(buf, 0, bytemuck::cast_slice(&self.verts));
        let u = [size[0] as f32, size[1] as f32, off[0], off[1]];
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::cast_slice(&u));
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("calving ink"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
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
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.bind, &[]);
        pass.set_vertex_buffer(0, buf.slice(..bytes));
        pass.draw(0..self.verts.len() as u32, 0..1);
    }
}

/// Triangles of a simple polygon by ear clipping (either winding).
pub fn triangulate(poly: &[[f32; 2]]) -> Vec<[usize; 3]> {
    let n = poly.len();
    let mut out = Vec::new();
    if n < 3 {
        return out;
    }
    let mut area = 0.0;
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        area += a[0] * b[1] - b[0] * a[1];
    }
    let ccw = area > 0.0;
    let mut idx: Vec<usize> = (0..n).collect();
    let cross = |o: [f32; 2], a: [f32; 2], b: [f32; 2]| {
        (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
    };
    let mut guard = 0;
    while idx.len() > 3 && guard < n * n {
        guard += 1;
        let m = idx.len();
        let mut cut = None;
        for k in 0..m {
            let (i0, i1, i2) = (idx[(k + m - 1) % m], idx[k], idx[(k + 1) % m]);
            let (a, b, c) = (poly[i0], poly[i1], poly[i2]);
            let cr = cross(a, b, c);
            if (cr > 0.0) != ccw || cr.abs() < 1e-9 {
                continue;
            }
            let mut empty = true;
            for &j in &idx {
                if j == i0 || j == i1 || j == i2 {
                    continue;
                }
                let p = poly[j];
                let s1 = cross(a, b, p);
                let s2 = cross(b, c, p);
                let s3 = cross(c, a, p);
                let inside = if ccw {
                    s1 > 0.0 && s2 > 0.0 && s3 > 0.0
                } else {
                    s1 < 0.0 && s2 < 0.0 && s3 < 0.0
                };
                if inside {
                    empty = false;
                    break;
                }
            }
            if empty {
                cut = Some(k);
                break;
            }
        }
        let k = cut.unwrap_or(0);
        let m = idx.len();
        out.push([idx[(k + m - 1) % m], idx[k], idx[(k + 1) % m]]);
        idx.remove(k);
    }
    if idx.len() == 3 {
        out.push([idx[0], idx[1], idx[2]]);
    }
    out
}

/// Parallel lines across a polygon (px), at angle `ang` (radians, screen), `gap` px apart, offset by
/// `phase` px (so lines ride with a moving shape): each line cut where it crosses the outline (even–odd)
/// into pieces about `piece` px long, and each piece handed to `put(a, b)`.
pub fn hatch(
    poly: &[[f32; 2]],
    ang: f32,
    gap: f32,
    phase: f32,
    piece: f32,
    mut put: impl FnMut([f32; 2], [f32; 2]),
) {
    if poly.len() < 3 || gap < 0.5 {
        return;
    }
    let (s, c) = ang.sin_cos();
    let d = [c, s];
    let n = [-s, c];
    let (mut lo, mut hi) = (f32::MAX, f32::MIN);
    for p in poly {
        let o = p[0] * n[0] + p[1] * n[1];
        lo = lo.min(o);
        hi = hi.max(o);
    }
    let first = ((lo - phase) / gap).ceil() as i64;
    let last = ((hi - phase) / gap).floor() as i64;
    if last - first > 4000 {
        return;
    }
    let mut xs: Vec<f32> = Vec::with_capacity(16);
    let m = poly.len();
    for k in first..=last {
        let o = phase + k as f32 * gap;
        xs.clear();
        for i in 0..m {
            let a = poly[i];
            let b = poly[(i + 1) % m];
            let oa = a[0] * n[0] + a[1] * n[1];
            let ob = b[0] * n[0] + b[1] * n[1];
            if (oa > o) != (ob > o) {
                let t = (o - oa) / (ob - oa);
                let p = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
                xs.push(p[0] * d[0] + p[1] * d[1]);
            }
        }
        xs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        for pair in xs.chunks(2) {
            if pair.len() < 2 {
                continue;
            }
            let (u0, u1) = (pair[0], pair[1]);
            let pieces = (((u1 - u0) / piece).ceil() as usize).clamp(1, 200);
            for j in 0..pieces {
                let a = u0 + (u1 - u0) * j as f32 / pieces as f32;
                let b = u0 + (u1 - u0) * (j + 1) as f32 / pieces as f32;
                put(
                    [d[0] * a + n[0] * o, d[1] * a + n[1] * o],
                    [d[0] * b + n[0] * o, d[1] * b + n[1] * o],
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_concave_shape_triangulates_to_its_area() {
        let l = [
            [0.0, 0.0],
            [4.0, 0.0],
            [4.0, 1.0],
            [1.0, 1.0],
            [1.0, 3.0],
            [0.0, 3.0],
        ];
        let tri = triangulate(&l);
        let area: f32 = tri
            .iter()
            .map(|t| {
                let (a, b, c) = (l[t[0]], l[t[1]], l[t[2]]);
                ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])).abs() * 0.5
            })
            .sum();
        assert!((area - 6.0).abs() < 1e-3, "{area}");
    }

    #[test]
    fn hatching_a_square_lays_its_lines() {
        let sq = [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]];
        let mut n = 0;
        let mut len = 0.0;
        hatch(&sq, 0.0, 2.0, 1.0, 100.0, |a, b| {
            n += 1;
            len += (b[0] - a[0]).abs();
        });
        assert_eq!(n, 5);
        assert!((len - 50.0).abs() < 1e-3);
    }
}
