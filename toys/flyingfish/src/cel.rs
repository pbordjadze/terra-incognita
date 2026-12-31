//! The cels as triangles: painted regions, flat and opaque as gouache on acetate is, and ink lines whose
//! edges are smooth at any width. Each picture is built afresh (`paint.rs`) in the order its layers lie
//! under the camera: the painted background card first, then each cel over it. (The pipeline is Victoria's
//! `cel.rs`, trimmed: no flood of wet paint here.)

use toy_kit::Gpu;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, Debug)]
pub struct V {
    pub p: [f32; 2],
    /// premultiplied colour
    pub c: [f32; 4],
    /// an ink line's distance from its middle and its half-width, pixels (half-width 0: a painted region)
    pub e: [f32; 2],
}

const WGSL: &str = r#"
struct U { size: vec2<f32>, _p: vec2<f32> };
@group(0) @binding(0) var<uniform> u: U;
struct VI { @location(0) p: vec2<f32>, @location(1) c: vec4<f32>, @location(2) e: vec2<f32> };
struct VO { @builtin(position) pos: vec4<f32>, @location(0) c: vec4<f32>, @location(1) e: vec2<f32> };
@vertex fn vs_main(v: VI) -> VO {
  var o: VO;
  o.pos = vec4<f32>(v.p.x / u.size.x * 2.0 - 1.0, 1.0 - v.p.y / u.size.y * 2.0, 0.0, 1.0);
  o.c = v.c; o.e = v.e;
  return o;
}
@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  var a = 1.0;
  if (i.e.y > 0.0) {
    a = clamp(i.e.y - abs(i.e.x) + 0.5, 0.0, 1.0);
  }
  return i.c * a;
}
"#;

pub struct Cels {
    pipe: wgpu::RenderPipeline,
    bind: wgpu::BindGroup,
    uniform: wgpu::Buffer,
    buf: Option<(wgpu::Buffer, u64)>,
    count: u32,
}

impl Cels {
    pub fn new(gpu: &Gpu) -> Cels {
        let dev = &gpu.device;
        let shader = gpu.shader("flyingfish cels", WGSL);
        let uniform = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("cels u"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("cels"),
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
            label: Some("cels"),
            layout: &bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            }],
        });
        let layout = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("cels"),
            bind_group_layouts: &[Some(&bgl)],
            immediate_size: 0,
        });
        let attrs = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x4, 2 => Float32x2];
        let pipe = dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("cels"),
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
        Cels {
            pipe,
            bind,
            uniform,
            buf: None,
            count: 0,
        }
    }

    /// Takes a new picture's triangles (only when one is due).
    pub fn upload(&mut self, gpu: &Gpu, verts: &[V]) {
        self.count = verts.len() as u32;
        if verts.is_empty() {
            return;
        }
        let bytes: &[u8] = bytemuck::cast_slice(verts);
        let need = bytes.len() as u64;
        match &self.buf {
            Some((b, cap)) if *cap >= need => gpu.queue.write_buffer(b, 0, bytes),
            _ => {
                // room to grow, so a busier picture does not make a new buffer each time
                let cap = (need * 3 / 2).next_power_of_two();
                let b = gpu.buffer(&wgpu::BufferDescriptor {
                    label: Some("cels"),
                    size: cap,
                    usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
                gpu.queue.write_buffer(&b, 0, bytes);
                self.buf = Some((b, cap));
            }
        }
    }

    /// Draws the picture into `target`, cleared to `clear` first.
    pub fn render(
        &self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        size: [u32; 2],
        clear: [f64; 3],
    ) {
        gpu.queue.write_buffer(
            &self.uniform,
            0,
            bytemuck::cast_slice(&[size[0] as f32, size[1] as f32, 0.0, 0.0]),
        );
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("cels"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target,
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
        });
        let Some((buf, _)) = &self.buf else {
            return;
        };
        if self.count == 0 {
            return;
        }
        pass.set_pipeline(&self.pipe);
        pass.set_bind_group(0, &self.bind, &[]);
        pass.set_vertex_buffer(0, buf.slice(..));
        pass.draw(0..self.count, 0..1);
    }
}

/// A picture being made: regions painted and lines inked, in order.
#[derive(Default)]
pub struct Sheet {
    pub v: Vec<V>,
}

fn pm(c: [f32; 3], a: f32) -> [f32; 4] {
    [c[0] * a, c[1] * a, c[2] * a, a]
}

impl Sheet {
    pub fn clear(&mut self) {
        self.v.clear();
    }

    fn tri(&mut self, a: [f32; 2], b: [f32; 2], c: [f32; 2], col: [f32; 4]) {
        for p in [a, b, c] {
            self.v.push(V {
                p,
                c: col,
                e: [0.0, 0.0],
            });
        }
    }

    /// A painted region bounded by `pts` (pixels), fanned from its middle: the regions here are convex or
    /// nearly (a fin, a body, a disc), so a fan from their middle covers them.
    pub fn fill(&mut self, pts: &[[f32; 2]], c: [f32; 3], a: f32) {
        if pts.len() < 3 {
            return;
        }
        let n = pts.len() as f32;
        let mut m = [0.0, 0.0];
        for p in pts {
            m[0] += p[0] / n;
            m[1] += p[1] / n;
        }
        let col = pm(c, a);
        for i in 0..pts.len() {
            self.tri(m, pts[i], pts[(i + 1) % pts.len()], col);
        }
    }

    /// A band painted between two lines of points with the same x's, top `a` and bottom `b`.
    pub fn band(&mut self, top: &[[f32; 2]], bottom: &[[f32; 2]], c: [f32; 3]) {
        let col = pm(c, 1.0);
        for i in 1..top.len().min(bottom.len()) {
            let (a0, a1, b0, b1) = (top[i - 1], top[i], bottom[i - 1], bottom[i]);
            self.tri(a0, a1, b0, col);
            self.tri(a1, b1, b0, col);
        }
    }

    /// A disc of paint.
    pub fn disc(&mut self, c: [f32; 2], r: f32, col: [f32; 3], a: f32) {
        let n = ((r * 0.6) as usize).clamp(10, 40);
        let mut pts = [[0.0f32; 2]; 40];
        for (i, p) in pts.iter_mut().enumerate().take(n) {
            let t = i as f32 / n as f32 * std::f32::consts::TAU;
            *p = [c[0] + r * t.cos(), c[1] + r * t.sin()];
        }
        self.fill(&pts[..n], col, a);
    }

    /// An ink line through `pts`, `w(i)` its half-width at each point (a brush's line swells and thins);
    /// closed back to its start if `closed`.
    pub fn ink(&mut self, pts: &[[f32; 2]], closed: bool, c: [f32; 3], w: &dyn Fn(usize) -> f32) {
        let n = pts.len();
        if n < 2 {
            return;
        }
        let segs = if closed { n } else { n - 1 };
        let col = pm(c, 1.0);
        for i in 0..segs {
            let a = pts[i];
            let b = pts[(i + 1) % n];
            let (wa, wb) = (w(i).max(0.3), w((i + 1) % n).max(0.3));
            let d = [b[0] - a[0], b[1] - a[1]];
            let len = d[0].hypot(d[1]);
            if len < 1e-3 {
                continue;
            }
            let t = [d[0] / len, d[1] / len];
            let nrm = [-t[1], t[0]];
            // each segment runs on past its ends by its half-width, so the joins close
            let ha = wa + 1.0;
            let hb = wb + 1.0;
            let a2 = [a[0] - t[0] * wa * 0.7, a[1] - t[1] * wa * 0.7];
            let b2 = [b[0] + t[0] * wb * 0.7, b[1] + t[1] * wb * 0.7];
            let q = [
                ([a2[0] + nrm[0] * ha, a2[1] + nrm[1] * ha], ha, wa),
                ([a2[0] - nrm[0] * ha, a2[1] - nrm[1] * ha], -ha, wa),
                ([b2[0] + nrm[0] * hb, b2[1] + nrm[1] * hb], hb, wb),
                ([b2[0] - nrm[0] * hb, b2[1] - nrm[1] * hb], -hb, wb),
            ];
            for k in [0, 1, 2, 2, 1, 3] {
                self.v.push(V {
                    p: q[k].0,
                    c: col,
                    e: [q[k].1, q[k].2],
                });
            }
        }
    }
}
