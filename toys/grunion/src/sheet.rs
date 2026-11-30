//! One sheet of paper, drawn on and rubbed out, as William Kentridge makes his drawings for projection
//! (SOURCES.md): a drawing in charcoal on paper, photographed, changed a little (rubbed out with an eraser
//! where something has moved on, drawn again where it now is), photographed again, two frames a change, so
//! the film is the one sheet changing and every change leaves the grey ghost of an imperfect erasure.
//!
//! Each exposure (12.5 a second: two frames of 25 a change), the scene as it should look now is drawn into
//! `want` (scene.wgsl, then the fish as charcoal strokes): its channels are charcoal (0 bare paper .. 1
//! black), blue pastel and gold pastel. The hand then works the sheet toward it (sheet.wgsl): where the
//! drawing must darken, charcoal goes on, catching the paper's tooth before it fills; where the drawing
//! grew lighter since the last exposure, the eraser lifts the charcoal, never all of it, and smears a little
//! round the stroke; elsewhere the old marks fade very slowly (a chamois' wipe now and then). Between
//! exposures nothing on the sheet moves. The sheet is drawn at half the screen's resolution (charcoal is
//! soft); the paper's tooth is laid at full resolution when it is shown.

use toy_kit::paint::Painter;
use toy_kit::Gpu;

/// The sheet's channels: charcoal, blue pastel, gold pastel (and spare).
const FMT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
/// The sheet's pixels a screen pixel.
pub const RES: f64 = 0.5;
/// Floats in the scene's uniform (scene.wgsl's `S`).
pub const SCENE_FLOATS: usize = 4 * (4 + 3 + 48);

/// What a sheet is drawn with, made once (the shaders compiled, the pipelines and their uniforms): a new
/// sheet of another size takes them over.
pub struct Pipes {
    pub painter: Painter,
    scene_pipe: wgpu::RenderPipeline,
    scene_bind: wgpu::BindGroup,
    scene_u: wgpu::Buffer,
    update_pipe: wgpu::RenderPipeline,
    update_bgl: wgpu::BindGroupLayout,
    update_u: wgpu::Buffer,
    show_pipe: wgpu::RenderPipeline,
    show_bgl: wgpu::BindGroupLayout,
    show_u: wgpu::Buffer,
    sampler: wgpu::Sampler,
}

pub struct Sheet {
    pub size: [u32; 2],
    pub pipes: Pipes,
    sheets: [wgpu::Texture; 2],
    wants: [wgpu::Texture; 2],
    want_views: [wgpu::TextureView; 2],
    update_binds: [wgpu::BindGroup; 2],
    show_binds: [wgpu::BindGroup; 2],
    /// exposures made
    pub n: u64,
}

fn tex(gpu: &Gpu, size: [u32; 2], label: &str) -> wgpu::Texture {
    gpu.texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: size[0],
            height: size[1],
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: FMT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    })
}

fn uniform(gpu: &Gpu, label: &str, bytes: u64) -> wgpu::Buffer {
    gpu.buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: bytes,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

fn entry_u(binding: u32, vis: wgpu::ShaderStages) -> wgpu::BindGroupLayoutEntry {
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

fn entry_t(binding: u32) -> wgpu::BindGroupLayoutEntry {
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

fn pipe(
    gpu: &Gpu,
    label: &str,
    src: &str,
    bgl: &wgpu::BindGroupLayout,
    format: wgpu::TextureFormat,
) -> wgpu::RenderPipeline {
    let shader = gpu.shader(label, src);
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
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            multiview_mask: None,
            cache: None,
        })
}

fn pass<'a>(
    enc: &'a mut wgpu::CommandEncoder,
    view: &'a wgpu::TextureView,
    label: &str,
) -> wgpu::RenderPass<'a> {
    enc.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some(label),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view,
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
    })
}

const COMMON: &str = include_str!("common.wgsl");

impl Pipes {
    /// The shaders compiled and their pipelines made: the slow part, done once (on its own thread where
    /// there are threads, lib.rs).
    pub fn new(gpu: &Gpu) -> Pipes {
        let dev = &gpu.device;
        let frag = wgpu::ShaderStages::FRAGMENT;
        let scene_u = uniform(gpu, "scene u", (SCENE_FLOATS * 4) as u64);
        let scene_bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("scene"),
            entries: &[entry_u(0, frag)],
        });
        let scene_bind = bind(gpu, "scene", &scene_bgl, &[scene_u.as_entire_binding()]);
        let scene_src = format!("{COMMON}\n{}", include_str!("scene.wgsl"));
        let scene_pipe = pipe(gpu, "grunion scene", &scene_src, &scene_bgl, FMT);
        let update_u = uniform(gpu, "update u", 16);
        let update_bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("update"),
            entries: &[entry_u(0, frag), entry_t(1), entry_t(2), entry_t(3)],
        });
        let update_src = format!("{COMMON}\n{}", include_str!("update.wgsl"));
        let update_pipe = pipe(gpu, "grunion update", &update_src, &update_bgl, FMT);
        let show_u = uniform(gpu, "show u", 16);
        let sampler = dev.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let show_bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("show"),
            entries: &[
                entry_u(0, frag),
                entry_t(1),
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: frag,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let show_src = format!("{COMMON}\n{}", include_str!("show.wgsl"));
        let show_pipe = pipe(gpu, "grunion show", &show_src, &show_bgl, gpu.format);
        Pipes {
            painter: Painter::with_format(gpu, FMT),
            scene_pipe,
            scene_bind,
            scene_u,
            update_pipe,
            update_bgl,
            update_u,
            show_pipe,
            show_bgl,
            show_u,
            sampler,
        }
    }
}

impl Sheet {
    /// A fresh sheet of paper for a screen of `screen` pixels, drawn with `pipes`.
    pub fn new(gpu: &Gpu, pipes: Pipes, screen: [u32; 2]) -> Sheet {
        let size = Sheet::size_for(screen);
        let sheets = [tex(gpu, size, "sheet a"), tex(gpu, size, "sheet b")];
        let wants = [tex(gpu, size, "want a"), tex(gpu, size, "want b")];
        let sv: Vec<wgpu::TextureView> = sheets
            .iter()
            .map(|t| t.create_view(&Default::default()))
            .collect();
        let want_views = [
            wants[0].create_view(&Default::default()),
            wants[1].create_view(&Default::default()),
        ];
        let ub = |k: usize| {
            bind(
                gpu,
                "update",
                &pipes.update_bgl,
                &[
                    pipes.update_u.as_entire_binding(),
                    wgpu::BindingResource::TextureView(&sv[k]),
                    wgpu::BindingResource::TextureView(&want_views[k]),
                    wgpu::BindingResource::TextureView(&want_views[1 - k]),
                ],
            )
        };
        let update_binds = [ub(0), ub(1)];
        let sb = |k: usize| {
            bind(
                gpu,
                "show",
                &pipes.show_bgl,
                &[
                    pipes.show_u.as_entire_binding(),
                    wgpu::BindingResource::TextureView(&sv[k]),
                    wgpu::BindingResource::Sampler(&pipes.sampler),
                ],
            )
        };
        let show_binds = [sb(0), sb(1)];
        let sheet = Sheet {
            size,
            pipes,
            sheets,
            wants,
            want_views,
            update_binds,
            show_binds,
            n: 0,
        };
        sheet.blank(gpu);
        sheet
    }

    /// The sheet's pixels for a screen of `screen` pixels.
    pub fn size_for(screen: [u32; 2]) -> [u32; 2] {
        [
            ((screen[0] as f64 * RES).round() as u32).max(8),
            ((screen[1] as f64 * RES).round() as u32).max(8),
        ]
    }

    /// A new sheet of another size, drawn with this one's pipelines (nothing compiled again).
    pub fn resized(self, gpu: &Gpu, screen: [u32; 2]) -> Sheet {
        Sheet::new(gpu, self.pipes, screen)
    }

    /// Bare paper, and nothing wanted yet.
    fn blank(&self, gpu: &Gpu) {
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        for t in self.sheets.iter().chain(self.wants.iter()) {
            let v = t.create_view(&Default::default());
            let _ = pass(&mut enc, &v, "blank");
        }
        gpu.queue.submit([enc.finish()]);
    }

    /// One exposure: the scene as it should be (its uniform, then the painter's shapes over it, in the
    /// sheet's pixels), then the hand works the sheet toward it.
    pub fn expose(&mut self, gpu: &Gpu, scene: &[f32; SCENE_FLOATS], hand: [f32; 4]) {
        let k = (self.n % 2) as usize;
        gpu.queue
            .write_buffer(&self.pipes.scene_u, 0, bytemuck::cast_slice(scene));
        gpu.queue
            .write_buffer(&self.pipes.update_u, 0, bytemuck::cast_slice(&hand));
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        {
            let mut p = pass(&mut enc, &self.want_views[k], "grunion want");
            p.set_pipeline(&self.pipes.scene_pipe);
            p.set_bind_group(0, &self.pipes.scene_bind, &[]);
            p.draw(0..3, 0..1);
        }
        self.pipes
            .painter
            .render(gpu, &mut enc, &self.want_views[k], self.size, None);
        let next = self.sheets[1 - k].create_view(&Default::default());
        {
            let mut p = pass(&mut enc, &next, "grunion hand");
            p.set_pipeline(&self.pipes.update_pipe);
            p.set_bind_group(0, &self.update_binds[k], &[]);
            p.draw(0..3, 0..1);
        }
        gpu.queue.submit([enc.finish()]);
        self.n += 1;
        let _ = &self.wants;
    }

    /// The sheet as photographed: the paper, its tooth, the charcoal and the pastels, under the camera's
    /// lights (`look`: exposure's flicker, screen pixels a sheet pixel, the exposure's number, spare).
    pub fn show(&self, gpu: &Gpu, target: &wgpu::TextureView, look: [f32; 4]) {
        gpu.queue
            .write_buffer(&self.pipes.show_u, 0, bytemuck::cast_slice(&look));
        let k = (self.n % 2) as usize;
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        {
            let mut p = pass(&mut enc, target, "grunion show");
            p.set_pipeline(&self.pipes.show_pipe);
            p.set_bind_group(0, &self.show_binds[k], &[]);
            p.draw(0..3, 0..1);
        }
        gpu.queue.submit([enc.finish()]);
    }
}

/// A bind group of these resources, bound in order from 0.
fn bind(
    gpu: &Gpu,
    label: &str,
    layout: &wgpu::BindGroupLayout,
    res: &[wgpu::BindingResource],
) -> wgpu::BindGroup {
    let entries: Vec<wgpu::BindGroupEntry> = res
        .iter()
        .enumerate()
        .map(|(i, r)| wgpu::BindGroupEntry {
            binding: i as u32,
            resource: r.clone(),
        })
        .collect();
    gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some(label),
        layout,
        entries: &entries,
    })
}
