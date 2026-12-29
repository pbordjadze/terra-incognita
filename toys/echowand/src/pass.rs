//! A full-screen pass of the toy's own, as the kit's backdrop is, but with a uniform block of any size
//! (the notes in flight, the boatman's pose) and, if given, one picture to read (the set's built flats).
//! The body defines `struct U` (its first field `size: vec2<f32>`, the target in pixels), binds it as
//! `u`, and writes `fn shade(px: vec2<f32>) -> vec4<f32>`; with a picture, `tex` and `samp` are in scope.
//! Its pipeline is made on a thread of its own (`Later`), as the kit's are.

use toy_kit::later::Later;
use toy_kit::Gpu;

const PRELUDE: &str = r#"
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
  return shade(i.uv * u.size);
}
"#;

pub struct Pass {
    pipeline: Later<wgpu::RenderPipeline>,
    bind: wgpu::BindGroup,
    uniform: wgpu::Buffer,
    bytes: u64,
}

impl Pass {
    pub fn new(
        gpu: &Gpu,
        label: &str,
        body: &str,
        floats: usize,
        tex: Option<&wgpu::TextureView>,
    ) -> Pass {
        let head = if tex.is_some() {
            "@group(0) @binding(1) var tex: texture_2d<f32>;\n@group(0) @binding(2) var samp: sampler;\n"
        } else {
            ""
        };
        let src = format!("{head}{body}\n{PRELUDE}");
        let bytes = (floats * 4).next_multiple_of(16) as u64;
        let uniform = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some(label),
            size: bytes,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let frag = wgpu::ShaderStages::FRAGMENT;
        let mut layout = vec![wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: frag,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        }];
        let sampler = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some(label),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        if tex.is_some() {
            layout.push(wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: frag,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            });
            layout.push(wgpu::BindGroupLayoutEntry {
                binding: 2,
                visibility: frag,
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
        if let Some(view) = tex {
            entries.push(wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(view),
            });
            entries.push(wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::Sampler(&sampler),
            });
        }
        let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some(label),
            layout: &bgl,
            entries: &entries,
        });
        let pipeline = {
            let (gpu, label) = (gpu.clone(), label.to_string());
            Later::new(move || {
                let shader = gpu.shader(&label, &src);
                gpu.fullscreen_pipeline(&label, &shader, &[&bgl], None)
            })
        };
        Pass {
            pipeline,
            bind,
            uniform,
            bytes,
        }
    }

    pub fn ready(&mut self) -> bool {
        self.pipeline.ready()
    }

    /// Draws into `view` with the uniform block `data` (padded to its size with zeros).
    pub fn render(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        data: &[f32],
    ) {
        let n = (self.bytes / 4) as usize;
        let mut block = [0.0f32; 256];
        let m = data.len().min(n).min(block.len());
        block[..m].copy_from_slice(&data[..m]);
        gpu.queue.write_buffer(
            &self.uniform,
            0,
            bytemuck::cast_slice(&block[..n.min(block.len())]),
        );
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("echowand pass"),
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
