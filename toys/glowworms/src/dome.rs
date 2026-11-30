//! The GPU's side of the dome (`dome.wgsl`): the projector's splats added into a float target at full size, the
//! halos into one at a quarter, then the composite that marches each pixel's ray to the rock or the stream.

use crate::cave::Camera;
use crate::projector::{Frame, Spot};
use crate::water::{Ring, RINGS};
use toy_kit::Gpu;

const FLOAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
/// The halo target is this fraction of the screen on a side.
const HALO_SCALE: f32 = 0.25;
/// The most splats a frame (spots, droplets, comets).
const MAX_SPOTS: usize = 90_000;
const MAX_HALOS: usize = 8_000;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct SpotU {
    size: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Uniform {
    screen: [f32; 4],
    at: [f32; 4],
    r: [f32; 4],
    u: [f32; 4],
    f: [f32; 4],
    rings: [[f32; 4]; RINGS],
    fronts: [[f32; 4]; 4],
    front_s: [f32; 4],
}

/// What the composite needs to know beyond the camera.
pub struct Scene<'a> {
    pub t: f32,
    pub exposure: f32,
    pub floor: f32,
    pub rings: &'a [Ring],
    pub fronts: &'a [(crate::cave::V3, f32, f32)],
}

struct Sized {
    size: [u32; 2],
    spots: wgpu::TextureView,
    halos: wgpu::TextureView,
    bind: wgpu::BindGroup,
}

pub struct Dome {
    spot_pipe: wgpu::RenderPipeline,
    main_pipe: wgpu::RenderPipeline,
    spot_bgl: wgpu::BindGroupLayout,
    main_bgl: wgpu::BindGroupLayout,
    spot_u: [wgpu::Buffer; 2],
    spot_bind: [wgpu::BindGroup; 2],
    instances: [wgpu::Buffer; 2],
    uniform: wgpu::Buffer,
    sampler: wgpu::Sampler,
    sized: Option<Sized>,
}

fn uniform_entry(binding: u32, vis: wgpu::ShaderStages) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: vis,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}

fn texture_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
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

fn add_blend() -> wgpu::BlendState {
    let c = wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::One,
        dst_factor: wgpu::BlendFactor::One,
        operation: wgpu::BlendOperation::Add,
    };
    wgpu::BlendState { color: c, alpha: c }
}

fn spot_pipeline(
    gpu: &Gpu,
    shader: &wgpu::ShaderModule,
    bgl: &wgpu::BindGroupLayout,
) -> wgpu::RenderPipeline {
    let layout = gpu
        .device
        .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("glowworms-spots"),
            bind_group_layouts: &[Some(bgl)],
            immediate_size: 0,
        });
    let attrs = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x4, 2 => Float32x4];
    // the struct's layout: c (8), pad (8), cov (16), rgb (16)
    let attrs = [
        attrs[0],
        wgpu::VertexAttribute {
            offset: 16,
            ..attrs[1]
        },
        wgpu::VertexAttribute {
            offset: 32,
            ..attrs[2]
        },
    ];
    gpu.device
        .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("glowworms-spots"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: shader,
                entry_point: Some("vs_spot"),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Spot>() as u64,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &attrs,
                })],
                compilation_options: Default::default(),
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: shader,
                entry_point: Some("fs_spot"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: FLOAT,
                    blend: Some(add_blend()),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            multiview_mask: None,
            cache: None,
        })
}

impl Dome {
    pub fn new(gpu: &Gpu) -> Dome {
        let src = include_str!("dome.wgsl");
        // the spot passes and the composite each declare their own group 0: two modules from one source
        let (spot_src, main_src) =
            src.split_at(src.find("// ---- the composite ----").unwrap_or(0));
        let spot_shader = gpu.shader("glowworms-spots", spot_src);
        let main_shader = gpu.shader("glowworms-dome", main_src);
        let spot_bgl = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("glowworms-spots"),
                entries: &[uniform_entry(0, wgpu::ShaderStages::VERTEX)],
            });
        let main_bgl = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("glowworms-dome"),
                entries: &[
                    uniform_entry(0, wgpu::ShaderStages::FRAGMENT),
                    texture_entry(1),
                    texture_entry(2),
                    wgpu::BindGroupLayoutEntry {
                        binding: 3,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                        count: None,
                    },
                ],
            });
        let spot_pipe = spot_pipeline(gpu, &spot_shader, &spot_bgl);
        let main_pipe = gpu.fullscreen_pipeline("glowworms-dome", &main_shader, &[&main_bgl], None);
        let buf = |label: &str, size: u64, usage: wgpu::BufferUsages| {
            gpu.buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size,
                usage: usage | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let uniform_usage = wgpu::BufferUsages::UNIFORM;
        let spot_u = [
            buf("glowworms-spot-u", 16, uniform_usage),
            buf("glowworms-halo-u", 16, uniform_usage),
        ];
        let spot_bind = [0, 1].map(|i| {
            gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("glowworms-spots"),
                layout: &spot_bgl,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: spot_u[i].as_entire_binding(),
                }],
            })
        });
        let size = std::mem::size_of::<Spot>() as u64;
        let instances = [
            buf(
                "glowworms-spots",
                size * MAX_SPOTS as u64,
                wgpu::BufferUsages::VERTEX,
            ),
            buf(
                "glowworms-halos",
                size * MAX_HALOS as u64,
                wgpu::BufferUsages::VERTEX,
            ),
        ];
        let uniform = buf(
            "glowworms-dome",
            std::mem::size_of::<Uniform>() as u64,
            uniform_usage,
        );
        let sampler = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        Dome {
            spot_pipe,
            main_pipe,
            spot_bgl,
            main_bgl,
            spot_u,
            spot_bind,
            instances,
            uniform,
            sampler,
            sized: None,
        }
    }

    fn target(gpu: &Gpu, label: &str, size: [u32; 2]) -> wgpu::TextureView {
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
            format: FLOAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
        .create_view(&Default::default())
    }

    fn sized(&mut self, gpu: &Gpu, size: [u32; 2]) {
        if self.sized.as_ref().is_some_and(|s| s.size == size) {
            return;
        }
        let spots = Self::target(gpu, "glowworms-spot-target", size);
        let small = [
            ((size[0] as f32 * HALO_SCALE) as u32).max(1),
            ((size[1] as f32 * HALO_SCALE) as u32).max(1),
        ];
        let halos = Self::target(gpu, "glowworms-halo-target", small);
        let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("glowworms-dome"),
            layout: &self.main_bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.uniform.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&spots),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&halos),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        });
        let _ = &self.spot_bgl;
        self.sized = Some(Sized {
            size,
            spots,
            halos,
            bind,
        });
    }

    fn uniform(cam: &Camera, size: [u32; 2], sc: &Scene) -> Uniform {
        let mut rings = [[0.0f32; 4]; RINGS];
        for (o, r) in rings.iter_mut().zip(sc.rings) {
            *o = [r.at[0], r.at[1], r.t0, r.amp];
        }
        let mut fronts = [[0.0f32; 4]; 4];
        let mut front_s = [0.0f32; 4];
        for (k, (c, r, s)) in sc.fronts.iter().rev().take(4).enumerate() {
            fronts[k] = [c[0], c[1], c[2], *r];
            front_s[k] = *s;
        }
        Uniform {
            screen: [size[0] as f32, size[1] as f32, cam.focal, sc.exposure],
            at: [cam.at[0], cam.at[1], cam.at[2], sc.t],
            r: [cam.r[0], cam.r[1], cam.r[2], cam.cx],
            u: [cam.u[0], cam.u[1], cam.u[2], cam.cy],
            f: [cam.f[0], cam.f[1], cam.f[2], sc.floor],
            rings,
            fronts,
            front_s,
        }
    }

    pub fn draw(
        &mut self,
        gpu: &Gpu,
        target: &wgpu::TextureView,
        size: [u32; 2],
        cam: &Camera,
        frame: &Frame,
        sc: &Scene,
    ) {
        self.sized(gpu, size);
        let Some(sz) = self.sized.as_ref() else {
            return;
        };
        let spots = &frame.spots[..frame.spots.len().min(MAX_SPOTS)];
        let halos = &frame.halos[..frame.halos.len().min(MAX_HALOS)];
        let (w, h) = (size[0] as f32, size[1] as f32);
        gpu.queue.write_buffer(
            &self.spot_u[0],
            0,
            bytemuck::bytes_of(&SpotU {
                size: [w, h, 1.0, 0.0],
            }),
        );
        gpu.queue.write_buffer(
            &self.spot_u[1],
            0,
            bytemuck::bytes_of(&SpotU {
                size: [
                    (w * HALO_SCALE).floor().max(1.0),
                    (h * HALO_SCALE).floor().max(1.0),
                    HALO_SCALE,
                    0.0,
                ],
            }),
        );
        if !spots.is_empty() {
            gpu.queue
                .write_buffer(&self.instances[0], 0, bytemuck::cast_slice(spots));
        }
        if !halos.is_empty() {
            gpu.queue
                .write_buffer(&self.instances[1], 0, bytemuck::cast_slice(halos));
        }
        let u = Self::uniform(cam, size, sc);
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::bytes_of(&u));
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        for (k, (view, n)) in [(&sz.spots, spots.len()), (&sz.halos, halos.len())]
            .into_iter()
            .enumerate()
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("glowworms-spots"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            if n > 0 {
                pass.set_pipeline(&self.spot_pipe);
                pass.set_bind_group(0, &self.spot_bind[k], &[]);
                pass.set_vertex_buffer(0, self.instances[k].slice(..));
                pass.draw(0..6, 0..n as u32);
            }
        }
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("glowworms-dome"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&self.main_pipe);
            pass.set_bind_group(0, &sz.bind, &[]);
            pass.draw(0..3, 0..1);
        }
        gpu.queue.submit([enc.finish()]);
    }
}
