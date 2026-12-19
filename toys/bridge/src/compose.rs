//! The picture put together: the instrument's mahogany, the sheet with the bridge drawn on it (`scene`), the
//! brass table and its card with the figure's ink (`ink`, which keeps what the pen laid), the pen's rod and
//! glass pen (`compose.wgsl`). A backdrop of two pictures (the kit's takes one), its pipeline made on a
//! thread of its own (`Later`) as the kit's are.

use toy_kit::later::Later;
use toy_kit::Gpu;

const WGSL: &str = include_str!("compose.wgsl");

/// A picture the size of the screen that keeps what is painted into it until it is cleared (the kit's
/// `Layer` without its own way of laying itself over the frame, which this picture doesn't need: one
/// pipeline fewer to make as the toy opens).
pub struct Target {
    pub view: wgpu::TextureView,
}

impl Target {
    pub fn new(gpu: &Gpu, size: [u32; 2]) -> Target {
        let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("bridge target"),
            size: wgpu::Extent3d {
                width: size[0].max(1),
                height: size[1].max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: gpu.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        Target {
            view: texture.create_view(&Default::default()),
        }
    }

    /// Empties it (transparent).
    pub fn clear(&self, enc: &mut wgpu::CommandEncoder) {
        let _ = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("bridge clear"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &self.view,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
    }
}

pub struct Compose {
    pipeline: Later<wgpu::RenderPipeline>,
    bind: wgpu::BindGroup,
    bgl: wgpu::BindGroupLayout,
    samp: wgpu::Sampler,
    uniform: wgpu::Buffer,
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

impl Compose {
    pub fn new(gpu: &Gpu, scene: &wgpu::TextureView, ink: &wgpu::TextureView) -> Compose {
        let dev = &gpu.device;
        let uniform = dev.create_buffer(&wgpu::BufferDescriptor {
            label: Some("bridge compose"),
            size: 128,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let samp = dev.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("bridge compose"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("bridge compose"),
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
        let bind = bind_group(gpu, &bgl, &uniform, &samp, scene, ink);
        let pipeline = {
            let (gpu, bgl) = (gpu.clone(), bgl.clone());
            Later::new(move || {
                let shader = gpu.shader("bridge compose", WGSL);
                gpu.fullscreen_pipeline("bridge compose", &shader, &[&bgl], None)
            })
        };
        Compose {
            pipeline,
            bind,
            bgl,
            samp,
            uniform,
        }
    }

    /// Reads these pictures from now on (after a resize made new ones); the pipeline stays.
    pub fn rebind(&mut self, gpu: &Gpu, scene: &wgpu::TextureView, ink: &wgpu::TextureView) {
        self.bind = bind_group(gpu, &self.bgl, &self.uniform, &self.samp, scene, ink);
    }

    pub fn ready(&mut self) -> bool {
        self.pipeline.ready()
    }

    /// Draws the whole picture into `target` with these numbers (compose.wgsl's `U`).
    pub fn render(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        u: &[f32; 32],
    ) {
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::cast_slice(u));
        let pipeline = self.pipeline.wait();
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("bridge compose"),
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
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, &self.bind, &[]);
        pass.draw(0..3, 0..1);
    }
}

fn bind_group(
    gpu: &Gpu,
    bgl: &wgpu::BindGroupLayout,
    uniform: &wgpu::Buffer,
    samp: &wgpu::Sampler,
    scene: &wgpu::TextureView,
    ink: &wgpu::TextureView,
) -> wgpu::BindGroup {
    gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("bridge compose"),
        layout: bgl,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(scene),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::TextureView(ink),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: wgpu::BindingResource::Sampler(samp),
            },
        ],
    })
}
