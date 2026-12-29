//! The plate: how Edgerton made a multiflash photograph. The camera's shutter stays open in a dark room
//! and a stroboscope fires again and again; each flash adds that instant to the same film, so whatever
//! keeps still builds up to full density and whatever moves is laid down once a flash, a row of separate
//! images with the dark between them (SOURCES.md, "The look").
//!
//! Here the stroboscope fires `FLASH_HZ` times a second. Each flash paints the puddle as it is at that
//! instant into the exposure, at half the screen's size, black wherever its light doesn't reach, and the
//! exposure is added to the plate (`acc`), a float target, with the plate's older images fading by
//! `FADE` a flash: a still thing stays at full density, a moving one leaves a row of images, the newest
//! the brightest, one five flashes older about a sixth of it (so the window of the open shutter slides on with every
//! flash). `plate.wgsl` develops it: the film's shoulder, its grain, the lens's fall-off, a print's black
//! and white. Two textures, not a ring of six: a third of the memory, one sample a pixel to develop.

use toy_kit::later::Later;
use toy_kit::Gpu;

/// Flashes a second (Edgerton's could fire up to 120).
pub const FLASH_HZ: f64 = 15.0;
/// The share of the plate each new flash makes: an image five flashes older keeps about a sixth of the newest's
/// light (0.7^5).
pub const FADE: f64 = 0.3;

const WGSL: &str = include_str!("plate.wgsl");
const ADD: &str = include_str!("plate_add.wgsl");
const ACC: wgpu::TextureFormat = wgpu::TextureFormat::R16Float;

pub struct Plate {
    _tex: [wgpu::Texture; 2],
    exposure: wgpu::TextureView,
    acc: wgpu::TextureView,
    pub size: [u32; 2],
    pipeline: Later<wgpu::RenderPipeline>,
    add: Later<wgpu::RenderPipeline>,
    bgl: wgpu::BindGroupLayout,
    add_bgl: wgpu::BindGroupLayout,
    bind: wgpu::BindGroup,
    add_bind: wgpu::BindGroup,
    uniform: wgpu::Buffer,
    sampler: wgpu::Sampler,
    /// flashes added since the plate was made (0: the next one clears it)
    pub made: usize,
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

fn sampler_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
        count: None,
    }
}

/// The pipeline that adds the exposure to the plate: the new light at the blend constant's share, the
/// plate's own at the rest.
fn add_pipeline(gpu: &Gpu, bgl: &wgpu::BindGroupLayout) -> wgpu::RenderPipeline {
    let shader = gpu.shader("tungara plate add", ADD);
    let layout = gpu
        .device
        .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("tungara plate add"),
            bind_group_layouts: &[Some(bgl)],
            immediate_size: 0,
        });
    let blend = wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::Constant,
        dst_factor: wgpu::BlendFactor::OneMinusConstant,
        operation: wgpu::BlendOperation::Add,
    };
    gpu.device
        .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("tungara plate add"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: ACC,
                    blend: Some(wgpu::BlendState {
                        color: blend,
                        alpha: blend,
                    }),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            multiview_mask: None,
            cache: None,
        })
}

impl Plate {
    pub fn new(gpu: &Gpu, full: [u32; 2]) -> Plate {
        let dev = &gpu.device;
        let bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("tungara plate"),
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
                sampler_entry(2),
            ],
        });
        let add_bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("tungara plate add"),
            entries: &[tex_entry(0), sampler_entry(1)],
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
        let add = {
            let (gpu, bgl) = (gpu.clone(), add_bgl.clone());
            Later::new(move || add_pipeline(&gpu, &bgl))
        };
        let (tex, exposure, acc, size) = Plate::targets(gpu, full);
        let bind = Plate::bind(gpu, &bgl, &uniform, &acc, &sampler);
        let add_bind = Plate::add_bind(gpu, &add_bgl, &exposure, &sampler);
        Plate {
            _tex: tex,
            exposure,
            acc,
            size,
            pipeline,
            add,
            bgl,
            add_bgl,
            bind,
            add_bind,
            uniform,
            sampler,
            made: 0,
        }
    }

    fn target(gpu: &Gpu, size: [u32; 2], format: wgpu::TextureFormat) -> wgpu::Texture {
        gpu.texture(&wgpu::TextureDescriptor {
            label: Some("tungara plate"),
            size: wgpu::Extent3d {
                width: size[0],
                height: size[1],
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
    }

    #[allow(clippy::type_complexity)] // (the two targets, their views and their size, made together)
    fn targets(
        gpu: &Gpu,
        full: [u32; 2],
    ) -> (
        [wgpu::Texture; 2],
        wgpu::TextureView,
        wgpu::TextureView,
        [u32; 2],
    ) {
        let size = [(full[0] / 2).max(1), (full[1] / 2).max(1)];
        let e = Plate::target(gpu, size, gpu.format);
        let a = Plate::target(gpu, size, ACC);
        let (ev, av) = (
            e.create_view(&Default::default()),
            a.create_view(&Default::default()),
        );
        ([e, a], ev, av, size)
    }

    fn bind(
        gpu: &Gpu,
        bgl: &wgpu::BindGroupLayout,
        uniform: &wgpu::Buffer,
        acc: &wgpu::TextureView,
        sampler: &wgpu::Sampler,
    ) -> wgpu::BindGroup {
        gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("tungara plate"),
            layout: bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniform.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(acc),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
            ],
        })
    }

    fn add_bind(
        gpu: &Gpu,
        bgl: &wgpu::BindGroupLayout,
        exposure: &wgpu::TextureView,
        sampler: &wgpu::Sampler,
    ) -> wgpu::BindGroup {
        gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("tungara plate add"),
            layout: bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(exposure),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
            ],
        })
    }

    pub fn resize(&mut self, gpu: &Gpu, full: [u32; 2]) {
        let (tex, exposure, acc, size) = Plate::targets(gpu, full);
        self.bind = Plate::bind(gpu, &self.bgl, &self.uniform, &acc, &self.sampler);
        self.add_bind = Plate::add_bind(gpu, &self.add_bgl, &exposure, &self.sampler);
        self._tex = tex;
        self.exposure = exposure;
        self.acc = acc;
        self.size = size;
        self.made = 0;
    }

    pub fn ready(&mut self) -> bool {
        self.pipeline.ready() && self.add.ready()
    }

    /// The exposure the next flash paints (cleared by the painter).
    pub fn exposure(&self) -> &wgpu::TextureView {
        &self.exposure
    }

    /// Adds the flash just painted to the plate: the first one fills it, each later one takes `FADE` of it.
    pub fn expose(&mut self, enc: &mut wgpu::CommandEncoder) {
        let share = if self.made == 0 { 1.0 } else { FADE };
        self.made += 1;
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("tungara plate add"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &self.acc,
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
        pass.set_pipeline(self.add.wait());
        pass.set_blend_constant(wgpu::Color {
            r: share,
            g: share,
            b: share,
            a: share,
        });
        pass.set_bind_group(0, &self.add_bind, &[]);
        pass.draw(0..3, 0..1);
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
            1.0,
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
