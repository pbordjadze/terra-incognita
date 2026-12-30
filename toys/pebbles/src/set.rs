//! The set: the table's grit (`GROUND`), then every stone on it as a small solid (an ellipsoid of its own size, turn and grey, with
//! its own grain), lit by the lamp over the table, into a picture that keeps for each pixel how bright
//! the surface is there and how high it stands (`Rg16Float`, two channels and no more, half the memory of
//! four: r its light, g its height in px). The print (`print.wgsl`) finds the shadows from the
//! heights and lays the melt water at its level; the camera (`camera.wgsl`) is the film.
//!
//! The camera hangs over the table, so a stone higher up is a little larger and further from the middle,
//! as an overhead lens sees it; and it leans a little off the vertical (`lamp.w`, the tilt), so what
//! stands higher shows a little further up the picture: a tall mound's top is lifted off its foot.

use bytemuck::{Pod, Zeroable};
use toy_kit::later::Later;
use toy_kit::Gpu;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug, Default)]
pub struct Solid {
    /// centre on the table (px) and the height of its foot (px)
    pub at: [f32; 3],
    pub turn: f32,
    /// its three radii (px): across, along, up
    pub radii: [f32; 3],
    pub grey: f32,
    pub seed: f32,
    /// how wet it shines (0 dry .. 1)
    pub gloss: f32,
    pub _p: [f32; 2],
}

const WGSL: &str = r#"
struct U { size: vec2<f32>, lens: f32, un: f32, lamp: vec4<f32> };
@group(0) @binding(0) var<uniform> u: U;
struct I { @location(0) at: vec4<f32>, @location(1) radii: vec4<f32>, @location(2) more: vec4<f32> };
struct O { @builtin(position) pos: vec4<f32>, @location(0) q: vec2<f32>, @location(1) at: vec4<f32>, @location(2) radii: vec4<f32>, @location(3) more: vec4<f32> };
fn hash2(p: vec2<f32>) -> f32 {
  var p3 = fract(vec3<f32>(p.x, p.y, p.x) * 0.1031);
  p3 = p3 + dot(p3, p3.yzx + 33.33);
  return fract((p3.x + p3.y) * p3.z);
}
fn noise2(p: vec2<f32>) -> f32 {
  let i = floor(p); let f = fract(p); let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash2(i), hash2(i + vec2(1.0, 0.0)), w.x), mix(hash2(i + vec2(0.0, 1.0)), hash2(i + vec2(1.0, 1.0)), w.x), w.y);
}
@vertex fn vs_main(@builtin(vertex_index) vi: u32, s: I) -> O {
  let corner = array<vec2<f32>, 6>(vec2(-1.0,-1.0), vec2(1.0,-1.0), vec2(1.0,1.0), vec2(-1.0,-1.0), vec2(1.0,1.0), vec2(-1.0,1.0))[vi];
  let q = corner * 1.08;
  let c = cos(s.at.w); let sn = sin(s.at.w);
  let l = vec2<f32>(q.x * s.radii.x, q.y * s.radii.y);
  var p = s.at.xy + vec2<f32>(c * l.x - sn * l.y, sn * l.x + c * l.y);
  // the overhead lens: what stands higher is nearer the camera
  let top = s.at.z + s.radii.z;
  let mid = u.size * 0.5;
  p = mid + (p - mid) * (u.lens / max(u.lens - top, 1.0));
  p.y = p.y - top * u.lamp.w;
  var o: O;
  o.pos = vec4<f32>(p.x / u.size.x * 2.0 - 1.0, 1.0 - p.y / u.size.y * 2.0, 0.5, 1.0);
  o.q = q; o.at = s.at; o.radii = s.radii; o.more = s.more;
  return o;
}
struct F { @location(0) c: vec4<f32>, @builtin(frag_depth) depth: f32 };
@fragment fn fs_main(i: O) -> F {
  let r2 = dot(i.q, i.q);
  if (r2 > 1.0) { discard; }
  let zz = sqrt(1.0 - r2);
  let h = i.at.z + i.radii.z * zz;
  // the surface's normal, turned back onto the table
  var n = normalize(vec3<f32>(i.q.x / i.radii.x, i.q.y / i.radii.y, zz / max(i.radii.z, 0.01)));
  let c = cos(i.at.w); let sn = sin(i.at.w);
  n = vec3<f32>(c * n.x - sn * n.y, sn * n.x + c * n.y, n.z);
  let lamp = normalize(u.lamp.xyz);
  let diff = max(dot(n, lamp), 0.0);
  let refl = reflect(-lamp, n);
  let spec = pow(max(refl.z, 0.0), 28.0);
  // the stone's own grain: speckle, a vein now and then, pits in the dark lavas
  let seed = i.more.x;
  let g = i.q * 3.1 + vec2<f32>(seed * 0.37, seed * 0.11);
  let speck = noise2(g * 2.7) * 0.6 + noise2(g * 6.3) * 0.4;
  let vein = smoothstep(0.05, 0.0, abs(noise2(g * 0.7 + vec2<f32>(seed, 0.0)) - 0.5)) * step(0.9, fract(seed * 0.61));
  var grey = i.radii.w * (0.85 + 0.3 * speck) + vein * 0.15;
  let pit = step(0.86, noise2(g * 9.0)) * step(i.radii.w, 0.35);
  grey = grey * (1.0 - 0.6 * pit);
  let gloss = i.more.y;
  // the lamp is near: what stands higher is lit a little more
  let near = 1.0 + 0.5 * h / (u.lens * 0.05);
  let lum = (grey * (0.3 + 0.18 * n.z + 0.85 * diff) + spec * (0.1 + 0.75 * gloss)) * near;
  var o: F;
  o.c = vec4<f32>(lum, h, 0.0, 1.0);
  o.depth = clamp(1.0 - (h + 2.0) / 8192.0, 0.0, 1.0);
  return o;
}
"#;

/// The table under the stones: grey volcanic grit, low and high by a little (so the melt fills its hollows
/// first), drawn into the set's picture before the stones with its own heights.
const GROUND: &str = r#"
struct U { size: vec2<f32>, lens: f32, un: f32, lamp: vec4<f32> };
@group(0) @binding(0) var<uniform> u: U;
struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs_main(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO; o.pos = vec4<f32>(p, 0.0, 1.0); o.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5); return o;
}
fn hq(p: vec2<f32>) -> f32 {
  var p3 = fract(vec3<f32>(p.x, p.y, p.x) * 0.1031);
  p3 = p3 + dot(p3, p3.yzx + 33.33);
  return fract((p3.x + p3.y) * p3.z);
}
fn nq(p: vec2<f32>) -> f32 {
  let i = floor(p); let f = fract(p); let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(hq(i), hq(i + vec2(1.0, 0.0)), w.x), mix(hq(i + vec2(0.0, 1.0)), hq(i + vec2(1.0, 1.0)), w.x), w.y);
}
struct F { @location(0) c: vec4<f32>, @builtin(frag_depth) depth: f32 };
@fragment fn fs_main(i: VO) -> F {
  let un = max(u.un, 1.0);
  let p = i.uv * u.size / un;
  let n = nq(p * 0.09) * 0.6 + nq(p * 0.23 + vec2<f32>(7.0, 3.0)) * 0.3 + nq(p * 0.7) * 0.1;
  let h = (n - 0.62) * 1.9 * un;
  // grit: fine and coarse grains of scoria, a dark grain here and there, a pale one
  let fine = nq(p * 2.2) * 0.6 + nq(p * 4.7) * 0.4;
  let coarse = nq(p * 0.9 + vec2<f32>(3.0, 9.0));
  var l = 0.56 + 0.1 * (fine - 0.5) + 0.12 * (coarse - 0.5);
  let speck = nq(p * 3.1 + vec2<f32>(5.0, 1.0));
  l = l - 0.1 * smoothstep(0.75, 0.92, speck) + 0.07 * smoothstep(0.25, 0.1, speck);
  // the ash's slow shifts of tone across the table
  l = l + 0.08 * (nq(p * 0.045 + vec2<f32>(11.0, 2.0)) - 0.5);
  var o: F;
  o.c = vec4<f32>(l, h, 0.0, 0.0);
  // the table lies under everything on it
  o.depth = 0.99999;
  return o;
}
"#;

pub struct Set {
    pipeline: Later<wgpu::RenderPipeline>,
    ground: Later<wgpu::RenderPipeline>,
    bind: wgpu::BindGroup,
    uniform: wgpu::Buffer,
    pub texture: wgpu::Texture,
    pub view: wgpu::TextureView,
    depth: wgpu::TextureView,
    pub size: [u32; 2],
    /// the instance buffer, grown when a frame needs more
    buf: Option<(wgpu::Buffer, usize)>,
}

pub const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rg16Float;

fn target(gpu: &Gpu, size: [u32; 2], format: wgpu::TextureFormat, label: &str) -> wgpu::Texture {
    gpu.texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: size[0].max(1),
            height: size[1].max(1),
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    })
}

impl Set {
    pub fn new(gpu: &Gpu, size: [u32; 2]) -> Set {
        let dev = &gpu.device;
        let uniform = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("set u"),
            size: 32,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("set"),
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
            label: Some("set"),
            layout: &bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            }],
        });
        let pipeline = {
            let (gpu, bgl) = (gpu.clone(), bgl.clone());
            Later::new(move || make_pipeline(&gpu, &bgl, WGSL, true))
        };
        let ground = {
            let gpu = gpu.clone();
            Later::new(move || make_pipeline(&gpu, &bgl, GROUND, false))
        };
        let texture = target(gpu, size, FORMAT, "set");
        let view = texture.create_view(&Default::default());
        let depth = target(gpu, size, wgpu::TextureFormat::Depth32Float, "set depth")
            .create_view(&Default::default());
        Set {
            pipeline,
            ground,
            bind,
            uniform,
            texture,
            view,
            depth,
            size,
            buf: None,
        }
    }

    pub fn ready(&mut self) -> bool {
        self.pipeline.ready() & self.ground.ready()
    }

    /// Lays the solids on the table and photographs them into the set's picture (`lamp.w`: the camera's
    /// tilt, how far up the picture a height shows).
    #[allow(clippy::too_many_arguments)] // the table, its stones, its lamp, its lens and a stone's size
    pub fn render(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        solids: &[Solid],
        lamp: [f32; 4],
        lens: f32,
        un: f32,
    ) {
        let u: [f32; 8] = [
            self.size[0] as f32,
            self.size[1] as f32,
            lens,
            un,
            lamp[0],
            lamp[1],
            lamp[2],
            lamp[3],
        ];
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::cast_slice(&u));
        let need = solids.len().max(1);
        if self.buf.as_ref().is_none_or(|b| b.1 < need) {
            let cap = need.next_power_of_two().max(256);
            let b = gpu.buffer(&wgpu::BufferDescriptor {
                label: Some("solids"),
                size: (cap * std::mem::size_of::<Solid>()) as u64,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            self.buf = Some((b, cap));
        }
        let Some((buf, _)) = &self.buf else { return };
        if !solids.is_empty() {
            gpu.queue.write_buffer(buf, 0, bytemuck::cast_slice(solids));
        }
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("set"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &self.view,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &self.depth,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_bind_group(0, &self.bind, &[]);
        pass.set_pipeline(self.ground.wait());
        pass.draw(0..3, 0..1);
        if solids.is_empty() {
            return;
        }
        pass.set_pipeline(self.pipeline.wait());
        pass.set_vertex_buffer(0, buf.slice(..));
        pass.draw(0..6, 0..solids.len() as u32);
    }
}

fn make_pipeline(
    gpu: &Gpu,
    bgl: &wgpu::BindGroupLayout,
    src: &str,
    instanced: bool,
) -> wgpu::RenderPipeline {
    let dev = &gpu.device;
    let shader = gpu.shader(
        if instanced {
            "pebbles set"
        } else {
            "pebbles ground"
        },
        src,
    );
    let layout = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("set"),
        bind_group_layouts: &[Some(bgl)],
        immediate_size: 0,
    });
    let attrs = wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4];
    let solid_layout = [Some(wgpu::VertexBufferLayout {
        array_stride: std::mem::size_of::<Solid>() as u64,
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: &attrs,
    })];
    dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("set"),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs_main"),
            buffers: if instanced { &solid_layout } else { &[] },
            compilation_options: Default::default(),
        },
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: Some(wgpu::DepthStencilState {
            format: wgpu::TextureFormat::Depth32Float,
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
                format: FORMAT,
                blend: None,
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: Default::default(),
        }),
        multiview_mask: None,
        cache: None,
    })
}
