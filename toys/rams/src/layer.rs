//! Laying one painted sheet over another, as a film's cels and backgrounds were composited: a held painting
//! with clear paper around it (the bench, its cliffs and its scree) put down over the valley and what
//! passes below it (clouds, the eagle), before the rams are painted on top.

use toy_kit::Gpu;

const WGSL: &str = r#"
@group(0) @binding(0) var tex: texture_2d<f32>;
@group(0) @binding(1) var samp: sampler;
struct O { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs_main(@builtin(vertex_index) vi: u32) -> O {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: O;
  o.pos = vec4<f32>(p, 0.0, 1.0);
  o.uv = vec2<f32>(p.x * 0.5 + 0.5, 0.5 - p.y * 0.5);
  return o;
}
@fragment fn fs_main(i: O) -> @location(0) vec4<f32> {
  // premultiplied already (the brushes lay paint that way)
  return textureSample(tex, samp, i.uv);
}
"#;

pub struct Layer {
    pipeline: wgpu::RenderPipeline,
    bgl: wgpu::BindGroupLayout,
    samp: wgpu::Sampler,
    bind: Option<wgpu::BindGroup>,
}

impl Layer {
    pub fn new(gpu: &Gpu) -> Layer {
        let dev = &gpu.device;
        let bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("rams layer"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let samp = dev.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("rams layer"),
            ..Default::default()
        });
        let shader = gpu.shader("rams layer", WGSL);
        let pipeline = gpu.fullscreen_pipeline("rams layer", &shader, &[&bgl], Some(Gpu::over()));
        Layer {
            pipeline,
            bgl,
            samp,
            bind: None,
        }
    }

    /// The painting this lays down (again after a resize makes it new).
    pub fn set(&mut self, gpu: &Gpu, view: &wgpu::TextureView) {
        self.bind = Some(gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("rams layer"),
            layout: &self.bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.samp),
                },
            ],
        }));
    }

    /// Lays it over what `target` holds.
    pub fn lay(&self, enc: &mut wgpu::CommandEncoder, target: &wgpu::TextureView) {
        let Some(bind) = &self.bind else { return };
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("rams layer"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target,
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
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, bind, &[]);
        pass.draw(0..3, 0..1);
    }
}
