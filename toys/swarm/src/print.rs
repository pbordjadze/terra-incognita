//! A full-screen pass of the toy's own that reads several sheets at once (the kit's backdrop reads one):
//! the ground's wax and ink to print the background painting, and that painting with the figures' wax and
//! ink to expose the frame. Its pipeline is made on a thread of its own (`Later`), as the kit's are.
//!
//! The WGSL body defines `fn backdrop(px: vec2<f32>) -> vec4<f32>` and reads `t0`, `t1`, … through `samp`;
//! `u` is the same uniform as the kit's backdrop (size, time, and eight free numbers in `p0`, `p1`).

use toy_kit::later::Later;
use toy_kit::Gpu;

const PRELUDE: &str = r#"
struct U { size: vec2<f32>, time: f32, _s: f32, _c: vec2<f32>, _q: vec2<f32>, p0: vec4<f32>, p1: vec4<f32> };
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var samp: sampler;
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
  return backdrop(i.uv * u.size);
}
"#;

pub struct Print {
    pipeline: Later<wgpu::RenderPipeline>,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    uniform: wgpu::Buffer,
    bind: Option<wgpu::BindGroup>,
    textures: usize,
}

impl Print {
    pub fn new(gpu: &Gpu, label: &str, body: &str, textures: usize) -> Print {
        let mut head = String::new();
        for k in 0..textures {
            head.push_str(&format!(
                "@group(0) @binding({}) var t{k}: texture_2d<f32>;\n",
                k + 2
            ));
        }
        let src = format!("{head}{PRELUDE}\n{body}");
        let uniform = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(label),
            size: 80,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut entries = vec![
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                count: None,
            },
        ];
        for k in 0..textures {
            entries.push(wgpu::BindGroupLayoutEntry {
                binding: (k + 2) as u32,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            });
        }
        let layout = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some(label),
                entries: &entries,
            });
        let sampler = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some(label),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let pipeline = {
            let (gpu, label, layout) = (gpu.clone(), label.to_string(), layout.clone());
            Later::new(move || {
                let shader = gpu.shader(&label, &src);
                gpu.fullscreen_pipeline(&label, &shader, &[&layout], None)
            })
        };
        Print {
            pipeline,
            layout,
            sampler,
            uniform,
            bind: None,
            textures,
        }
    }

    pub fn ready(&mut self) -> bool {
        self.pipeline.ready()
    }

    /// The sheets it reads, in order (again after every resize, when they are made anew).
    pub fn bind(&mut self, gpu: &Gpu, views: &[&wgpu::TextureView]) {
        let mut entries = vec![
            wgpu::BindGroupEntry {
                binding: 0,
                resource: self.uniform.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(&self.sampler),
            },
        ];
        for (k, v) in views.iter().take(self.textures).enumerate() {
            entries.push(wgpu::BindGroupEntry {
                binding: (k + 2) as u32,
                resource: wgpu::BindingResource::TextureView(v),
            });
        }
        self.bind = Some(gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("swarm print"),
            layout: &self.layout,
            entries: &entries,
        }));
    }

    pub fn render(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        size: [u32; 2],
        time: f32,
        p: [f32; 8],
    ) {
        let Some(bind) = self.bind.as_ref() else {
            return;
        };
        let mut data = [0f32; 20];
        data[0] = size[0] as f32;
        data[1] = size[1] as f32;
        data[2] = time;
        data[8..16].copy_from_slice(&p);
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::cast_slice(&data));
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("swarm print"),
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
        pass.set_bind_group(0, bind, &[]);
        pass.draw(0..3, 0..1);
    }
}
