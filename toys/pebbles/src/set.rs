//! The set: every stone on the table as a small solid (an ellipsoid of its own size, turn and grey, with
//! its own grain), lit by the lamp over the table, into a picture that keeps for each pixel how bright
//! the stone is there and how high its surface stands (`Rgba16Float`: r its light, g its height in px, a
//! whether a stone is there). The camera (`camera.wgsl`) reads it: the ground under the stones, their
//! shadows from the heights, the melt water at a level, and the film.
//!
//! The camera hangs over the table, so a stone higher up is a little larger and further from the middle,
//! as an overhead lens sees it.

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
struct U { size: vec2<f32>, lens: f32, _p: f32, lamp: vec4<f32> };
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
  let vein = smoothstep(0.06, 0.0, abs(noise2(g * 0.9 + vec2<f32>(seed, 0.0)) - 0.5)) * step(0.7, fract(seed * 0.61));
  var grey = i.radii.w * (0.82 + 0.36 * speck) + vein * 0.25;
  let pit = step(0.86, noise2(g * 9.0)) * step(i.radii.w, 0.35);
  grey = grey * (1.0 - 0.6 * pit);
  let gloss = i.more.y;
  // the lamp is near: what stands higher is lit a little more
  let near = 1.0 + 0.5 * h / (u.lens * 0.05);
  let lum = (grey * (0.3 + 0.18 * n.z + 0.85 * diff) + spec * (0.1 + 0.75 * gloss)) * near;
  var o: F;
  o.c = vec4<f32>(lum, h, 0.0, 1.0);
  o.depth = clamp(1.0 - h / 8192.0, 0.0, 1.0);
  return o;
}
"#;

pub struct Set {
    pipeline: Later<wgpu::RenderPipeline>,
    bind: wgpu::BindGroup,
    uniform: wgpu::Buffer,
    pub texture: wgpu::Texture,
    pub view: wgpu::TextureView,
    depth: wgpu::TextureView,
    pub size: [u32; 2],
    /// the instance buffer, grown when a frame needs more
    buf: Option<(wgpu::Buffer, usize)>,
}

pub const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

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
            let gpu = gpu.clone();
            Later::new(move || pipeline(&gpu, &bgl))
        };
        let texture = target(gpu, size, FORMAT, "set");
        let view = texture.create_view(&Default::default());
        let depth = target(gpu, size, wgpu::TextureFormat::Depth32Float, "set depth")
            .create_view(&Default::default());
        Set {
            pipeline,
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
        self.pipeline.ready()
    }

    /// Lays the solids on the table and photographs them into the set's picture.
    pub fn render(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        solids: &[Solid],
        lamp: [f32; 3],
        lens: f32,
    ) {
        let u: [f32; 8] = [
            self.size[0] as f32,
            self.size[1] as f32,
            lens,
            0.0,
            lamp[0],
            lamp[1],
            lamp[2],
            0.0,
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
        if solids.is_empty() {
            return;
        }
        pass.set_pipeline(self.pipeline.wait());
        pass.set_bind_group(0, &self.bind, &[]);
        pass.set_vertex_buffer(0, buf.slice(..));
        pass.draw(0..6, 0..solids.len() as u32);
    }
}

fn pipeline(gpu: &Gpu, bgl: &wgpu::BindGroupLayout) -> wgpu::RenderPipeline {
    let dev = &gpu.device;
    let shader = gpu.shader("pebbles set", WGSL);
    let layout = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("set"),
        bind_group_layouts: &[Some(bgl)],
        immediate_size: 0,
    });
    let attrs = wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4];
    dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("set"),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs_main"),
            buffers: &[Some(wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<Solid>() as u64,
                step_mode: wgpu::VertexStepMode::Instance,
                attributes: &attrs,
            })],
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
