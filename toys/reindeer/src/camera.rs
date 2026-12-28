//! The camera over the blackboard: one pass that reads the board's two layers (the scenery chalked once a
//! go, and what moves, wiped and chalked again each drawing) and photographs them (`camera.wgsl`). Like
//! the kit's backdrop, but with two pictures; its pipeline is made off the frame (`Later`).

use toy_kit::later::Later;
use toy_kit::Gpu;

const WGSL: &str = include_str!("camera.wgsl");

pub struct Camera {
    pipeline: Later<wgpu::RenderPipeline>,
    bgl: wgpu::BindGroupLayout,
    bind: wgpu::BindGroup,
    uniform: wgpu::Buffer,
    sampler: wgpu::Sampler,
}

fn tex_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: true },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        },
        count: None,
    }
}

impl Camera {
    pub fn new(gpu: &Gpu, board: &wgpu::TextureView, smear: &wgpu::TextureView) -> Camera {
        let uniform = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("reindeer camera"),
            size: 48,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bgl = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("reindeer camera"),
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
                    tex_entry(1),
                    tex_entry(2),
                    wgpu::BindGroupLayoutEntry {
                        binding: 3,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                        count: None,
                    },
                ],
            });
        let sampler = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("reindeer camera"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let bind = Camera::bind_for(gpu, &bgl, &uniform, &sampler, board, smear);
        let pipeline = {
            let (gpu, bgl) = (gpu.clone(), bgl.clone());
            Later::new(move || {
                let shader = gpu.shader("reindeer camera", WGSL);
                gpu.fullscreen_pipeline("reindeer camera", &shader, &[&bgl], None)
            })
        };
        Camera {
            pipeline,
            bgl,
            bind,
            uniform,
            sampler,
        }
    }

    fn bind_for(
        gpu: &Gpu,
        bgl: &wgpu::BindGroupLayout,
        uniform: &wgpu::Buffer,
        sampler: &wgpu::Sampler,
        board: &wgpu::TextureView,
        smear: &wgpu::TextureView,
    ) -> wgpu::BindGroup {
        gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("reindeer camera"),
            layout: bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniform.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(board),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(smear),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
            ],
        })
    }

    /// The board's layers were made anew (a resize).
    pub fn rebind(&mut self, gpu: &Gpu, board: &wgpu::TextureView, smear: &wgpu::TextureView) {
        self.bind = Camera::bind_for(gpu, &self.bgl, &self.uniform, &self.sampler, board, smear);
    }

    pub fn ready(&mut self) -> bool {
        self.pipeline.ready()
    }

    /// Photographs the board into `view`: `p0` weave x, y (px), frame, exposure; `p1` pixels a point,
    /// still, -, -.
    pub fn render(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        size: [u32; 2],
        p: [f32; 8],
    ) {
        let data: [f32; 12] = [
            size[0] as f32,
            size[1] as f32,
            0.0,
            0.0,
            p[0],
            p[1],
            p[2],
            p[3],
            p[4],
            p[5],
            p[6],
            p[7],
        ];
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::cast_slice(&data));
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("reindeer camera"),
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
