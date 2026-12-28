//! The rostrum camera and the chain of mixes. McLaren shot one pastel drawing, changed it between
//! exposures, and joined every state to the next with a mix: state A faded out over the same frames that
//! state B faded in, the film wound back between them (*Norman McLaren on the creative process*, NFB 1991,
//! the notes on *A Phantasy*). Here the two states being mixed are two sheets (`a` the one going, `b` the
//! one coming) and the camera exposes both at once, by the share `mix` of the way through the mix; the
//! card's tooth, the colour stock's grain and the lamps are in `camera.wgsl`.

use toy_kit::later::Later;
use toy_kit::Gpu;

const WGSL: &str = include_str!("camera.wgsl");

/// What the shader is told each frame.
#[derive(Clone, Copy, Default)]
pub struct Shot {
    /// 0..1 through the mix from sheet a to sheet b.
    pub mix: f32,
    /// The exposure's number (the grain), its brightness (the lamps' flicker), pixels a point.
    pub frame: f32,
    pub flicker: f32,
    pub ppp: f32,
    /// 1 for Reduce Motion: no grain moving, no flicker.
    pub still: f32,
}

pub struct Camera {
    pipeline: Later<wgpu::RenderPipeline>,
    bgl: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    uniform: wgpu::Buffer,
    /// One bind group for each order of the two sheets: [a=0,b=1], [a=1,b=0].
    binds: Vec<wgpu::BindGroup>,
}

impl Camera {
    pub fn new(gpu: &Gpu) -> Camera {
        let tex = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        };
        let bgl = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("rut camera"),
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
                    tex(1),
                    tex(2),
                    wgpu::BindGroupLayoutEntry {
                        binding: 3,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                        count: None,
                    },
                ],
            });
        let sampler = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("rut camera"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let uniform = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("rut camera"),
            size: 32,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let pipeline = {
            let (gpu, bgl) = (gpu.clone(), bgl.clone());
            Later::new(move || {
                let shader = gpu.shader("rut camera", WGSL);
                gpu.fullscreen_pipeline("rut camera", &shader, &[&bgl], None)
            })
        };
        Camera {
            pipeline,
            bgl,
            sampler,
            uniform,
            binds: Vec::new(),
        }
    }

    pub fn ready(&mut self) -> bool {
        self.pipeline.ready()
    }

    /// The two sheets it shoots (made again when the screen's size changes).
    pub fn sheets(&mut self, gpu: &Gpu, s: [&wgpu::TextureView; 2]) {
        self.binds = [[0, 1], [1, 0]]
            .iter()
            .map(|&[a, b]| {
                gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("rut camera"),
                    layout: &self.bgl,
                    entries: &[
                        wgpu::BindGroupEntry {
                            binding: 0,
                            resource: self.uniform.as_entire_binding(),
                        },
                        wgpu::BindGroupEntry {
                            binding: 1,
                            resource: wgpu::BindingResource::TextureView(s[a]),
                        },
                        wgpu::BindGroupEntry {
                            binding: 2,
                            resource: wgpu::BindingResource::TextureView(s[b]),
                        },
                        wgpu::BindGroupEntry {
                            binding: 3,
                            resource: wgpu::BindingResource::Sampler(&self.sampler),
                        },
                    ],
                })
            })
            .collect();
    }

    /// Exposes the mix from sheet `going` to the other onto `target`.
    pub fn shoot(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        size: [u32; 2],
        going: usize,
        s: &Shot,
    ) {
        let Some(bind) = self.binds.get(going.min(1)) else {
            return;
        };
        let data: [f32; 8] = [
            size[0] as f32,
            size[1] as f32,
            s.mix,
            s.frame,
            s.flicker,
            s.ppp,
            s.still,
            0.0,
        ];
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::cast_slice(&data));
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("rut camera"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target,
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
