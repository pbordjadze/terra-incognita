//! Watercolour, laid as a wash: what each brushful leaves on the paper is pigment, and a wash is one flat
//! wet pool of it, so the strokes of one wash run together rather than darken where they cross. Here a
//! wash is the kit painter's soft shapes written into a sheet that keeps, at each pixel, the most pigment
//! any of them laid (a `Max` blend): its red, green and blue are how strongly the pigment takes away each
//! colour of the paper's light (its absorbance, a quarter scale), and the paper's own pass
//! (`paper.wgsl`) dries it: the pigment carried to the wash's rim, settled into the paper's tooth.
//!
//! The kit's painter blends only over and add, so this one is written here, with the kit's own shape and
//! shader.

use toy_kit::paint::Shape;
use toy_kit::Gpu;
use wgpu::util::DeviceExt;

const WGSL: &str = r#"
struct U { size: vec2<f32>, _p: vec2<f32> };
@group(0) @binding(0) var<uniform> u: U;
struct S { @location(0) a: vec2<f32>, @location(1) b: vec2<f32>, @location(2) rrs: vec4<f32>, @location(3) color: vec4<f32> };
struct O { @builtin(position) pos: vec4<f32>, @location(0) p: vec2<f32>, @location(1) a: vec2<f32>, @location(2) b: vec2<f32>, @location(3) rrs: vec4<f32>, @location(4) color: vec4<f32> };
@vertex fn vs_main(@builtin(vertex_index) vi: u32, s: S) -> O {
  let reach = s.rrs.x + s.rrs.z * 1.6 + 1.5;
  let d = s.b - s.a;
  let len = length(d);
  var dir = vec2<f32>(1.0, 0.0);
  if (len > 1e-4) { dir = d / len; }
  let nrm = vec2<f32>(-dir.y, dir.x);
  let corner = array<vec2<f32>, 6>(vec2(-1.0,-1.0), vec2(1.0,-1.0), vec2(1.0,1.0), vec2(-1.0,-1.0), vec2(1.0,1.0), vec2(-1.0,1.0))[vi];
  let along = select(s.a - dir * reach, s.b + dir * reach, corner.x > 0.0);
  let p = along + nrm * reach * corner.y;
  var o: O;
  o.pos = vec4<f32>(p.x / u.size.x * 2.0 - 1.0, 1.0 - p.y / u.size.y * 2.0, 0.0, 1.0);
  o.p = p; o.a = s.a; o.b = s.b; o.rrs = s.rrs; o.color = s.color;
  return o;
}
@fragment fn fs_main(i: O) -> @location(0) vec4<f32> {
  let ab = i.b - i.a;
  let h = clamp(dot(i.p - i.a, ab) / max(dot(ab, ab), 1e-6), 0.0, 1.0);
  let d = length(i.p - i.a - ab * h) - i.rrs.x;
  let s = max(i.rrs.z, 0.75);
  let k = max(d, 0.0) / s;
  return i.color * exp(-4.0 * k * k);
}
"#;

/// Absorbance is stored at this fraction (so up to 4, a near-black, fits the sheet's 0..1).
pub const SCALE: f32 = 0.25;

pub struct Wash {
    pipeline: toy_kit::later::Later<wgpu::RenderPipeline>,
    bind: wgpu::BindGroup,
    uniform: wgpu::Buffer,
    pub shapes: Vec<Shape>,
    buffer: Option<(wgpu::Buffer, usize)>,
}

impl Wash {
    pub fn new(gpu: &Gpu) -> Wash {
        let dev = &gpu.device;
        let uniform = dev.create_buffer(&wgpu::BufferDescriptor {
            label: Some("wash u"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("wash"),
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
            label: Some("wash"),
            layout: &bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            }],
        });
        let layout = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("wash"),
            bind_group_layouts: &[Some(&bgl)],
            immediate_size: 0,
        });
        // the pipeline is made on a thread of its own (toy_kit::later), as the kit's backdrops are
        let g = gpu.clone();
        let pipeline = toy_kit::later::Later::new(move || {
            let shader = g.shader("wash", WGSL);
            let attrs = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x4, 3 => Float32x4];
            let most = wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::One,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Max,
            };
            g.device
                .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                    label: Some("wash"),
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
                            format: g.format,
                            blend: Some(wgpu::BlendState {
                                color: most,
                                alpha: most,
                            }),
                            write_mask: wgpu::ColorWrites::ALL,
                        })],
                        compilation_options: Default::default(),
                    }),
                    multiview_mask: None,
                    cache: None,
                })
        });
        Wash {
            pipeline,
            bind,
            uniform,
            shapes: Vec::new(),
            buffer: None,
        }
    }

    /// Whether its pipeline is made (for the toy's `warm`).
    pub fn ready(&mut self) -> bool {
        self.pipeline.ready()
    }

    /// A stroke of pigment from `a` to `b` (px), half-width `r`, its edge `soft` px, of absorbance `ab`
    /// (red, green, blue: how much of each the pigment takes away; 0 none, 4 near black).
    pub fn line(&mut self, a: [f32; 2], b: [f32; 2], r: f32, soft: f32, ab: [f32; 3]) {
        if !(a[0].is_finite() && a[1].is_finite() && b[0].is_finite() && b[1].is_finite()) {
            return;
        }
        let c = [ab[0] * SCALE, ab[1] * SCALE, ab[2] * SCALE];
        self.shapes.push(Shape {
            a,
            b,
            r: r.max(0.3),
            ring: 0.0,
            soft,
            _pad: 0.0,
            color: [c[0], c[1], c[2], c[0].max(c[1]).max(c[2])],
        });
    }

    pub fn disc(&mut self, c: [f32; 2], r: f32, soft: f32, ab: [f32; 3]) {
        self.line(c, c, r, soft, ab);
    }

    /// Lays the washes into `view` (cleared first) and forgets them.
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
        let n = self.shapes.len();
        // one buffer kept and rewritten while the washes fit it (grown, not made anew, each drawing)
        if n > 0 && self.buffer.as_ref().is_none_or(|(_, cap)| *cap < n) {
            let cap = n.next_power_of_two().max(1024);
            let mut init = self.shapes.clone();
            init.resize(cap, Shape::zeroed_shape());
            let b = gpu
                .device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("washes"),
                    contents: bytemuck::cast_slice(&init),
                    usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                });
            self.buffer = Some((b, cap));
        } else if let Some((b, _)) = &self.buffer {
            if n > 0 {
                gpu.queue
                    .write_buffer(b, 0, bytemuck::cast_slice(&self.shapes));
            }
        }
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("wash"),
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
            if let (Some((b, _)), true) = (&self.buffer, n > 0) {
                pass.set_pipeline(self.pipeline.wait());
                pass.set_bind_group(0, &self.bind, &[]);
                pass.set_vertex_buffer(0, b.slice(..));
                pass.draw(0..6, 0..n as u32);
            }
        }
        self.shapes.clear();
    }
}

trait Zeroed {
    fn zeroed_shape() -> Shape;
}

impl Zeroed for Shape {
    fn zeroed_shape() -> Shape {
        bytemuck::Zeroable::zeroed()
    }
}
