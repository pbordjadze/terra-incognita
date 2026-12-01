//! A full-screen backdrop: a take's own fragment shader over the whole target, given the screen, the
//! time, a camera (world point at the centre, pixels a world unit) and eight free parameters. The
//! take writes `fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32>` (premultiplied colour);
//! `u` is in scope.
//!
//! Lifted from pbordjadze/busquets (`crates/kit/src/backdrop.rs`, Nov 3, 2026), where it was written on
//! toy-kit 6bf0613; same author, MIT. busquets' takes call them takes; here a take is any `Toy`.

use crate::Gpu;

pub const PRELUDE: &str = r#"
struct U { size: vec2<f32>, time: f32, scale: f32, center: vec2<f32>, _q: vec2<f32>, p0: vec4<f32>, p1: vec4<f32> };
@group(0) @binding(0) var<uniform> u: U;
struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs_main(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO; o.pos = vec4<f32>(p, 0.0, 1.0); o.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5); return o;
}
fn hash2(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn noise2(p: vec2<f32>) -> f32 {
  let i = floor(p); let f = fract(p); let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash2(i), hash2(i + vec2(1.0, 0.0)), w.x), mix(hash2(i + vec2(0.0, 1.0)), hash2(i + vec2(1.0, 1.0)), w.x), w.y);
}
@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let px = i.uv * u.size;
  let world = u.center + (px - u.size * 0.5) / u.scale;
  return backdrop(px, world);
}
"#;

#[derive(Clone, Copy, Default)]
pub struct BackdropParams {
    pub time: f32,
    pub scale: f32,
    pub center: [f32; 2],
    pub p: [f32; 8],
}

/// Its pipeline is made on a thread of its own from `new` (`Later`), as a field's is: a toy's `warm` says
/// not done until `ready`, and a draw before then waits for it.
pub struct Backdrop {
    pipeline: crate::later::Later<wgpu::RenderPipeline>,
    bind: wgpu::BindGroup,
    uniform: wgpu::Buffer,
}

impl Backdrop {
    /// `body` defines `fn backdrop(px, world) -> vec4<f32>`.
    pub fn new(gpu: &Gpu, label: &str, body: &str) -> Backdrop {
        Backdrop::build(gpu, label, body, None)
    }

    /// As `new`, with one picture the body reads as `tex` through `samp` (linear, clamped): a map, a
    /// plate, a photograph under the scene.
    pub fn textured(gpu: &Gpu, label: &str, body: &str, tex: &wgpu::TextureView) -> Backdrop {
        let head = "@group(0) @binding(1) var tex: texture_2d<f32>;\n@group(0) @binding(2) var samp: sampler;\n";
        Backdrop::build(gpu, label, &format!("{head}{body}"), Some(tex))
    }

    fn build(gpu: &Gpu, label: &str, body: &str, tex: Option<&wgpu::TextureView>) -> Backdrop {
        let src = format!("{body}\n{PRELUDE}");
        let uniform = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(label),
            size: 80,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut layout = vec![wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        }];
        let sampler = tex.map(|_| {
            gpu.device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some(label),
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                mipmap_filter: wgpu::MipmapFilterMode::Linear,
                ..Default::default()
            })
        });
        if tex.is_some() {
            layout.push(wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            });
            layout.push(wgpu::BindGroupLayoutEntry {
                binding: 2,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                count: None,
            });
        }
        let bgl = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some(label),
                entries: &layout,
            });
        let mut entries = vec![wgpu::BindGroupEntry {
            binding: 0,
            resource: uniform.as_entire_binding(),
        }];
        if let (Some(view), Some(samp)) = (tex, sampler.as_ref()) {
            entries.push(wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(view),
            });
            entries.push(wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::Sampler(samp),
            });
        }
        let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some(label),
            layout: &bgl,
            entries: &entries,
        });
        let pipeline = {
            let (gpu, label, bgl) = (gpu.clone(), label.to_string(), bgl.clone());
            crate::later::Later::new(move || {
                let shader = gpu.shader(&label, &src);
                gpu.fullscreen_pipeline(&label, &shader, &[&bgl], None)
            })
        };
        Backdrop {
            pipeline,
            bind,
            uniform,
        }
    }

    /// Whether its pipeline is made (for the toy's `warm`).
    pub fn ready(&mut self) -> bool {
        self.pipeline.ready()
    }

    pub fn render(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        size: [u32; 2],
        p: &BackdropParams,
    ) {
        let data: [f32; 20] = [
            size[0] as f32,
            size[1] as f32,
            p.time,
            p.scale,
            p.center[0],
            p.center[1],
            0.0,
            0.0,
            p.p[0],
            p.p[1],
            p.p[2],
            p.p[3],
            p.p[4],
            p.p[5],
            p.p[6],
            p.p[7],
            0.0,
            0.0,
            0.0,
            0.0,
        ];
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::cast_slice(&data));
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("backdrop"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(self.pipeline.wait());
        pass.set_bind_group(0, &self.bind, &[]);
        pass.draw(0..3, 0..1);
    }
}
