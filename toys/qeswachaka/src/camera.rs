//! The print of each exposure as the reader sees it (camera.wgsl): the set's picture and its depths read
//! together, the painted sky behind, the lamp's shadows, the camera's and the stock's ways.

use crate::clay::Film;
use toy_kit::later::Later;
use toy_kit::Gpu;

const WGSL: &str = include_str!("camera.wgsl");

/// What one frame of the print is given.
#[derive(Clone, Copy, Debug, Default)]
pub struct Print {
    pub weave: [f32; 2],
    pub flicker: f32,
    pub frame: f32,
    /// toward the key lamp on the film (unit), and a shadow's px a metre of gap
    pub toward_lamp: [f32; 2],
    pub shadow_px_m: f32,
    pub still: bool,
    pub ppp: f32,
    pub dry: f32,
    /// where the far land meets the sky board on the film (px down from the top)
    pub horizon: f32,
}

pub struct Camera {
    pipeline: Later<wgpu::RenderPipeline>,
    bgl: wgpu::BindGroupLayout,
    uniform: wgpu::Buffer,
    sampler: wgpu::Sampler,
    bind: Option<wgpu::BindGroup>,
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
                label: Some("qeswachaka print"),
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
        let uniform = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("qeswachaka print"),
            size: 64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let sampler = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("qeswachaka print"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let pipeline = {
            let (gpu, bgl) = (gpu.clone(), bgl.clone());
            Later::new(move || {
                let shader = gpu.shader("qeswachaka print", WGSL);
                gpu.fullscreen_pipeline("qeswachaka print", &shader, &[&bgl], None)
            })
        };
        Camera {
            pipeline,
            bgl,
            uniform,
            sampler,
            bind: None,
        }
    }

    pub fn ready(&mut self) -> bool {
        self.pipeline.ready()
    }

    /// The film was made anew (a resize): read from it.
    pub fn load(&mut self, gpu: &Gpu, film: &Film) {
        self.bind = Some(gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("qeswachaka print"),
            layout: &self.bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.uniform.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&film.color),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&film.info),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        }));
    }

    pub fn render(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        size: [u32; 2],
        p: &Print,
    ) {
        let Some(bind) = self.bind.as_ref() else {
            return;
        };
        let data: [f32; 16] = [
            size[0] as f32,
            size[1] as f32,
            0.0,
            0.0,
            p.weave[0],
            p.weave[1],
            p.flicker,
            p.frame,
            p.toward_lamp[0],
            p.toward_lamp[1],
            p.shadow_px_m,
            if p.still { 1.0 } else { 0.0 },
            p.ppp,
            p.dry,
            p.horizon,
            0.0,
        ];
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::cast_slice(&data));
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("qeswachaka print"),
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
