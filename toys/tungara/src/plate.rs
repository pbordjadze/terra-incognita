//! The plate: how Edgerton made a multiflash photograph. The camera's shutter stays open in a dark room
//! and a stroboscope fires again and again; each flash adds that instant to the same film, so whatever
//! keeps still builds up to full density and whatever moves is laid down once a flash, a row of fainter
//! images (SOURCES.md, "The look").
//!
//! Here the stroboscope fires `FLASH_HZ` times a second. Each flash paints the puddle as it is at that
//! instant into an exposure of its own (`slot`), at half the screen's size, black wherever its light
//! doesn't reach. The plate shown is the last `K` exposures added together, each a `K`th of the light, so
//! the window of the open shutter slides on with every flash. `plate.wgsl` develops it: the film's
//! shoulder (density that saturates), its grain, the lens's fall-off, a print's black and white.

use toy_kit::later::Later;
use toy_kit::Gpu;

/// Flashes a second (Edgerton's could fire up to 120), and how many make the plate: about 0.4 s open.
pub const FLASH_HZ: f64 = 15.0;
pub const K: usize = 6;

const WGSL: &str = include_str!("plate.wgsl");

pub struct Plate {
    _slots: Vec<wgpu::Texture>,
    views: Vec<wgpu::TextureView>,
    pub size: [u32; 2],
    pipeline: Later<wgpu::RenderPipeline>,
    bgl: wgpu::BindGroupLayout,
    bind: wgpu::BindGroup,
    uniform: wgpu::Buffer,
    sampler: wgpu::Sampler,
    /// the exposure the next flash goes in, and how many have been made
    pub next: usize,
    pub made: usize,
}

impl Plate {
    pub fn new(gpu: &Gpu, full: [u32; 2]) -> Plate {
        let dev = &gpu.device;
        let mut entries = vec![wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        }];
        for i in 0..K {
            entries.push(wgpu::BindGroupLayoutEntry {
                binding: 1 + i as u32,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            });
        }
        entries.push(wgpu::BindGroupLayoutEntry {
            binding: 1 + K as u32,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
            count: None,
        });
        let bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("tungara plate"),
            entries: &entries,
        });
        let uniform = dev.create_buffer(&wgpu::BufferDescriptor {
            label: Some("tungara plate u"),
            size: 48,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let sampler = dev.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("tungara plate"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let pipeline = {
            let (gpu, bgl) = (gpu.clone(), bgl.clone());
            Later::new(move || {
                let shader = gpu.shader("tungara plate", WGSL);
                gpu.fullscreen_pipeline("tungara plate", &shader, &[&bgl], None)
            })
        };
        let (slots, views, size) = Plate::exposures(gpu, full);
        let bind = Plate::bind(gpu, &bgl, &uniform, &views, &sampler);
        Plate {
            _slots: slots,
            views,
            size,
            pipeline,
            bgl,
            bind,
            uniform,
            sampler,
            next: 0,
            made: 0,
        }
    }

    fn exposures(
        gpu: &Gpu,
        full: [u32; 2],
    ) -> (Vec<wgpu::Texture>, Vec<wgpu::TextureView>, [u32; 2]) {
        let size = [(full[0] / 2).max(1), (full[1] / 2).max(1)];
        let slots: Vec<wgpu::Texture> = (0..K)
            .map(|_| {
                gpu.texture(&wgpu::TextureDescriptor {
                    label: Some("tungara exposure"),
                    size: wgpu::Extent3d {
                        width: size[0],
                        height: size[1],
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: gpu.format,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                        | wgpu::TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                })
            })
            .collect();
        let views = slots
            .iter()
            .map(|t| t.create_view(&Default::default()))
            .collect();
        (slots, views, size)
    }

    fn bind(
        gpu: &Gpu,
        bgl: &wgpu::BindGroupLayout,
        uniform: &wgpu::Buffer,
        views: &[wgpu::TextureView],
        sampler: &wgpu::Sampler,
    ) -> wgpu::BindGroup {
        let mut entries = vec![wgpu::BindGroupEntry {
            binding: 0,
            resource: uniform.as_entire_binding(),
        }];
        for (i, v) in views.iter().enumerate() {
            entries.push(wgpu::BindGroupEntry {
                binding: 1 + i as u32,
                resource: wgpu::BindingResource::TextureView(v),
            });
        }
        entries.push(wgpu::BindGroupEntry {
            binding: 1 + K as u32,
            resource: wgpu::BindingResource::Sampler(sampler),
        });
        gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("tungara plate"),
            layout: bgl,
            entries: &entries,
        })
    }

    pub fn resize(&mut self, gpu: &Gpu, full: [u32; 2]) {
        let (slots, views, size) = Plate::exposures(gpu, full);
        self.bind = Plate::bind(gpu, &self.bgl, &self.uniform, &views, &self.sampler);
        self._slots = slots;
        self.views = views;
        self.size = size;
        self.made = 0;
    }

    pub fn ready(&mut self) -> bool {
        self.pipeline.ready()
    }

    /// The exposure the next flash paints, moving the window on by one.
    pub fn flash(&mut self) -> &wgpu::TextureView {
        let i = self.next;
        self.next = (self.next + 1) % K;
        self.made += 1;
        &self.views[i]
    }

    /// Every exposure, for the first flash of all (the plate starts as if it had been open a while).
    pub fn all(&self) -> &[wgpu::TextureView] {
        &self.views
    }

    /// Develops and prints the plate onto `target`: `u` is (grain seed, dawn, still, ppp, then four free).
    pub fn render(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        full: [u32; 2],
        u: [f32; 8],
    ) {
        let data: [f32; 12] = [
            full[0] as f32,
            full[1] as f32,
            K as f32,
            0.0,
            u[0],
            u[1],
            u[2],
            u[3],
            u[4],
            u[5],
            u[6],
            u[7],
        ];
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::cast_slice(&data));
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("tungara plate"),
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
}
