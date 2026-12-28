//! The kelir, the shadow play's white cloth screen, as one full-screen pass (`kelir.wgsl`): the lamp's light
//! on the cloth and the shadow of every cut figure between them, each at its own distance from the cloth.
//! What the pass needs is a block of numbers ([`Scene`]) written each frame; its pipeline is made on a thread
//! of its own (`Later`), so the toy's `warm` waits for it.

use toy_kit::later::Later;
use toy_kit::Gpu;

/// The uniform block's size, in vec4s (`kelir.wgsl`'s `U`).
pub const VEC4S: usize = 24;

/// The numbers the pass reads (see `kelir.wgsl` for what each slot holds).
pub type Scene = [[f32; 4]; VEC4S];

const SHADER: &str = include_str!("kelir.wgsl");

pub struct Screen {
    pipeline: Later<wgpu::RenderPipeline>,
    bind: wgpu::BindGroup,
    uniform: wgpu::Buffer,
}

impl Screen {
    pub fn new(gpu: &Gpu) -> Screen {
        let uniform = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("mudskippers kelir"),
            size: (VEC4S * 16) as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bgl = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("mudskippers kelir"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            });
        let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("mudskippers kelir"),
            layout: &bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            }],
        });
        let pipeline = {
            let gpu = gpu.clone();
            Later::new(move || {
                let shader = gpu.shader("mudskippers kelir", SHADER);
                gpu.fullscreen_pipeline("mudskippers kelir", &shader, &[&bgl], None)
            })
        };
        Screen {
            pipeline,
            bind,
            uniform,
        }
    }

    pub fn ready(&mut self) -> bool {
        self.pipeline.ready()
    }

    pub fn render(&mut self, gpu: &Gpu, target: &wgpu::TextureView, scene: &Scene) {
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::cast_slice(scene));
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("mudskippers kelir"),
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
            pass.set_bind_group(0, &self.bind, &[]);
            pass.draw(0..3, 0..1);
        }
        gpu.queue.submit([enc.finish()]);
    }
}
