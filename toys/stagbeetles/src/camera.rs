//! The studio's machinery on the GPU: the set built once under the lamps (`set.wgsl`, a band at a time so
//! no frame waits on it), each exposure made by laying the posed puppets and their shadows over a copy of
//! it (`prims.wgsl`), and the projector showing the last exposure as a tinted print (`projector.wgsl`).

use crate::puppet::Prim;
use crate::specimen::Sprite;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use toy_kit::gpu::textures::Loading;
use toy_kit::later::Later;
use toy_kit::Gpu;

const COMMON: &str = include_str!("common.wgsl");
const SET: &str = include_str!("set.wgsl");
const PRIMS: &str = include_str!("prims.wgsl");
const PROJECTOR: &str = include_str!("projector.wgsl");
const SPRITES: &str = include_str!("sprites.wgsl");

/// The most pieces one exposure lays (five puppets of about ninety, the froth, the threads).
pub const MAX_PRIMS: usize = 640;
/// The most cut pieces one exposure lays (five puppets of about fifteen).
pub const MAX_SPRITES: usize = 128;
/// The set is built in this many bands, one a frame.
const BANDS: u32 = 24;
/// What the set and the exposures are kept in: light, and finer in the darks than linear bytes.
const STORE: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth24PlusStencil8;

/// The uniforms every pass reads (`common.wgsl`'s `U`).
#[derive(Clone, Copy, Default)]
pub struct Uniforms(pub [f32; 24]);

struct Pipes {
    set: wgpu::RenderPipeline,
    shadow: wgpu::RenderPipeline,
    prims: wgpu::RenderPipeline,
    sprites: wgpu::RenderPipeline,
    projector: wgpu::RenderPipeline,
}

struct Targets {
    size: [u32; 2],
    set: wgpu::Texture,
    frame: wgpu::Texture,
    depth: wgpu::TextureView,
    /// the passes' bindings: the set's picture, and the last exposure's
    read_set: wgpu::BindGroup,
    read_frame: wgpu::BindGroup,
}

pub struct Camera {
    uniform: wgpu::Buffer,
    bgl: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    instances: wgpu::Buffer,
    pipes: Later<Pipes>,
    targets: Targets,
    /// the next band of the set to build, after the first slice's single pixel (past BANDS once it's whole)
    band: u32,
    /// whether an exposure has been made since the set was finished
    exposed: bool,
    /// whether the last band's work is done on the GPU (set from its completion callback)
    idle: Arc<AtomicBool>,
    /// the cut pieces of the photographed beetle: loading, then bound
    sheet: Option<Loading>,
    read_sheet: Option<wgpu::BindGroup>,
    sprites: wgpu::Buffer,
}

fn texture(
    gpu: &Gpu,
    label: &str,
    size: [u32; 2],
    format: wgpu::TextureFormat,
    usage: wgpu::TextureUsages,
) -> wgpu::Texture {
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
        usage,
        view_formats: &[],
    })
}

fn bind(
    gpu: &Gpu,
    bgl: &wgpu::BindGroupLayout,
    uniform: &wgpu::Buffer,
    view: &wgpu::TextureView,
    sampler: &wgpu::Sampler,
) -> wgpu::BindGroup {
    gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("stagbeetles"),
        layout: bgl,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(view),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::Sampler(sampler),
            },
        ],
    })
}

impl Targets {
    fn new(
        gpu: &Gpu,
        size: [u32; 2],
        bgl: &wgpu::BindGroupLayout,
        uniform: &wgpu::Buffer,
        sampler: &wgpu::Sampler,
    ) -> Targets {
        use wgpu::TextureUsages as T;
        let set = texture(
            gpu,
            "set",
            size,
            STORE,
            T::RENDER_ATTACHMENT | T::TEXTURE_BINDING | T::COPY_SRC,
        );
        let frame = texture(
            gpu,
            "exposure",
            size,
            STORE,
            T::RENDER_ATTACHMENT | T::TEXTURE_BINDING | T::COPY_DST,
        );
        let depth = texture(gpu, "depth", size, DEPTH, T::RENDER_ATTACHMENT)
            .create_view(&Default::default());
        let read_set = bind(
            gpu,
            bgl,
            uniform,
            &set.create_view(&Default::default()),
            sampler,
        );
        let read_frame = bind(
            gpu,
            bgl,
            uniform,
            &frame.create_view(&Default::default()),
            sampler,
        );
        Targets {
            size,
            set,
            frame,
            depth,
            read_set,
            read_frame,
        }
    }
}

fn layout(gpu: &Gpu) -> wgpu::BindGroupLayout {
    gpu.device
        .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("stagbeetles"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        })
}

/// A full-screen pass's pipeline (`vs_full`, `fs_main`) into `format`.
fn full(
    gpu: &Gpu,
    label: &str,
    wgsl: &str,
    bgl: &wgpu::BindGroupLayout,
    format: wgpu::TextureFormat,
) -> wgpu::RenderPipeline {
    let shader = gpu.shader(label, &format!("{COMMON}\n{wgsl}"));
    let layout = gpu
        .device
        .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some(label),
            bind_group_layouts: &[Some(bgl)],
            immediate_size: 0,
        });
    gpu.device
        .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(label),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_full"),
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
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            multiview_mask: None,
            cache: None,
        })
}

/// The puppets' pipelines: their shadows on the bark (each pixel darkened once, by the stencil), and the
/// pieces themselves (the nearest kept, by the depth).
fn puppets(gpu: &Gpu, bgl: &wgpu::BindGroupLayout) -> (wgpu::RenderPipeline, wgpu::RenderPipeline) {
    let shader = gpu.shader("stagbeetles prims", &format!("{COMMON}\n{PRIMS}"));
    let layout = gpu
        .device
        .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("stagbeetles prims"),
            bind_group_layouts: &[Some(bgl)],
            immediate_size: 0,
        });
    let attrs = wgpu::vertex_attr_array![
        0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4,
        4 => Float32x4, 5 => Float32x4, 6 => Float32x4, 7 => Float32x4
    ];
    let buffers = [Some(wgpu::VertexBufferLayout {
        array_stride: std::mem::size_of::<Prim>() as u64,
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: &attrs,
    })];
    let once = wgpu::StencilFaceState {
        compare: wgpu::CompareFunction::Equal,
        fail_op: wgpu::StencilOperation::Keep,
        depth_fail_op: wgpu::StencilOperation::Keep,
        pass_op: wgpu::StencilOperation::IncrementClamp,
    };
    let make =
        |vs: &str, fs: &str, depth: wgpu::DepthStencilState, blend: Option<wgpu::BlendState>| {
            gpu.device
                .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                    label: Some(fs),
                    layout: Some(&layout),
                    vertex: wgpu::VertexState {
                        module: &shader,
                        entry_point: Some(vs),
                        buffers: &buffers,
                        compilation_options: Default::default(),
                    },
                    primitive: wgpu::PrimitiveState::default(),
                    depth_stencil: Some(depth),
                    multisample: wgpu::MultisampleState::default(),
                    fragment: Some(wgpu::FragmentState {
                        module: &shader,
                        entry_point: Some(fs),
                        targets: &[Some(wgpu::ColorTargetState {
                            format: STORE,
                            blend,
                            write_mask: wgpu::ColorWrites::ALL,
                        })],
                        compilation_options: Default::default(),
                    }),
                    multiview_mask: None,
                    cache: None,
                })
        };
    let shadow = make(
        "vs_shadow",
        "fs_shadow",
        wgpu::DepthStencilState {
            format: DEPTH,
            depth_write_enabled: Some(false),
            depth_compare: Some(wgpu::CompareFunction::Always),
            stencil: wgpu::StencilState {
                front: once,
                back: once,
                read_mask: 0xff,
                write_mask: 0xff,
            },
            bias: Default::default(),
        },
        Some(Gpu::over()),
    );
    let prims = make(
        "vs_main",
        "fs_main",
        wgpu::DepthStencilState {
            format: DEPTH,
            depth_write_enabled: Some(true),
            depth_compare: Some(wgpu::CompareFunction::Less),
            stencil: Default::default(),
            bias: Default::default(),
        },
        None,
    );
    (shadow, prims)
}

/// The cut pieces' pipeline: the sheet's pieces at their depths among the rendered parts.
fn cutouts(gpu: &Gpu, bgl: &wgpu::BindGroupLayout) -> wgpu::RenderPipeline {
    let shader = gpu.shader("stagbeetles sprites", &format!("{COMMON}\n{SPRITES}"));
    let layout = gpu
        .device
        .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("stagbeetles sprites"),
            bind_group_layouts: &[Some(bgl)],
            immediate_size: 0,
        });
    let attrs = wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4];
    gpu.device
        .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("stagbeetles sprites"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_sprite"),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Sprite>() as u64,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &attrs,
                })],
                compilation_options: Default::default(),
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_sprite"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: STORE,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            multiview_mask: None,
            cache: None,
        })
}

impl Camera {
    /// `sheet` is the PNG of the puppet's cut pieces.
    pub fn new(gpu: &Gpu, size: [u32; 2], sheet: Vec<u8>) -> Camera {
        let uniform = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("stagbeetles u"),
            size: 96,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let instances = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("stagbeetles pieces"),
            size: (MAX_PRIMS * std::mem::size_of::<Prim>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let sampler = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("stagbeetles"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let bgl = layout(gpu);
        let targets = Targets::new(gpu, size, &bgl, &uniform, &sampler);
        let pipes = {
            let (gpu, bgl) = (gpu.clone(), bgl.clone());
            Later::new(move || {
                let (shadow, prims) = puppets(&gpu, &bgl);
                Pipes {
                    set: full(&gpu, "stagbeetles set", SET, &bgl, STORE),
                    shadow,
                    prims,
                    sprites: cutouts(&gpu, &bgl),
                    projector: full(&gpu, "stagbeetles projector", PROJECTOR, &bgl, gpu.format),
                }
            })
        };
        Camera {
            uniform,
            bgl,
            sampler,
            instances,
            pipes,
            targets,
            band: 0,
            idle: Arc::new(AtomicBool::new(true)),
            sheet: Some(Loading::new("stagbeetles sheet", sheet, 4, true)),
            read_sheet: None,
            sprites: gpu.buffer(&wgpu::BufferDescriptor {
                label: Some("stagbeetles cut pieces"),
                size: (MAX_SPRITES * std::mem::size_of::<Sprite>()) as u64,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
            exposed: false,
        }
    }

    /// Whether the pipelines are made and the sheet of pieces loaded (for the toy's `warm`), a step of
    /// each at a time; an error once, if the sheet can't be read (then it goes on without it).
    pub fn ready(&mut self, gpu: &Gpu) -> anyhow::Result<bool> {
        if let Some(l) = &mut self.sheet {
            match l.step(gpu) {
                Ok(false) => return Ok(false),
                Ok(true) => {
                    if let Some(t) = l.texture() {
                        self.read_sheet =
                            Some(bind(gpu, &self.bgl, &self.uniform, &t.view, &self.sampler));
                    }
                    self.sheet = None;
                    return Ok(false);
                }
                Err(e) => {
                    // given up on: the puppets' shadows and wax still go on the film
                    self.sheet = None;
                    return Err(e);
                }
            }
        }
        Ok(self.pipes.ready())
    }

    /// Whether the set is whole.
    pub fn built(&self) -> bool {
        self.band > BANDS
    }

    pub fn resize(&mut self, gpu: &Gpu, size: [u32; 2]) {
        if size != self.targets.size {
            self.targets = Targets::new(gpu, size, &self.bgl, &self.uniform, &self.sampler);
            self.band = 0;
            self.exposed = false;
        }
    }

    pub fn write(&self, gpu: &Gpu, u: &Uniforms) {
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::cast_slice(&u.0));
    }

    /// Builds one more band of the set; true once it's whole.
    pub fn build(&mut self, gpu: &Gpu) -> bool {
        if self.built() {
            return true;
        }
        let pipes = self.pipes.wait();
        let [w, h] = self.targets.size;
        // the first slice only clears and draws one pixel: a software rasteriser compiles the set's shader at
        // its first draw, and that cost then stands alone; the bands follow
        let k = self.band;
        let (x1, y0, y1) = match k {
            0 => (1, 0, 1),
            _ => (w.max(1), h * (k - 1) / BANDS, h * k / BANDS),
        };
        let view = self.targets.set.create_view(&Default::default());
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("set"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: if k == 0 {
                            wgpu::LoadOp::Clear(wgpu::Color::BLACK)
                        } else {
                            wgpu::LoadOp::Load
                        },
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            if y1 > y0 {
                pass.set_scissor_rect(0, y0, x1, y1 - y0);
                pass.set_pipeline(&pipes.set);
                pass.set_bind_group(0, &self.targets.read_frame, &[]);
                pass.draw(0..3, 0..1);
            }
        }
        gpu.queue.submit([enc.finish()]);
        // the next band waits for this one, rather than a slice standing still while the GPU (or a software
        // rasteriser compiling the shader at its first draw) catches up
        self.idle.store(false, Ordering::Release);
        let idle = self.idle.clone();
        gpu.queue
            .on_submitted_work_done(move || idle.store(true, Ordering::Release));
        self.band += 1;
        self.built()
    }

    /// Whether the last band is done on the GPU; asks the device without waiting.
    pub fn idle(&self, gpu: &Gpu) -> bool {
        if !self.idle.load(Ordering::Acquire) {
            let _ = gpu.device.poll(wgpu::PollType::Poll);
        }
        self.idle.load(Ordering::Acquire)
    }

    /// Makes an exposure: the set, the puppets' shadows on it, the puppets.
    pub fn expose(&mut self, gpu: &Gpu, prims: &[Prim], sprites: &[Sprite]) {
        let n = prims.len().min(MAX_PRIMS);
        if n > 0 {
            gpu.queue
                .write_buffer(&self.instances, 0, bytemuck::cast_slice(&prims[..n]));
        }
        let ns = sprites.len().min(MAX_SPRITES);
        if ns > 0 {
            gpu.queue
                .write_buffer(&self.sprites, 0, bytemuck::cast_slice(&sprites[..ns]));
        }
        let pipes = self.pipes.wait();
        let t = &self.targets;
        let [w, h] = t.size;
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        enc.copy_texture_to_texture(
            t.set.as_image_copy(),
            t.frame.as_image_copy(),
            wgpu::Extent3d {
                width: w.max(1),
                height: h.max(1),
                depth_or_array_layers: 1,
            },
        );
        let view = t.frame.create_view(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("exposure"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &t.depth,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Discard,
                    }),
                    stencil_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(0),
                        store: wgpu::StoreOp::Discard,
                    }),
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            if n > 0 {
                pass.set_bind_group(0, &t.read_set, &[]);
                pass.set_vertex_buffer(0, self.instances.slice(..));
                pass.set_stencil_reference(0);
                pass.set_pipeline(&pipes.shadow);
                pass.draw(0..6, 0..n as u32);
                pass.set_pipeline(&pipes.prims);
                pass.draw(0..6, 0..n as u32);
            }
            if let (true, Some(sheet)) = (ns > 0, &self.read_sheet) {
                pass.set_bind_group(0, sheet, &[]);
                pass.set_vertex_buffer(0, self.sprites.slice(..));
                pass.set_pipeline(&pipes.sprites);
                pass.draw(0..6, 0..ns as u32);
            }
        }
        gpu.queue.submit([enc.finish()]);
        self.exposed = true;
    }

    /// Whether there's an exposure to project.
    pub fn exposed(&self) -> bool {
        self.exposed
    }

    /// Projects the last exposure into `target`.
    pub fn project(&mut self, gpu: &Gpu, target: &wgpu::TextureView) {
        let pipes = self.pipes.wait();
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("projector"),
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
            if self.exposed {
                pass.set_pipeline(&pipes.projector);
                pass.set_bind_group(0, &self.targets.read_frame, &[]);
                pass.draw(0..3, 0..1);
            }
        }
        gpu.queue.submit([enc.finish()]);
    }
}
