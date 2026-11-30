//! The sheets the crossers' pens draw on: one for each crossing. When the lights next stop the cars, a
//! fresh sheet goes under the pens and the last crossing's drawing fades from over it (a plotter would
//! take the sheet off its drum; drawn so here).

use toy_kit::layer::Layer;
use toy_kit::Gpu;
use wgpu::util::DeviceExt;

/// How long the last sheet takes to go (s).
pub const FADE_S: f32 = 3.0;

const WGSL: &str = r#"
@group(0) @binding(0) var t: texture_2d<f32>;
@group(0) @binding(1) var s: sampler;
@group(0) @binding(2) var<uniform> a: vec4<f32>;
struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs_main(@builtin(vertex_index) vi: u32) -> VO {
  let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0))[vi];
  var o: VO; o.pos = vec4<f32>(p, 0.0, 1.0); o.uv = vec2<f32>((p.x + 1.0) * 0.5, (1.0 - p.y) * 0.5); return o;
}
@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> { return textureSample(t, s, i.uv) * a.x; }
"#;

pub struct Sheets {
    pub layers: [Layer; 2],
    /// the sheet the pens draw on now
    pub now: usize,
    /// when the other began to fade (the toy's seconds)
    pub since: f32,
    pipeline: wgpu::RenderPipeline,
    binds: Vec<wgpu::BindGroup>,
    alphas: Vec<wgpu::Buffer>,
    /// whether a sheet is to be emptied before it is drawn on
    pub fresh: [bool; 2],
}

impl Sheets {
    pub fn new(gpu: &Gpu, size: [u32; 2]) -> Sheets {
        let layers = [Layer::new(gpu, size), Layer::new(gpu, size)];
        let bgl = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("sheet"),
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
                    wgpu::BindGroupLayoutEntry {
                        binding: 2,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                        count: None,
                    },
                ],
            });
        let sampler = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });
        let mut binds = Vec::new();
        let mut alphas = Vec::new();
        for l in &layers {
            let a = gpu
                .device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("sheet alpha"),
                    contents: bytemuck::cast_slice(&[1.0f32, 0.0, 0.0, 0.0]),
                    usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                });
            binds.push(gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("sheet"),
                layout: &bgl,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&l.view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&sampler),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: a.as_entire_binding(),
                    },
                ],
            }));
            alphas.push(a);
        }
        let shader = gpu.shader("sheet", WGSL);
        let pipeline = gpu.fullscreen_pipeline("sheet", &shader, &[&bgl], Some(Gpu::over()));
        Sheets {
            layers,
            now: 0,
            since: -100.0,
            pipeline,
            binds,
            alphas,
            fresh: [true, true],
        }
    }

    /// A fresh sheet under the pens; the last begins to fade.
    pub fn renew(&mut self, t: f32) {
        self.now = 1 - self.now;
        self.since = t;
        self.fresh[self.now] = true;
    }

    /// Empties the sheet drawn on now, if it is to be.
    pub fn prepare(&mut self, enc: &mut wgpu::CommandEncoder) {
        for i in 0..2 {
            if self.fresh[i] && (i == self.now || self.since < -50.0) {
                self.layers[i].clear(enc);
                self.fresh[i] = false;
            }
        }
    }

    /// Lays the sheets over `target`: the last, fading, then the one drawn on now.
    pub fn composite(
        &self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        t: f32,
    ) {
        let old = 1 - self.now;
        let fade = (1.0 - (t - self.since) / FADE_S).clamp(0.0, 1.0).powi(2);
        gpu.queue.write_buffer(
            &self.alphas[old],
            0,
            bytemuck::cast_slice(&[fade, 0.0, 0.0, 0.0]),
        );
        gpu.queue.write_buffer(
            &self.alphas[self.now],
            0,
            bytemuck::cast_slice(&[1.0f32, 0.0, 0.0, 0.0]),
        );
        let order: &[usize] = if fade > 0.0 {
            &[old, self.now]
        } else {
            &[self.now]
        };
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("sheets"),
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
        for &i in order {
            pass.set_bind_group(0, &self.binds[i], &[]);
            pass.draw(0..3, 0..1);
        }
    }
}
