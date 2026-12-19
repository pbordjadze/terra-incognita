//! The camera and the plate, on the GPU.
//!
//! - `light`: what the lens brings, accumulated while the shutter is open. Each frame the scene
//!   (`scene.wgsl`) is blended in with the share of the exposure that frame is (`1 - e^(-dt/τ)`, a blend
//!   constant), so it holds the last few seconds' light, the latest weighted most: what moved is smeared,
//!   what stood still is sharp. A quarter of the screen's pixels: a grain is about one of them.
//! - `grains`: the plate's colour screen (`grain.wgsl`), made once for each plate and each screen size.
//! - `developed`: the light worked through the emulsion (`develop.wgsl`), at the light's size: the silver
//!   the reversal leaves under each of the three dyes. Worked here, once a light pixel, so the plate's pass
//!   at the screen's size is only a lookup per grain (it was the frame's dearest part).
//! - The plate itself (`plate.wgsl`): each grain shows its dye as brightly as its silver lets through,
//!   held up to the light.

use toy_kit::Gpu;

use crate::drift::SLOTS;

/// The light's pixels as a share of the screen's, and its longest side at most.
const LIGHT_SCALE: f32 = 0.25;
const LIGHT_MAX: u32 = 900;
const LIGHT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
const GRAINS: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, Default)]
pub struct SceneU {
    pub a: [f32; 4],
    pub cam: [f32; 4],
    pub river: [f32; 4],
    pub things: [[f32; 4]; SLOTS],
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, Default)]
struct PlateU {
    a: [f32; 4],
    b: [f32; 4],
}

pub struct Plate {
    screen: [u32; 2],
    light_size: [u32; 2],
    light: wgpu::TextureView,
    developed: wgpu::TextureView,
    grains: wgpu::TextureView,
    sampler: wgpu::Sampler,
    scene_pipe: wgpu::RenderPipeline,
    scene_u: wgpu::Buffer,
    scene_bind: wgpu::BindGroup,
    develop_pipe: wgpu::RenderPipeline,
    develop_layout: wgpu::BindGroupLayout,
    develop_bind: wgpu::BindGroup,
    grain_pipe: wgpu::RenderPipeline,
    grain_u: wgpu::Buffer,
    grain_bind: wgpu::BindGroup,
    plate_pipe: wgpu::RenderPipeline,
    plate_u: wgpu::Buffer,
    plate_layout: wgpu::BindGroupLayout,
    plate_bind: wgpu::BindGroup,
    /// the grains need making (a new plate or size), the light needs clearing
    fresh_grains: bool,
    fresh_light: bool,
    /// the grain's size in screen pixels, the plate's number
    grain_px: f32,
    pub number: u32,
}

fn uniform(binding: u32) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}

fn texture(binding: u32, filterable: bool) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        },
        count: None,
    }
}

fn buffer(gpu: &Gpu, label: &str, size: usize) -> wgpu::Buffer {
    gpu.buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: size as u64,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

fn target(
    gpu: &Gpu,
    label: &str,
    size: [u32; 2],
    format: wgpu::TextureFormat,
) -> wgpu::TextureView {
    gpu.texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: size[0].max(1),
            height: size[1].max(1),
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    })
    .create_view(&Default::default())
}

/// A full-screen pipeline into `format`, blended as `blend`.
fn pipeline(
    gpu: &Gpu,
    label: &str,
    wgsl: &str,
    layout: &wgpu::BindGroupLayout,
    format: wgpu::TextureFormat,
    blend: Option<wgpu::BlendState>,
) -> wgpu::RenderPipeline {
    let shader = gpu.shader(label, wgsl);
    let layout = gpu
        .device
        .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some(label),
            bind_group_layouts: &[Some(layout)],
            immediate_size: 0,
        });
    gpu.device
        .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(label),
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
                    format,
                    blend,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            multiview_mask: None,
            cache: None,
        })
}

/// The exposure's blend: this frame's light at the blend constant's share, the rest kept.
fn exposing() -> wgpu::BlendState {
    let c = wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::Constant,
        dst_factor: wgpu::BlendFactor::OneMinusConstant,
        operation: wgpu::BlendOperation::Add,
    };
    wgpu::BlendState { color: c, alpha: c }
}

fn light_size(screen: [u32; 2]) -> [u32; 2] {
    let long = screen[0].max(screen[1]).max(1) as f32;
    let s = (long * LIGHT_SCALE).min(LIGHT_MAX as f32) / long;
    [
        ((screen[0] as f32 * s).round() as u32).max(4),
        ((screen[1] as f32 * s).round() as u32).max(4),
    ]
}

fn pass<'a>(
    enc: &'a mut wgpu::CommandEncoder,
    view: &'a wgpu::TextureView,
    load: wgpu::LoadOp<wgpu::Color>,
) -> wgpu::RenderPass<'a> {
    enc.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("tonlesap"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view,
            resolve_target: None,
            depth_slice: None,
            ops: wgpu::Operations {
                load,
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    })
}

/// The develop pass's layout (its uniform and the light) and the plate's (its uniform, the developed
/// silver, the grains and a sampler).
fn layouts(gpu: &Gpu) -> (wgpu::BindGroupLayout, wgpu::BindGroupLayout) {
    let plate_layout = gpu
        .device
        .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("tonlesap plate"),
            entries: &[uniform(0), texture(1, true), texture(2, false), {
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                }
            }],
        });
    let develop_layout = gpu
        .device
        .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("tonlesap develop"),
            entries: &[uniform(0), texture(1, false)],
        });
    (develop_layout, plate_layout)
}

impl Plate {
    pub fn new(gpu: &Gpu, screen: [u32; 2], grain_px: f32) -> Plate {
        let dev = &gpu.device;
        let one = |label: &str| {
            dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some(label),
                entries: &[uniform(0)],
            })
        };
        let scene_layout = one("tonlesap scene");
        let grain_layout = one("tonlesap grains");
        let (develop_layout, plate_layout) = layouts(gpu);
        let scene_u = buffer(gpu, "tonlesap scene", std::mem::size_of::<SceneU>());
        let grain_u = buffer(gpu, "tonlesap grains", 16);
        let plate_u = buffer(gpu, "tonlesap plate", std::mem::size_of::<PlateU>());
        let bind = |layout: &wgpu::BindGroupLayout, u: &wgpu::Buffer| {
            dev.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("tonlesap"),
                layout,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: u.as_entire_binding(),
                }],
            })
        };
        let scene_bind = bind(&scene_layout, &scene_u);
        let grain_bind = bind(&grain_layout, &grain_u);
        let sampler = dev.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("tonlesap light"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let ls = light_size(screen);
        let light = target(gpu, "tonlesap light", ls, LIGHT);
        let developed = target(gpu, "tonlesap developed", ls, LIGHT);
        let grains = target(gpu, "tonlesap grains", screen, GRAINS);
        let plate_bind =
            Plate::plate_bind(gpu, &plate_layout, &plate_u, &developed, &grains, &sampler);
        let develop_bind = Plate::develop_bind(gpu, &develop_layout, &plate_u, &light);
        let develop_pipe = pipeline(
            gpu,
            "tonlesap develop",
            include_str!("develop.wgsl"),
            &develop_layout,
            LIGHT,
            None,
        );
        let scene_pipe = pipeline(
            gpu,
            "tonlesap scene",
            include_str!("scene.wgsl"),
            &scene_layout,
            LIGHT,
            Some(exposing()),
        );
        let grain_pipe = pipeline(
            gpu,
            "tonlesap grains",
            include_str!("grain.wgsl"),
            &grain_layout,
            GRAINS,
            None,
        );
        let plate_pipe = pipeline(
            gpu,
            "tonlesap plate",
            include_str!("plate.wgsl"),
            &plate_layout,
            gpu.format,
            None,
        );
        Plate {
            screen,
            light_size: ls,
            light,
            developed,
            grains,
            sampler,
            scene_pipe,
            scene_u,
            scene_bind,
            develop_pipe,
            develop_layout,
            develop_bind,
            grain_pipe,
            grain_u,
            grain_bind,
            plate_pipe,
            plate_u,
            plate_layout,
            plate_bind,
            fresh_grains: true,
            fresh_light: true,
            grain_px,
            number: 1,
        }
    }

    fn develop_bind(
        gpu: &Gpu,
        layout: &wgpu::BindGroupLayout,
        u: &wgpu::Buffer,
        light: &wgpu::TextureView,
    ) -> wgpu::BindGroup {
        gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("tonlesap develop"),
            layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: u.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(light),
                },
            ],
        })
    }

    fn plate_bind(
        gpu: &Gpu,
        layout: &wgpu::BindGroupLayout,
        u: &wgpu::Buffer,
        light: &wgpu::TextureView,
        grains: &wgpu::TextureView,
        sampler: &wgpu::Sampler,
    ) -> wgpu::BindGroup {
        gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("tonlesap plate"),
            layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: u.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(light),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(grains),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
            ],
        })
    }

    /// The light's size, for the scene's uniform.
    pub fn light_size(&self) -> [u32; 2] {
        self.light_size
    }

    /// Fits the plate to a screen of `screen` pixels and grains of `grain_px` (new textures only if they
    /// changed).
    pub fn fit(&mut self, gpu: &Gpu, screen: [u32; 2], grain_px: f32) {
        let screen = [screen[0].max(1), screen[1].max(1)];
        if screen == self.screen && (grain_px - self.grain_px).abs() < 1e-3 {
            return;
        }
        self.grain_px = grain_px;
        if screen != self.screen {
            self.screen = screen;
            self.light_size = light_size(screen);
            self.light = target(gpu, "tonlesap light", self.light_size, LIGHT);
            self.developed = target(gpu, "tonlesap developed", self.light_size, LIGHT);
            self.grains = target(gpu, "tonlesap grains", screen, GRAINS);
            self.plate_bind = Plate::plate_bind(
                gpu,
                &self.plate_layout,
                &self.plate_u,
                &self.developed,
                &self.grains,
                &self.sampler,
            );
            self.develop_bind =
                Plate::develop_bind(gpu, &self.develop_layout, &self.plate_u, &self.light);
            self.fresh_light = true;
        }
        self.fresh_grains = true;
    }

    /// A new plate in the holder: new grains.
    pub fn change(&mut self) {
        self.number = self.number.wrapping_add(1) % 10_000;
        self.fresh_grains = true;
    }

    /// One frame: the scene `u` exposed onto the light at share `share` (0..1), then the plate drawn from it
    /// at gain `gain` onto `out`.
    pub fn frame(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        out: &wgpu::TextureView,
        u: &SceneU,
        share: f32,
        gain: f32,
    ) {
        if self.fresh_grains {
            let g = [
                self.screen[0] as f32,
                self.screen[1] as f32,
                self.grain_px,
                self.number as f32,
            ];
            gpu.queue
                .write_buffer(&self.grain_u, 0, bytemuck::cast_slice(&g));
            let mut p = pass(enc, &self.grains, wgpu::LoadOp::Clear(wgpu::Color::BLACK));
            p.set_pipeline(&self.grain_pipe);
            p.set_bind_group(0, &self.grain_bind, &[]);
            p.draw(0..3, 0..1);
            self.fresh_grains = false;
        }
        let share = if self.fresh_light {
            1.0
        } else {
            share.clamp(0.0, 1.0)
        };
        self.fresh_light = false;
        gpu.queue
            .write_buffer(&self.scene_u, 0, bytemuck::bytes_of(u));
        {
            let mut p = pass(enc, &self.light, wgpu::LoadOp::Load);
            p.set_pipeline(&self.scene_pipe);
            p.set_bind_group(0, &self.scene_bind, &[]);
            let k = share as f64;
            p.set_blend_constant(wgpu::Color {
                r: k,
                g: k,
                b: k,
                a: k,
            });
            p.draw(0..3, 0..1);
        }
        let pu = PlateU {
            a: [
                self.screen[0] as f32,
                self.screen[1] as f32,
                self.grain_px,
                gain,
            ],
            b: [self.number as f32, 0.0, 0.0, 0.0],
        };
        gpu.queue
            .write_buffer(&self.plate_u, 0, bytemuck::bytes_of(&pu));
        {
            let mut p = pass(
                enc,
                &self.developed,
                wgpu::LoadOp::Clear(wgpu::Color::BLACK),
            );
            p.set_pipeline(&self.develop_pipe);
            p.set_bind_group(0, &self.develop_bind, &[]);
            p.draw(0..3, 0..1);
        }
        let mut p = pass(enc, out, wgpu::LoadOp::Clear(wgpu::Color::BLACK));
        p.set_pipeline(&self.plate_pipe);
        p.set_bind_group(0, &self.plate_bind, &[]);
        p.draw(0..3, 0..1);
    }
}
