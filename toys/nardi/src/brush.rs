//! The brush: one stroke of oil paint from a wide, flat house-painter's brush, as Pirosmani laid his on
//! black oilcloth. A stroke is a band from `a` to `b` that may narrow (a triangle's point is one stroke,
//! wide at the base, a hair at the tip), loaded with paint at its start: each bristle carries its own share
//! and runs dry at its own place along the stroke, so the stroke's end frays into separate bristle marks
//! with the black between them, and where the paint is thin the black shows through it (one layer of
//! paint, no ground: the cloth is the ground). The paint's colour streaks a little along the bristles.
//!
//! Every stroke of a frame is one instance of one draw, blended over (premultiplied) into a layer.

use bytemuck::{Pod, Zeroable};
use toy_kit::later::Later;
use toy_kit::Gpu;
use wgpu::util::DeviceExt;

/// One stroke (pixels from the top left).
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug, Default)]
pub struct Stroke {
    pub a: [f32; 2],
    pub b: [f32; 2],
    /// half-widths at `a` and at `b`; how loaded the brush is (1 holds to the end, 0.3 runs dry early);
    /// the stroke's own seed
    pub w: [f32; 4],
    /// straight RGB and the paint's opacity where it lies thick
    pub color: [f32; 4],
}

const WGSL: &str = r#"
struct U { size: vec2<f32>, px: f32, _p: f32 };
@group(0) @binding(0) var<uniform> u: U;
struct S { @location(0) a: vec2<f32>, @location(1) b: vec2<f32>, @location(2) w: vec4<f32>, @location(3) color: vec4<f32> };
struct O {
  @builtin(position) pos: vec4<f32>,
  @location(0) uv: vec2<f32>,
  @location(1) len: f32,
  @location(2) w: vec4<f32>,
  @location(3) color: vec4<f32>,
};
fn h1(x: f32) -> f32 { return fract(sin(x * 91.3458) * 47453.5453); }
fn h2(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn n1(x: f32, s: f32) -> f32 {
  let i = floor(x); let f = fract(x); let k = f * f * (3.0 - 2.0 * f);
  return mix(h2(vec2<f32>(i, s)), h2(vec2<f32>(i + 1.0, s)), k);
}
@vertex fn vs_main(@builtin(vertex_index) vi: u32, s: S) -> O {
  var d = s.b - s.a;
  let len = max(length(d), 1e-3);
  var dir = vec2<f32>(1.0, 0.0);
  if (length(d) > 1e-3) { dir = d / len; }
  let nrm = vec2<f32>(-dir.y, dir.x);
  let wm = max(s.w.x, s.w.y);
  let cap = wm * 0.8 + 2.0;
  let corner = array<vec2<f32>, 6>(vec2(0.0,-1.0), vec2(1.0,-1.0), vec2(1.0,1.0), vec2(0.0,-1.0), vec2(1.0,1.0), vec2(0.0,1.0))[vi];
  // along: from a less the cap to b plus the cap; across: the wider half-width and a pixel
  let along = mix(-cap, len + cap, corner.x);
  let across = corner.y * (wm + 1.5);
  let p = s.a + dir * along + nrm * across;
  var o: O;
  o.pos = vec4<f32>(p.x / u.size.x * 2.0 - 1.0, 1.0 - p.y / u.size.y * 2.0, 0.0, 1.0);
  o.uv = vec2<f32>(along, across);
  o.len = len;
  o.w = s.w;
  o.color = s.color;
  return o;
}
@fragment fn fs_main(i: O) -> @location(0) vec4<f32> {
  let len = i.len;
  let along = i.uv.x;
  let t = clamp(along / len, 0.0, 1.0);
  let w = max(mix(i.w.x, i.w.y, t), 0.35);
  let seed = i.w.w;
  let load = i.w.z;
  // the ragged edge of a stroke: the bristles at the sides wander
  let edge = 1.0 - 0.10 * n1(along / max(w, 2.0) * 1.3, seed * 7.0) - 0.06 * n1(along * 0.35, seed * 3.0 + 1.0);
  let v = i.uv.y / w;
  // the ends: the brush set down (a soft round blob) and lifted (thinning out)
  let over = max(-along, along - len) / (w * 0.75 + 0.5);
  let shape = v * v + max(over, 0.0) * max(over, 0.0);
  let aa = u.px / w;
  let inside = 1.0 - smoothstep(edge * edge - aa, edge * edge + aa, shape);
  if (inside <= 0.0) { discard; }
  // the bristles: about one every 1.4 px of the brush's width, each with its own load
  let nb = clamp(w * 2.0 / (1.4 * u.px), 3.0, 60.0);
  let bi = floor((clamp(v, -0.999, 0.999) * 0.5 + 0.5) * nb);
  let rb = h2(vec2<f32>(bi, seed));
  let rb2 = h2(vec2<f32>(bi + 17.0, seed * 1.7));
  // where this bristle runs dry along the stroke (0 at a, 1 at b; a loaded brush lasts past the end)
  let dry = load * (0.55 + 0.75 * rb);
  let carried = 1.0 - smoothstep(dry - 0.12, dry + 0.04, t);
  // a drying bristle skips: gaps open toward its end, soft-edged
  let run = t / max(dry, 0.05);
  let skip = smoothstep(0.55, 1.0, run) * (0.35 + 0.45 * rb2);
  let gaps = smoothstep(skip - 0.12, skip + 0.12, n1(along / (6.0 * u.px) + rb * 31.0, seed + bi));
  let paint = carried * gaps;
  if (paint <= 0.0) { discard; }
  // thick at the start, thin where the brush is giving out: the black shows through thin paint
  let thick = clamp(1.15 - t / max(dry, 0.05) * 0.75, 0.25, 1.0);
  let a = inside * paint * mix(0.42, 1.0, thick) * i.color.w;
  let tone = 0.9 + 0.2 * rb + 0.06 * (rb2 - 0.5);
  let c = clamp(i.color.rgb * tone, vec3<f32>(0.0), vec3<f32>(1.0));
  return vec4<f32>(c * a, a);
}
"#;

/// The strokes of a frame and the pipeline that lays them.
pub struct Brush {
    pipe: Later<wgpu::RenderPipeline>,
    bind: wgpu::BindGroup,
    uniform: wgpu::Buffer,
    pub strokes: Vec<Stroke>,
}

impl Brush {
    pub fn new(gpu: &Gpu) -> Brush {
        let dev = &gpu.device;
        let uniform = dev.create_buffer(&wgpu::BufferDescriptor {
            label: Some("brush u"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("brush"),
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
            label: Some("brush"),
            layout: &bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            }],
        });
        let g = gpu.clone();
        let pipe = Later::new(move || {
            let dev = &g.device;
            let shader = g.shader("nardi brush", WGSL);
            let layout = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("brush"),
                bind_group_layouts: &[Some(&bgl)],
                immediate_size: 0,
            });
            let attrs = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x4, 3 => Float32x4];
            dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("brush"),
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
                        format: g.format,
                        blend: Some(Gpu::over()),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                    compilation_options: Default::default(),
                }),
                multiview_mask: None,
                cache: None,
            })
        });
        Brush {
            pipe,
            bind,
            uniform,
            strokes: Vec::with_capacity(4096),
        }
    }

    pub fn ready(&mut self) -> bool {
        self.pipe.ready()
    }

    /// Lays (and forgets) the strokes into `view` of `size` px, `px` the pixels a point; `clear` first if
    /// asked (to transparent).
    pub fn render(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        size: [u32; 2],
        px: f32,
        clear: bool,
    ) {
        let bounds = [size[0] as f32, size[1] as f32];
        self.strokes.retain(|s| {
            let r = s.w[0].max(s.w[1]) * 2.0 + 4.0;
            let ok = s.a.iter().chain(s.b.iter()).all(|x| x.is_finite())
                && s.w.iter().all(|x| x.is_finite());
            ok && !(s.a[0].max(s.b[0]) + r < 0.0
                || s.a[0].min(s.b[0]) - r > bounds[0]
                || s.a[1].max(s.b[1]) + r < 0.0
                || s.a[1].min(s.b[1]) - r > bounds[1])
        });
        gpu.queue.write_buffer(
            &self.uniform,
            0,
            bytemuck::cast_slice(&[bounds[0], bounds[1], px.max(0.5), 0.0]),
        );
        let buf = (!self.strokes.is_empty()).then(|| {
            gpu.device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("strokes"),
                    contents: bytemuck::cast_slice(&self.strokes),
                    usage: wgpu::BufferUsages::VERTEX,
                })
        });
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("brush"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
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
        if let Some(buf) = &buf {
            pass.set_pipeline(self.pipe.wait());
            pass.set_bind_group(0, &self.bind, &[]);
            pass.set_vertex_buffer(0, buf.slice(..));
            pass.draw(0..6, 0..self.strokes.len() as u32);
        }
        drop(pass);
        self.strokes.clear();
    }
}
