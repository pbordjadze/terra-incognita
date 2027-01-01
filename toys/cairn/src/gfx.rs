//! The camera, the negative and the print on the GPU: the scene's light drawn at half size (the hill, then
//! each stone), added to the negative a frame's share at a time (two textures, turn about), and the print made
//! from the negative at full size (`scene.wgsl`, `far.wgsl`, `light.wgsl`, `expose.wgsl`, `print.wgsl`, over
//! `common.wgsl`).

use toy_kit::later::Later;
use toy_kit::Gpu;

/// The most stones drawn (the hill's and the loose ones).
pub const MOST: usize = 192;
const STONE_FLOATS: usize = 28;
const UNIFORM_FLOATS: usize = 40;
const LIGHT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

const COMMON: &str = include_str!("common.wgsl");
const SCENE: &str = include_str!("scene.wgsl");
const FAR: &str = include_str!("far.wgsl");
const LIGHTS: &str = include_str!("light.wgsl");
const EXPOSE: &str = include_str!("expose.wgsl");
const PRINT: &str = include_str!("print.wgsl");

/// What a frame's passes are told (`common.wgsl`'s `U`).
#[derive(Clone, Copy, Debug, Default)]
pub struct Frame {
    pub center: [f32; 2],
    pub scale: f32,
    pub horizon: f32,
    pub sun: [f32; 4],
    pub weather: [f32; 4],
    pub time: f32,
    pub gust: f32,
    pub develop: f32,
    pub share: f32,
    pub seed: f32,
    /// the exposure for the day's light (`view::meter`)
    pub meter: f32,
    pub lean: f32,
    pub warm: f32,
    /// the arrow that passes the cairn on: its middle (px), how shown 0..1, its size (px)
    pub arrow: [f32; 4],
    /// the cairn's top (m), the clouds' drift on the wind (m), spindrift 0..1, lichen shown 0..1
    pub more: [f32; 4],
    /// the stone in the hand: where its shadow falls (m), its reach (m), held 0..1
    pub hand: [f32; 4],
    /// the snow knocked off a stone's bed as it is set down: where (m), seconds since (below 0: none), the
    /// stone's reach (m)
    pub puff: [f32; 4],
}

/// A stone as the shader takes it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Drawn {
    pub p: [f32; 2],
    pub a: f32,
    pub r: f32,
    pub corners: [[f32; 2]; 10],
    pub n: usize,
    pub seed: f32,
    pub age: f32,
    /// held up in the light (above 0), or `WHOLE`
    pub glint: f32,
}

/// A stone's glint that has the exposure take it whole at once wherever it lies (the friend's stone as it
/// comes down on its bed: solid from the moment it is there).
pub const WHOLE: f32 = -1.0;

struct Pipes {
    mask: wgpu::RenderPipeline,
    back: wgpu::RenderPipeline,
    stone: wgpu::RenderPipeline,
    expose: wgpu::RenderPipeline,
    print: wgpu::RenderPipeline,
    mask_layout: wgpu::BindGroupLayout,
    scene_layout: wgpu::BindGroupLayout,
    expose_layout: wgpu::BindGroupLayout,
    print_layout: wgpu::BindGroupLayout,
}

struct Targets {
    size: [u32; 2],
    mask: wgpu::TextureView,
    mask_bind: wgpu::BindGroup,
    scene_bind: wgpu::BindGroup,
    scene: wgpu::TextureView,
    neg: [wgpu::TextureView; 2],
    expose: [wgpu::BindGroup; 2],
    print: [wgpu::BindGroup; 2],
}

pub struct Gfx {
    pipes: Later<Pipes>,
    uniform: wgpu::Buffer,
    stones: wgpu::Buffer,
    sampler: wgpu::Sampler,
    targets: Option<Targets>,
    /// which negative holds the exposure so far
    turn: usize,
    /// the negative must be cleared to this light before the next exposure (a new size, a fresh start)
    fresh: Option<f32>,
    floats: Vec<f32>,
}

fn entry(binding: u32, ty: wgpu::BindingType, both: bool) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: if both {
            wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT
        } else {
            wgpu::ShaderStages::FRAGMENT
        },
        ty,
        count: None,
    }
}

fn uniform_ty() -> wgpu::BindingType {
    wgpu::BindingType::Buffer {
        ty: wgpu::BufferBindingType::Uniform,
        has_dynamic_offset: false,
        min_binding_size: None,
    }
}

fn tex_ty(filterable: bool) -> wgpu::BindingType {
    wgpu::BindingType::Texture {
        sample_type: wgpu::TextureSampleType::Float { filterable },
        view_dimension: wgpu::TextureViewDimension::D2,
        multisampled: false,
    }
}

fn pipeline(
    device: &wgpu::Device,
    label: &str,
    src: &str,
    layout: &wgpu::BindGroupLayout,
    (vs, fs): (&str, &str),
    format: wgpu::TextureFormat,
    blend: Option<wgpu::BlendState>,
) -> wgpu::RenderPipeline {
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some(label),
        source: wgpu::ShaderSource::Wgsl(format!("{COMMON}\n{src}").into()),
    });
    let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some(label),
        bind_group_layouts: &[Some(layout)],
        immediate_size: 0,
    });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(label),
        layout: Some(&pl),
        vertex: wgpu::VertexState {
            module: &module,
            entry_point: Some(vs),
            buffers: &[],
            compilation_options: Default::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some(fs),
            targets: &[Some(wgpu::ColorTargetState {
                format,
                blend,
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: Default::default(),
        }),
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        multiview_mask: None,
        cache: None,
    })
}

fn make_pipes(device: &wgpu::Device, format: wgpu::TextureFormat) -> Pipes {
    let layout = |label: &str, entries: &[wgpu::BindGroupLayoutEntry]| {
        device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some(label),
            entries,
        })
    };
    let mask_layout = layout(
        "cairn mask",
        &[entry(0, uniform_ty(), true), entry(1, uniform_ty(), true)],
    );
    let scene_layout = layout(
        "cairn scene",
        &[
            entry(0, uniform_ty(), true),
            entry(1, uniform_ty(), true),
            entry(2, tex_ty(false), false),
        ],
    );
    let lights = format!("{SCENE}\n{FAR}\n{LIGHTS}");
    let expose_layout = layout(
        "cairn expose",
        &[
            entry(0, uniform_ty(), false),
            entry(1, tex_ty(false), false),
            entry(2, tex_ty(false), false),
        ],
    );
    let print_layout = layout(
        "cairn print",
        &[
            entry(0, uniform_ty(), false),
            entry(1, tex_ty(true), false),
            entry(
                2,
                wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                false,
            ),
        ],
    );
    let over = Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING);
    Pipes {
        mask: pipeline(
            device,
            "cairn mask",
            SCENE,
            &mask_layout,
            ("vs_stone", "fs_mask"),
            LIGHT,
            None,
        ),
        back: pipeline(
            device,
            "cairn hill",
            &lights,
            &scene_layout,
            ("vs_full", "fs_back"),
            LIGHT,
            None,
        ),
        stone: pipeline(
            device,
            "cairn stones",
            &lights,
            &scene_layout,
            ("vs_stone", "fs_stone"),
            LIGHT,
            over,
        ),
        expose: pipeline(
            device,
            "cairn exposure",
            EXPOSE,
            &expose_layout,
            ("vs_full", "fs_expose"),
            LIGHT,
            None,
        ),
        print: pipeline(
            device,
            "cairn print",
            PRINT,
            &print_layout,
            ("vs_full", "fs_print"),
            format,
            None,
        ),
        mask_layout,
        scene_layout,
        expose_layout,
        print_layout,
    }
}

fn light_texture(gpu: &Gpu, size: [u32; 2]) -> wgpu::TextureView {
    gpu.device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some("cairn light"),
            size: wgpu::Extent3d {
                width: size[0],
                height: size[1],
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: LIGHT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
        .create_view(&Default::default())
}

fn pass<'a>(
    enc: &'a mut wgpu::CommandEncoder,
    view: &'a wgpu::TextureView,
    clear: Option<f64>,
) -> wgpu::RenderPass<'a> {
    enc.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("cairn"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view,
            resolve_target: None,
            depth_slice: None,
            ops: wgpu::Operations {
                load: match clear {
                    Some(v) => wgpu::LoadOp::Clear(wgpu::Color {
                        r: v,
                        g: v,
                        b: v,
                        a: 1.0,
                    }),
                    None => wgpu::LoadOp::Load,
                },
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    })
}

impl Gfx {
    pub fn new(gpu: &Gpu) -> Gfx {
        let device = gpu.device.clone();
        let format = gpu.format;
        let buffer = |label: &str, floats: usize| {
            gpu.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size: (floats * 4) as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        Gfx {
            pipes: Later::new(move || make_pipes(&device, format)),
            uniform: buffer("cairn frame", UNIFORM_FLOATS),
            stones: buffer("cairn stones", MOST * STONE_FLOATS),
            sampler: gpu.device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("cairn"),
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                ..Default::default()
            }),
            targets: None,
            turn: 0,
            fresh: Some(1.0),
            floats: Vec::with_capacity(MOST * STONE_FLOATS),
        }
    }

    pub fn ready(&mut self) -> bool {
        self.pipes.ready()
    }

    /// Starts the negative afresh, at this light (the print comes up from it).
    pub fn restart(&mut self, light: f32) {
        self.fresh = Some(light);
    }

    fn targets(&mut self, gpu: &Gpu, full: [u32; 2]) {
        let size = [full[0].div_ceil(2).max(1), full[1].div_ceil(2).max(1)];
        if self.targets.as_ref().is_some_and(|t| t.size == size) {
            return;
        }
        let pipes = self.pipes.wait();
        let scene = light_texture(gpu, size);
        let mask = light_texture(gpu, size);
        let neg = [light_texture(gpu, size), light_texture(gpu, size)];
        let bind = |layout: &wgpu::BindGroupLayout, entries: &[wgpu::BindGroupEntry]| {
            gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("cairn"),
                layout,
                entries,
            })
        };
        let u = wgpu::BindGroupEntry {
            binding: 0,
            resource: self.uniform.as_entire_binding(),
        };
        fn tex(b: u32, v: &wgpu::TextureView) -> wgpu::BindGroupEntry<'_> {
            wgpu::BindGroupEntry {
                binding: b,
                resource: wgpu::BindingResource::TextureView(v),
            }
        }
        // exposure k reads negative k and writes the other; print k reads negative k
        let expose = [0, 1].map(|k| {
            bind(
                &pipes.expose_layout,
                &[u.clone(), tex(1, &scene), tex(2, &neg[k])],
            )
        });
        let print = [0, 1].map(|k| {
            bind(
                &pipes.print_layout,
                &[
                    u.clone(),
                    tex(1, &neg[k]),
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::Sampler(&self.sampler),
                    },
                ],
            )
        });
        let stones = wgpu::BindGroupEntry {
            binding: 1,
            resource: self.stones.as_entire_binding(),
        };
        let mask_bind = bind(&pipes.mask_layout, &[u.clone(), stones.clone()]);
        let scene_bind = bind(&pipes.scene_layout, &[u.clone(), stones, tex(2, &mask)]);
        self.targets = Some(Targets {
            size,
            mask,
            mask_bind,
            scene_bind,
            scene,
            neg,
            expose,
            print,
        });
        if self.fresh.is_none() {
            self.fresh = Some(1.0);
        }
    }

    fn write(&mut self, gpu: &Gpu, f: &Frame, full: [u32; 2], res: [u32; 2], stones: &[Drawn]) {
        let u: [f32; UNIFORM_FLOATS] = [
            full[0] as f32,
            full[1] as f32,
            res[0] as f32,
            res[1] as f32,
            f.center[0],
            f.center[1],
            f.scale,
            f.horizon,
            f.sun[0],
            f.sun[1],
            f.sun[2],
            f.sun[3],
            f.weather[0],
            f.weather[1],
            f.weather[2],
            f.weather[3],
            f.time,
            f.gust,
            f.develop,
            f.share,
            f.seed,
            f.meter,
            f.lean,
            f.warm,
            f.arrow[0],
            f.arrow[1],
            f.arrow[2],
            f.arrow[3],
            f.more[0],
            f.more[1],
            f.more[2],
            f.more[3],
            f.hand[0],
            f.hand[1],
            f.hand[2],
            f.hand[3],
            f.puff[0],
            f.puff[1],
            f.puff[2],
            f.puff[3],
        ];
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::cast_slice(&u));
        self.floats.clear();
        for s in stones.iter().take(MOST) {
            self.floats
                .extend_from_slice(&[s.p[0], s.p[1], s.a, s.r, s.n as f32, s.seed, s.age, s.glint]);
            for c in &s.corners {
                self.floats.extend_from_slice(c);
            }
        }
        if !self.floats.is_empty() {
            gpu.queue
                .write_buffer(&self.stones, 0, bytemuck::cast_slice(&self.floats));
        }
    }

    /// The frame: the scene's light, its share into the negative, the print to `target`.
    pub fn draw(
        &mut self,
        gpu: &Gpu,
        target: &wgpu::TextureView,
        full: [u32; 2],
        f: &Frame,
        stones: &[Drawn],
    ) {
        self.targets(gpu, full);
        let Some(t) = self.targets.as_ref() else {
            return;
        };
        let res = t.size;
        let mut frame = *f;
        let fresh = self.fresh.take();
        if fresh.is_some() {
            frame.share = 1.0;
        }
        self.write(gpu, &frame, full, res, stones);
        let (Some(t), Some(pipes)) = (self.targets.as_ref(), self.pipes.get()) else {
            return;
        };
        let n = stones.len().min(MOST) as u32;
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        {
            let mut p = pass(&mut enc, &t.mask, Some(0.0));
            p.set_pipeline(&pipes.mask);
            p.set_bind_group(0, &t.mask_bind, &[]);
            p.draw(0..6, 0..n);
        }
        {
            let mut p = pass(&mut enc, &t.scene, Some(0.0));
            p.set_pipeline(&pipes.back);
            p.set_bind_group(0, &t.scene_bind, &[]);
            p.draw(0..3, 0..1);
            p.set_pipeline(&pipes.stone);
            p.draw(0..6, 0..n);
        }
        let from = self.turn;
        let to = 1 - from;
        {
            let mut p = pass(&mut enc, &t.neg[to], None);
            p.set_pipeline(&pipes.expose);
            p.set_bind_group(0, &t.expose[from], &[]);
            p.draw(0..3, 0..1);
        }
        {
            let mut p = pass(&mut enc, target, Some(1.0));
            p.set_pipeline(&pipes.print);
            p.set_bind_group(0, &t.print[to], &[]);
            p.draw(0..3, 0..1);
        }
        gpu.queue.submit([enc.finish()]);
        self.turn = to;
    }
}
