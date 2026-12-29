//! The plasticine: every figure and the set are pieces of modelling clay, each one a rolled sausage or a
//! pressed ball (`Piece`: a tapered capsule seen from the camera, domed toward the lens). The table is
//! photographed one exposure at a time; this pass makes, for each exposure, what the camera sees of the clay:
//! how near each point is, which way its surface faces and which clay it is (`Clay::render` into `gbuf`).
//! The lamp and the film are `light.wgsl` and `camera.wgsl`.
//!
//! Pieces meet as pressed clay does: a nearer surface hides a farther one point by point (a depth test on
//! the domes, not on whole pieces), so a head pressed into a body leaves a crease. Every piece carries the
//! animator's fingerprints and thumb dents (its `seed`); a piece the hand moved for this exposure was
//! touched, so its marks are new (`seed` changes), and one left alone keeps them.

use bytemuck::{Pod, Zeroable};
use toy_kit::Gpu;
use wgpu::util::DeviceExt;

/// One piece of clay, in the G-buffer's pixels.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug, Default)]
pub struct Piece {
    /// the ends of its spine (px) and its radius at each (px)
    pub a: [f32; 2],
    pub b: [f32; 2],
    pub ra: f32,
    pub rb: f32,
    /// how far its back sits from the lens (0 near, 1 far)
    pub depth: f32,
    /// how deep its dome stands toward the lens, as a share of its radius
    pub thick: f32,
    /// which clay (`light.wgsl`'s palette)
    pub mat: f32,
    /// its fingerprints and dents
    pub seed: f32,
    /// its profile: 0.5 a round ball, toward 0.1 a piece pressed flat
    pub flat: f32,
    /// 1: feather lines scored along it with a modelling tool
    pub score: f32,
    /// which way its face leans off the lens, on the screen (x right, y down): the floor faces up
    /// (`[0, -1.5]`), the breast shield the way the bird faces
    pub bias: [f32; 2],
    pub _pad: [f32; 2],
}

/// Depth per G-buffer pixel of dome: how far toward the lens a piece's crown stands.
pub const DEPTH_PER_PX: f32 = 0.00045;

pub const GBUF: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const ZBUF: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

const WGSL: &str = r#"
struct U { size: vec2<f32>, dpx: f32, boil: f32 };
@group(0) @binding(0) var<uniform> u: U;
struct S {
  @location(0) ab: vec4<f32>,
  @location(1) r: vec4<f32>,      // ra, rb, depth, thick
  @location(2) m: vec4<f32>,      // mat, seed, flat, score
  @location(3) bias: vec4<f32>,
};
struct O {
  @builtin(position) pos: vec4<f32>,
  @location(0) p: vec2<f32>,
  @location(1) ab: vec4<f32>,
  @location(2) r: vec4<f32>,
  @location(3) m: vec4<f32>,
  @location(4) bias: vec2<f32>,
};
@vertex fn vs_main(@builtin(vertex_index) vi: u32, s: S) -> O {
  let a = s.ab.xy; let b = s.ab.zw;
  let reach = max(s.r.x, s.r.y) * 1.2 + 1.5;
  var d = b - a;
  let len = length(d);
  var dir = vec2<f32>(1.0, 0.0);
  if (len > 1e-4) { dir = d / len; }
  let nrm = vec2<f32>(-dir.y, dir.x);
  let c = array<vec2<f32>, 6>(vec2(-1.0,-1.0), vec2(1.0,-1.0), vec2(1.0,1.0), vec2(-1.0,-1.0), vec2(1.0,1.0), vec2(-1.0,1.0))[vi];
  let along = select(a - dir * reach, b + dir * reach, c.x > 0.0);
  let p = along + nrm * reach * c.y;
  var o: O;
  o.pos = vec4<f32>(p.x / u.size.x * 2.0 - 1.0, 1.0 - p.y / u.size.y * 2.0, 0.5, 1.0);
  o.p = p; o.ab = s.ab; o.r = s.r; o.m = s.m; o.bias = s.bias.xy;
  return o;
}
fn h1(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn n1(p: vec2<f32>) -> f32 {
  let i = floor(p); let f = fract(p); let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(h1(i), h1(i + vec2(1.0, 0.0)), w.x), mix(h1(i + vec2(0.0, 1.0)), h1(i + vec2(1.0, 1.0)), w.x), w.y);
}
struct F { @location(0) g: vec4<f32>, @builtin(frag_depth) z: f32 };
@fragment fn fs_main(i: O) -> F {
  let a = i.ab.xy; let b = i.ab.zw;
  let ab = b - a;
  let l2 = max(dot(ab, ab), 1e-6);
  let h = clamp(dot(i.p - a, ab) / l2, 0.0, 1.0);
  let rad0 = max(mix(i.r.x, i.r.y, h), 0.5);
  // the outline is the clay's, not a compass's: low lumps, modelled afresh each exposure (u.boil)
  let lump = n1(i.p / max(rad0 * 0.8, 3.0) + vec2<f32>(i.m.y * 1.37 + u.boil * 5.31, u.boil * 2.77)) - 0.5;
  let rad = rad0 * (1.0 + 0.22 * lump);
  let off = i.p - (a + ab * h);
  let d = length(off);
  let r = d / rad;
  if (r > 1.0) { discard; }
  let fl = i.m.z;
  let q = max(1.0 - r * r, 1e-4);
  let dome = pow(q, fl);
  // the dome's slope (height per pixel outward), steep at the rim
  let slope = clamp(i.r.w * fl * pow(q, fl - 1.0) * 2.0 * r, 0.0, 6.0);
  var out = vec2<f32>(0.0, 0.0);
  if (d > 1e-4) { out = off / d; }
  // its own frame: along the spine and across it, so the marks ride with the piece
  let len = sqrt(l2);
  var along = vec2<f32>(1.0, 0.0);
  if (len > 1e-3) { along = ab / len; }
  let across = vec2<f32>(-along.y, along.x);
  let lp = vec2<f32>(dot(i.p - a, along), dot(i.p - a, across));
  let sd = i.m.y;
  // a few big thumb dents, and tool scrapes dragged across the piece: they stay where they were pressed
  // until the hand moves the piece again (its seed)
  let sc = max(rad0, 6.0);
  let dent = vec2<f32>(n1(lp / (sc * 1.6) + vec2<f32>(sd * 3.1, sd * 1.7)) - 0.5, n1(lp / (sc * 1.6) + vec2<f32>(sd * 5.3, 9.1)) - 0.5);
  var bump = dent * 1.3;
  for (var k = 0; k < 2; k = k + 1) {
    let o = (h1(vec2<f32>(sd, f32(k) + 3.0)) - 0.5) * rad0 * 1.1;
    let tilt = (h1(vec2<f32>(sd, f32(k) + 7.0)) - 0.5) * 0.6;
    let g = (lp.y - o - lp.x * tilt) / max(rad0 * 0.09, 0.8);
    let cut = exp(-g * g) * select(0.0, 1.0, h1(vec2<f32>(sd, f32(k) + 11.0)) > 0.35);
    bump = bump + vec2<f32>(0.0, -g * cut * 0.9);
  }
  let bw = bump.x * along + bump.y * across;
  var n = normalize(vec3<f32>(out * slope + bw * 0.85, 1.0));
  n = normalize(n + vec3<f32>(i.bias, 0.0));
  // the crown's height in depth, its fingerprints a hair proud of it
  let crown = dome * rad * i.r.w + (dent.x + dent.y) * 0.4;
  let z = clamp(i.r.z - crown * u.dpx, 0.001, 0.999);
  var mat = i.m.x;
  // a female's barred underparts: dark dabs pressed into the buff, in rough rows
  if (abs(mat - 4.0) < 0.5) {
    if (n1(vec2<f32>(lp.x / max(rad0 * 0.32, 2.0), lp.y / max(rad0 * 0.9, 3.0)) + sd) > 0.6) { mat = 3.0; }
  }
  var f: F;
  f.g = vec4<f32>(1.0 - z, n.x * 0.5 + 0.5, n.y * 0.5 + 0.5, (mat + 0.25) / 255.0);
  f.z = z;
  return f;
}
"#;

/// The clay pass and its targets: the G-buffer (height, the surface's facing, the clay) and its depth.
pub struct Clay {
    pipe: wgpu::RenderPipeline,
    bind: wgpu::BindGroup,
    uniform: wgpu::Buffer,
    pub gbuf: wgpu::TextureView,
    zbuf: wgpu::TextureView,
    pub size: [u32; 2],
    pub pieces: Vec<Piece>,
    /// which remodelling this is (the outlines' lumps follow it)
    pub boil: f32,
    most: usize,
}

impl Clay {
    pub fn new(gpu: &Gpu, size: [u32; 2]) -> Clay {
        let dev = &gpu.device;
        let shader = gpu.shader("paradise clay", WGSL);
        let uniform = dev.create_buffer(&wgpu::BufferDescriptor {
            label: Some("clay u"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("clay"),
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
            label: Some("clay"),
            layout: &bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            }],
        });
        let layout = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("clay"),
            bind_group_layouts: &[Some(&bgl)],
            immediate_size: 0,
        });
        let attrs = wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4];
        let pipe = dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("clay"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Piece>() as u64,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &attrs,
                })],
                compilation_options: Default::default(),
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: ZBUF,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: GBUF,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            multiview_mask: None,
            cache: None,
        });
        let (gbuf, zbuf) = targets(gpu, size);
        Clay {
            pipe,
            bind,
            uniform,
            gbuf,
            zbuf,
            size,
            pieces: Vec::with_capacity(1024),
            boil: 0.0,
            most: 0,
        }
    }

    /// The clay as the lens sees it now, into `gbuf`; the pieces are used up.
    pub fn render(&mut self, gpu: &Gpu, enc: &mut wgpu::CommandEncoder) {
        gpu.queue.write_buffer(
            &self.uniform,
            0,
            bytemuck::cast_slice(&[
                self.size[0] as f32,
                self.size[1] as f32,
                DEPTH_PER_PX,
                self.boil,
            ]),
        );
        let (w, h) = (self.size[0] as f32, self.size[1] as f32);
        self.pieces.retain(|p| {
            let r = p.ra.max(p.rb) + 2.0;
            p.a[0].is_finite()
                && p.b[1].is_finite()
                && p.a[0].min(p.b[0]) - r < w
                && p.a[0].max(p.b[0]) + r > 0.0
                && p.a[1].min(p.b[1]) - r < h
                && p.a[1].max(p.b[1]) + r > 0.0
        });
        self.most = self.most.max(self.pieces.len());
        let buf = (!self.pieces.is_empty()).then(|| {
            gpu.device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("clay pieces"),
                    contents: bytemuck::cast_slice(&self.pieces),
                    usage: wgpu::BufferUsages::VERTEX,
                })
        });
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("clay"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.gbuf,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.0,
                            g: 0.5,
                            b: 0.5,
                            a: 0.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.zbuf,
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
            if let Some(b) = &buf {
                pass.set_pipeline(&self.pipe);
                pass.set_bind_group(0, &self.bind, &[]);
                pass.set_vertex_buffer(0, b.slice(..));
                pass.draw(0..6, 0..self.pieces.len() as u32);
            }
        }
        self.pieces.clear();
        // a list once grown far past its use gives the rest back
        if self.pieces.capacity() > 8192 && self.pieces.capacity() > self.most * 4 {
            self.pieces.shrink_to(self.most.max(1024) * 2);
            self.most = 0;
        }
    }
}

fn targets(gpu: &Gpu, size: [u32; 2]) -> (wgpu::TextureView, wgpu::TextureView) {
    let ext = wgpu::Extent3d {
        width: size[0].max(1),
        height: size[1].max(1),
        depth_or_array_layers: 1,
    };
    let g = gpu.texture(&wgpu::TextureDescriptor {
        label: Some("clay gbuf"),
        size: ext,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: GBUF,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
    let z = gpu.texture(&wgpu::TextureDescriptor {
        label: Some("clay zbuf"),
        size: ext,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: ZBUF,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    (
        g.create_view(&Default::default()),
        z.create_view(&Default::default()),
    )
}
