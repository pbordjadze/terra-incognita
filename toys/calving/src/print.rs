//! The release print, projected: the exposed frame (`film`) shown every display frame through a projector's
//! gate, which weaves a little frame to frame, the lamp's flicker, the black-and-white stock's grain (new
//! each film frame, not each display frame), and the lens falling off toward the corners.

use toy_kit::Gpu;

const WGSL: &str = r#"
struct U { size: vec2<f32>, off: vec2<f32>, frame: f32, flicker: f32, pt: f32, soft: f32 };
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var t: texture_2d<f32>;
@group(0) @binding(2) var s: sampler;
@vertex fn vs_main(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
  let x = f32((i << 1u) & 2u);
  let y = f32(i & 2u);
  return vec4<f32>(x * 2.0 - 1.0, 1.0 - y * 2.0, 0.0, 1.0);
}
fn h(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2<f32>(12.9898, 78.233))) * 43758.5453); }
@fragment fn fs_main(@builtin(position) fc: vec4<f32>) -> @location(0) vec4<f32> {
  let uv = (fc.xy - u.off) / u.size;
  var c = textureSampleLevel(t, s, uv, 0.0).rgb;
  // grain: clumps about a point across, new each film frame
  let g = h(floor(fc.xy / max(u.pt * 0.9, 1.0)) + vec2<f32>(u.frame * 3.17, u.frame * 1.91)) - 0.5;
  c = c + g * 0.07 * u.soft;
  // the lamp and the lens
  let r = (uv - 0.5) * vec2<f32>(1.0, u.size.y / u.size.x);
  let fall = 1.0 - 0.22 * dot(r, r) * 1.6;
  c = c * u.flicker * fall;
  // past the edge of the frame the gate is dark
  if (uv.x < 0.0 || uv.y < 0.0 || uv.x > 1.0 || uv.y > 1.0) { c = vec3<f32>(0.02); }
  return vec4<f32>(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), 1.0);
}
"#;

pub struct Print {
    pipeline: wgpu::RenderPipeline,
    bgl: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    uniform: wgpu::Buffer,
    bind: Option<wgpu::BindGroup>,
}

impl Print {
    pub fn new(gpu: &Gpu) -> Print {
        let shader = gpu.shader("calving print", WGSL);
        let uniform = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("calving print"),
            size: 32,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bgl = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("calving print"),
                entries: &[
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
                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: true },
                            view_dimension: wgpu::TextureViewDimension::D2,
                            multisampled: false,
                        },
                        count: None,
                    },
                    wgpu::BindGroupLayoutEntry {
                        binding: 2,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                        count: None,
                    },
                ],
            });
        let sampler = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let pipeline = gpu.fullscreen_pipeline("calving print", &shader, &[&bgl], None);
        Print {
            pipeline,
            bgl,
            sampler,
            uniform,
            bind: None,
        }
    }

    /// The film's frame changed (a new layer): bind it.
    pub fn bind(&mut self, gpu: &Gpu, view: &wgpu::TextureView) {
        self.bind = Some(gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("calving print"),
            layout: &self.bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.uniform.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        }));
    }

    /// Projects the frame onto `out`: `u` is size (2), weave (2), frame, flicker, px a point, grain (0..1).
    pub fn render(
        &self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        out: &wgpu::TextureView,
        u: [f32; 8],
    ) {
        let Some(bind) = self.bind.as_ref() else {
            return;
        };
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::cast_slice(&u));
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("calving print"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: out,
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
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, bind, &[]);
        pass.draw(0..3, 0..1);
    }
}
