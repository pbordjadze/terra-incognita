//! Pieces cut with a blade: flat, hard-edged shapes laid on the sheet, as Eggeling and Niemeyer cut theirs
//! from paper (straight cuts and true arcs, no rounded strokes). Each piece is a convex polygon fanned into
//! triangles; only its outer edges are cut (smoothed over a pixel, as the lens sees a cut edge), so pieces
//! of one sheet laid edge to edge, or over each other in one flat colour, read as a single cut-out with no
//! seam. Colours are the sheet's channels (`sheet.rs`): red light through a cut, green foil, blue its facet.
//!
//! Two passes into the sheet: `over` (a piece of paper or a cut laid over what is there) and `add` (light
//! through cuts that overlap adds up, as the painter's light does).

use toy_kit::Gpu;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Vert {
    pos: [f32; 2],
    col: [f32; 4],
    /// the vertex's barycentric corner, and which of the triangle's edges are cut edges (bits 0..3)
    e: [f32; 4],
}

/// The most vertices a frame lays (more are left off): a whole song's shapes and four wrens.
const MOST: usize = 1 << 14;

/// A frame's pieces, laid out on the CPU.
#[derive(Default)]
pub struct Pieces {
    over: Vec<Vert>,
    add: Vec<Vert>,
}

impl Pieces {
    pub fn with_capacity(n: usize) -> Pieces {
        Pieces {
            over: Vec::with_capacity(n),
            add: Vec::with_capacity(n),
        }
    }

    pub fn clear(&mut self) {
        self.over.clear();
        self.add.clear();
    }

    /// A convex piece `rim` (in order round it) laid over the sheet in `col` (straight colour).
    pub fn over(&mut self, rim: &[[f64; 2]], col: [f32; 4]) {
        fan(&mut self.over, rim, col);
    }

    /// A convex piece of light added to the sheet's (red) light.
    pub fn light(&mut self, rim: &[[f64; 2]], amount: f64) {
        let a = amount.clamp(0.0, 1.0) as f32;
        fan(&mut self.add, rim, [1.0, 0.0, 0.0, a]);
    }

    /// A strip of light between two lines of points (a quad between each pair), its ends and both sides cut.
    pub fn light_band(&mut self, a: &[[f64; 2]], b: &[[f64; 2]], amount: f64) {
        let col = [1.0, 0.0, 0.0, amount.clamp(0.0, 1.0) as f32];
        let n = a.len().min(b.len());
        for i in 1..n {
            // the band's sides are a[] and b[]; the joins between quads are not cut
            let q = [a[i - 1], a[i], b[i], b[i - 1]];
            if self.add.len() + 6 > MOST {
                return;
            }
            let first = i == 1;
            let last = i == n - 1;
            // triangle a0 a1 b1: edges opposite a0 (a1-b1: the join, cut only at the band's end), a1 (a0-b1:
            // inner), b1 (a0-a1: the side)
            tri(&mut self.add, [q[0], q[1], q[2]], col, [last, false, true]);
            // triangle a0 b1 b0: opposite a0 (b1-b0: the side), b1 (a0-b0: the join, cut at the start), b0 (inner)
            tri(&mut self.add, [q[0], q[2], q[3]], col, [true, first, false]);
        }
    }
}

fn tri(out: &mut Vec<Vert>, p: [[f64; 2]; 3], col: [f32; 4], cut: [bool; 3]) {
    let bits = cut[0] as u32 | (cut[1] as u32) << 1 | (cut[2] as u32) << 2;
    let corners = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    for (q, c) in p.iter().zip(corners) {
        if !(q[0].is_finite() && q[1].is_finite()) {
            return;
        }
        out.push(Vert {
            pos: [q[0] as f32, q[1] as f32],
            col,
            e: [c[0], c[1], c[2], bits as f32],
        });
    }
}

/// A convex polygon fanned from its centre, every rim edge a cut edge.
fn fan(out: &mut Vec<Vert>, rim: &[[f64; 2]], col: [f32; 4]) {
    let n = rim.len();
    if n < 3 || out.len() + 3 * n > MOST {
        return;
    }
    let mut c = [0.0, 0.0];
    for p in rim {
        c[0] += p[0] / n as f64;
        c[1] += p[1] / n as f64;
    }
    for i in 0..n {
        let a = rim[i];
        let b = rim[(i + 1) % n];
        // opposite the centre is the rim's edge: the only cut
        tri(out, [c, a, b], col, [true, false, false]);
    }
}

/// The GPU side: one buffer for a frame's pieces, drawn over and then added into the sheet.
pub struct CutPass {
    buf: wgpu::Buffer,
    uniform: wgpu::Buffer,
    bind: wgpu::BindGroup,
    over: wgpu::RenderPipeline,
    add: wgpu::RenderPipeline,
}

const WGSL: &str = r#"
struct U { size: vec2<f32>, _p: vec2<f32> };
@group(0) @binding(0) var<uniform> u: U;
struct VI { @location(0) pos: vec2<f32>, @location(1) col: vec4<f32>, @location(2) e: vec4<f32> };
struct VO { @builtin(position) pos: vec4<f32>, @location(0) col: vec4<f32>, @location(1) e: vec3<f32>,
  @location(2) @interpolate(flat) bits: u32 };
@vertex fn vs_main(v: VI) -> VO {
  var o: VO;
  o.pos = vec4<f32>(v.pos.x / u.size.x * 2.0 - 1.0, 1.0 - v.pos.y / u.size.y * 2.0, 0.0, 1.0);
  o.col = v.col; o.e = v.e.xyz; o.bits = u32(v.e.w + 0.5);
  return o;
}
// how far inside the cut edges this pixel is, in pixels: the barycentric toward each cut edge's corner
fn cover(i: VO) -> f32 {
  let w = max(fwidth(i.e), vec3<f32>(1e-5));
  let d = i.e / w;
  var m = 1e6;
  if ((i.bits & 1u) != 0u) { m = min(m, d.x); }
  if ((i.bits & 2u) != 0u) { m = min(m, d.y); }
  if ((i.bits & 4u) != 0u) { m = min(m, d.z); }
  return clamp(m + 0.5, 0.0, 1.0);
}
@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let a = cover(i) * i.col.a;
  return vec4<f32>(i.col.rgb * a, a);
}
"#;

impl CutPass {
    pub fn new(gpu: &Gpu) -> CutPass {
        let dev = &gpu.device;
        let shader = gpu.shader("wrens cuts", WGSL);
        let uniform = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("wrens cuts"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("wrens cuts"),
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
            label: Some("wrens cuts"),
            layout: &bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            }],
        });
        let layout = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("wrens cuts"),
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
                src_factor: wgpu::BlendFactor::Zero,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
        };
        let pipe = |blend: wgpu::BlendState| {
            dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("wrens cuts"),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs_main"),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: std::mem::size_of::<Vert>() as u64,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x4, 2 => Float32x4],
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
                        blend: Some(blend),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                    compilation_options: Default::default(),
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        CutPass {
            buf: gpu.buffer(&wgpu::BufferDescriptor {
                label: Some("wrens pieces"),
                size: (2 * MOST * std::mem::size_of::<Vert>()) as u64,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
            uniform,
            bind,
            over: pipe(Gpu::over()),
            add: pipe(add),
        }
    }

    /// Lays `p` on the sheet (`view`, of `size` px), the light added first, then the pieces over it.
    pub fn draw(
        &self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        size: [u32; 2],
        p: &Pieces,
    ) {
        let size_bytes = [size[0] as f32, size[1] as f32, 0.0, 0.0];
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::cast_slice(&size_bytes));
        let na = p.add.len().min(MOST);
        let no = p.over.len().min(MOST);
        let stride = std::mem::size_of::<Vert>() as u64;
        if na > 0 {
            gpu.queue
                .write_buffer(&self.buf, 0, bytemuck::cast_slice(&p.add[..na]));
        }
        if no > 0 {
            gpu.queue.write_buffer(
                &self.buf,
                MOST as u64 * stride,
                bytemuck::cast_slice(&p.over[..no]),
            );
        }
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("wrens cuts"),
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
        pass.set_bind_group(0, &self.bind, &[]);
        pass.set_vertex_buffer(0, self.buf.slice(..));
        if na > 0 {
            pass.set_pipeline(&self.add);
            pass.draw(0..na as u32, 0..1);
        }
        if no > 0 {
            pass.set_pipeline(&self.over);
            pass.draw(MOST as u32..(MOST + no) as u32, 0..1);
        }
    }
}
