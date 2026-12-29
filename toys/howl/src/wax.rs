//! Encaustic, done as Theodore Ushev did it for The Physics of Sorrow (NFB, 2019) and said he did: "Paint
//! the backgrounds with gouache and crayons, cover it with more heat-resistant palm wax, change the top with
//! beeswax mixed with paraffin and the figures on top with liquid wax that required less heat, and
//! pigments", so "I was able to change only the moving figures"; "I imagined that I could change every image
//! with a hot gun, repaint the next one, melt it again."
//!
//! So: the ground is painted once in gouache and crayon (`ground.wgsl`, into `ground`). Each frame of the
//! film (twelve a second), the heat gun melts the last frame's figures (`melt.wgsl`: softened, run a
//! little, mostly lifted, the rest a ghost), and the new frame's figures are brushed on in hot wax
//! (`dab.wgsl`, the strokes `scene.rs` and `padview.rs` lay), then scraped back where the frame wants a
//! line cut into it (the same shader drawn as an eraser: the wax lifted to the ground, as a stylus or the
//! brush's handle does). Between frames the camera looks at the board: the ground through its palm wax, the
//! figures on it, the lamps on the wax (`compose.wgsl`).

use bytemuck::{Pod, Zeroable};
use toy_kit::later::Later;
use toy_kit::Gpu;

/// The wax board's format: thickness wants more than eight bits, as it melts away a little each frame.
const WAX: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
const GROUND: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
/// The most strokes in one frame.
pub const MOST: usize = 30_000;
/// The longest side of the wax board and of the ground (px): the picture is filmed at most this fine.
const WAX_SIDE: f32 = 1600.0;
const GROUND_SIDE: f32 = 2600.0;
/// How much of the last frame's wax the heat gun leaves where it lay thick (a figure's body: it runs and is
/// lifted with the gun); thinner wax keeps more, up to a stain that stays a second or two (`melt.wgsl`),
/// so each frame is painted into the smeared remains of the last.
pub const KEEP: f32 = 0.36;

/// One frame's work at the board: the strokes of hot wax, then the scrapes into them.
#[derive(Default)]
pub struct Strokes {
    pub paint: Vec<Dab>,
    pub scrape: Vec<Dab>,
    /// how hard the heat gun goes over the last frame (1 as usual; more, the old frame runs further)
    pub heat: f32,
}

impl Strokes {
    pub fn new() -> Strokes {
        Strokes {
            paint: Vec::with_capacity(MOST),
            scrape: Vec::with_capacity(MOST / 8),
            heat: 1.0,
        }
    }

    pub fn clear(&mut self) {
        self.paint.clear();
        self.scrape.clear();
        self.heat = 1.0;
    }
}

/// One stroke of the brush: the segment `a`..`b` (screen px) thickened by `r`, its seed (the hairs), how
/// much wax piles at its edges, how streaky (0 smooth, 1 dry brush), its colour (straight) and how much wax
/// (alpha).
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug, Default)]
pub struct Dab {
    pub a: [f32; 2],
    pub b: [f32; 2],
    pub r: f32,
    pub seed: f32,
    pub ridge: f32,
    pub grain: f32,
    pub color: [f32; 4],
}

/// Words cut into the wax (a phone's): up to three lines, each its row in the sheet, where it goes (px:
/// left, top, width, height), its width in the sheet (px) and how cut (0..1).
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Cut {
    pub row: u32,
    pub at: [f32; 4],
    pub w: f32,
    pub alpha: f32,
}

struct Pipes {
    ground: wgpu::RenderPipeline,
    melt: wgpu::RenderPipeline,
    dab: wgpu::RenderPipeline,
    scrape: wgpu::RenderPipeline,
    compose: wgpu::RenderPipeline,
}

struct Layouts {
    ground: wgpu::BindGroupLayout,
    melt: wgpu::BindGroupLayout,
    dab: wgpu::BindGroupLayout,
    compose: wgpu::BindGroupLayout,
}

pub struct Wax {
    pipes: Later<Pipes>,
    layouts: Layouts,
    sampler: wgpu::Sampler,
    words: wgpu::TextureView,
    atlas: [f32; 3],
    u_ground: wgpu::Buffer,
    u_melt: wgpu::Buffer,
    u_dab: wgpu::Buffer,
    u_compose: wgpu::Buffer,
    dabs: wgpu::Buffer,
    b_ground: wgpu::BindGroup,
    b_dab: wgpu::BindGroup,
    board: Board,
    /// the ground wants painting (a new size, a new mode)
    pub ground_due: bool,
    pub size: [u32; 2],
    frame: u32,
}

/// What depends on the screen's size: the ground, the two wax boards (one melted into the other), and
/// their bindings.
struct Board {
    ground: wgpu::TextureView,
    wax: [wgpu::TextureView; 2],
    wsize: [u32; 2],
    melt: [wgpu::BindGroup; 2],
    compose: [wgpu::BindGroup; 2],
    /// the board painted last
    now: usize,
}

fn tex(gpu: &Gpu, label: &str, size: [u32; 2], format: wgpu::TextureFormat) -> wgpu::TextureView {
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

fn fit(size: [u32; 2], side: f32) -> [u32; 2] {
    let k = (side / size[0].max(size[1]).max(1) as f32).min(1.0);
    [
        ((size[0] as f32 * k).round() as u32).max(1),
        ((size[1] as f32 * k).round() as u32).max(1),
    ]
}

fn uniform(gpu: &Gpu, label: &str, bytes: u64) -> wgpu::Buffer {
    gpu.buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: bytes,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

fn entry(binding: u32, ty: wgpu::BindingType) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT | wgpu::ShaderStages::VERTEX,
        ty,
        count: None,
    }
}

fn ubo() -> wgpu::BindingType {
    wgpu::BindingType::Buffer {
        ty: wgpu::BufferBindingType::Uniform,
        has_dynamic_offset: false,
        min_binding_size: None,
    }
}

fn picture() -> wgpu::BindingType {
    wgpu::BindingType::Texture {
        sample_type: wgpu::TextureSampleType::Float { filterable: true },
        view_dimension: wgpu::TextureViewDimension::D2,
        multisampled: false,
    }
}

fn layout(gpu: &Gpu, label: &str, pictures: u32) -> wgpu::BindGroupLayout {
    let mut e = vec![entry(0, ubo())];
    for i in 0..pictures {
        e.push(entry(1 + i, picture()));
    }
    if pictures > 0 {
        e.push(entry(
            1 + pictures,
            wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
        ));
    }
    gpu.device
        .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some(label),
            entries: &e,
        })
}

fn bind(
    gpu: &Gpu,
    layout: &wgpu::BindGroupLayout,
    u: &wgpu::Buffer,
    views: &[&wgpu::TextureView],
    s: Option<&wgpu::Sampler>,
) -> wgpu::BindGroup {
    let mut e = vec![wgpu::BindGroupEntry {
        binding: 0,
        resource: u.as_entire_binding(),
    }];
    for (i, v) in views.iter().enumerate() {
        e.push(wgpu::BindGroupEntry {
            binding: 1 + i as u32,
            resource: wgpu::BindingResource::TextureView(v),
        });
    }
    if let Some(s) = s {
        e.push(wgpu::BindGroupEntry {
            binding: 1 + views.len() as u32,
            resource: wgpu::BindingResource::Sampler(s),
        });
    }
    gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("howl"),
        layout,
        entries: &e,
    })
}

fn full(
    gpu: &Gpu,
    label: &str,
    src: &str,
    bgl: &wgpu::BindGroupLayout,
    format: wgpu::TextureFormat,
) -> wgpu::RenderPipeline {
    let shader = gpu.shader(label, &format!("{}\n{src}", include_str!("common.wgsl")));
    pipeline(gpu, label, &shader, bgl, format, None, &[])
}

fn pipeline(
    gpu: &Gpu,
    label: &str,
    shader: &wgpu::ShaderModule,
    bgl: &wgpu::BindGroupLayout,
    format: wgpu::TextureFormat,
    blend: Option<wgpu::BlendState>,
    buffers: &[Option<wgpu::VertexBufferLayout>],
) -> wgpu::RenderPipeline {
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
                module: shader,
                entry_point: Some("vs_main"),
                buffers,
                compilation_options: Default::default(),
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: shader,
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

const DAB_ATTRS: [wgpu::VertexAttribute; 4] =
    wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x4, 3 => Float32x4];

/// The scrape: what the stroke covers loses that much of its wax (colour and thickness together).
fn lift() -> wgpu::BlendState {
    let c = wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::Zero,
        dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
        operation: wgpu::BlendOperation::Add,
    };
    wgpu::BlendState { color: c, alpha: c }
}

fn dab_pipeline(gpu: &Gpu, bgl: &wgpu::BindGroupLayout, scrape: bool) -> wgpu::RenderPipeline {
    let shader = gpu.shader(
        "howl-dab",
        &format!(
            "{}\n{}",
            include_str!("common.wgsl"),
            include_str!("dab.wgsl")
        ),
    );
    let buffers = [Some(wgpu::VertexBufferLayout {
        array_stride: std::mem::size_of::<Dab>() as u64,
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: &DAB_ATTRS,
    })];
    pipeline(
        gpu,
        "howl-dab",
        &shader,
        bgl,
        WAX,
        Some(if scrape { lift() } else { Gpu::over() }),
        &buffers,
    )
}

fn pass<'a>(
    enc: &'a mut wgpu::CommandEncoder,
    view: &'a wgpu::TextureView,
    clear: bool,
) -> wgpu::RenderPass<'a> {
    enc.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("howl"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view,
            resolve_target: None,
            depth_slice: None,
            ops: wgpu::Operations {
                load: if clear {
                    wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT)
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
    })
}

impl Wax {
    /// `words`: the sheet of a phone's words (L8), or None (a blank one stands in).
    pub fn new(gpu: &Gpu, size: [u32; 2], words: Option<&toy_kit::gpu::textures::Pixels>) -> Wax {
        let layouts = Layouts {
            ground: layout(gpu, "howl-ground", 0),
            melt: layout(gpu, "howl-melt", 1),
            dab: layout(gpu, "howl-dab", 0),
            compose: layout(gpu, "howl-compose", 3),
        };
        let pipes = {
            let gpu = gpu.clone();
            let (g, m, d, c) = (
                layouts.ground.clone(),
                layouts.melt.clone(),
                layouts.dab.clone(),
                layouts.compose.clone(),
            );
            Later::new(move || Pipes {
                ground: full(&gpu, "howl-ground", include_str!("ground.wgsl"), &g, GROUND),
                melt: full(&gpu, "howl-melt", include_str!("melt.wgsl"), &m, WAX),
                dab: dab_pipeline(&gpu, &d, false),
                scrape: dab_pipeline(&gpu, &d, true),
                compose: full(
                    &gpu,
                    "howl-compose",
                    include_str!("compose.wgsl"),
                    &c,
                    gpu.format,
                ),
            })
        };
        let sampler = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("howl"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            ..Default::default()
        });
        let blank = toy_kit::gpu::textures::Pixels {
            width: 1,
            height: 1,
            channels: 1,
            data: vec![0],
        };
        let sheet = words.unwrap_or(&blank);
        let wt = toy_kit::gpu::textures::Texture::from_pixels(gpu, "howl-words", sheet, false);
        let atlas = [sheet.width as f32, sheet.height as f32, 112.0];
        let u_ground = uniform(gpu, "howl-ground", 96);
        let u_melt = uniform(gpu, "howl-melt", 32);
        let u_dab = uniform(gpu, "howl-dab", 16);
        let u_compose = uniform(gpu, "howl-compose", 160);
        let dabs = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("howl-dabs"),
            size: (MOST * std::mem::size_of::<Dab>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let b_ground = bind(gpu, &layouts.ground, &u_ground, &[], None);
        let b_dab = bind(gpu, &layouts.dab, &u_dab, &[], None);
        let board = Board::new(gpu, &layouts, size, &u_melt, &u_compose, &wt.view, &sampler);
        Wax {
            pipes,
            layouts,
            sampler,
            words: wt.view,
            atlas,
            u_ground,
            u_melt,
            u_dab,
            u_compose,
            dabs,
            b_ground,
            b_dab,
            board,
            ground_due: true,
            size,
            frame: 0,
        }
    }

    pub fn ready(&mut self) -> bool {
        self.pipes.ready()
    }

    pub fn resize(&mut self, gpu: &Gpu, size: [u32; 2]) {
        if size == self.size {
            return;
        }
        self.size = size;
        self.board = Board::new(
            gpu,
            &self.layouts,
            size,
            &self.u_melt,
            &self.u_compose,
            &self.words,
            &self.sampler,
        );
        self.ground_due = true;
    }

    /// Paints the ground (once a size): `layout` its 16 numbers (layout.rs), `pad` a phone's own.
    pub fn ground(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        layout: [f32; 16],
        pad: bool,
    ) {
        let g = fit(self.size, GROUND_SIDE);
        let k = g[0] as f32 / self.size[0].max(1) as f32;
        let mut d = [0f32; 24];
        d[0] = g[0] as f32;
        d[1] = g[1] as f32;
        for (i, v) in layout.iter().enumerate() {
            // (positions and lengths are the screen's: the ground may be painted smaller; the flags not)
            d[4 + i] = if matches!(i, 7 | 13 | 14 | 15) {
                *v
            } else {
                v * k
            };
        }
        d[4 + 13] = if pad { 1.0 } else { 0.0 };
        gpu.queue
            .write_buffer(&self.u_ground, 0, bytemuck::cast_slice(&d));
        let p = self.pipes.wait();
        let mut rp = pass(enc, &self.board.ground, true);
        rp.set_pipeline(&p.ground);
        rp.set_bind_group(0, &self.b_ground, &[]);
        rp.draw(0..3, 0..1);
        drop(rp);
        self.ground_due = false;
    }

    /// One frame of the film: the last frame melted, then the strokes brushed on and the scrapes cut.
    pub fn frame(&mut self, gpu: &Gpu, enc: &mut wgpu::CommandEncoder, s: &Strokes, keep: f32) {
        self.frame = self.frame.wrapping_add(1);
        let b = &mut self.board;
        let (from, to) = (b.now, 1 - b.now);
        let ws = [b.wsize[0] as f32, b.wsize[1] as f32];
        let heat = if s.heat.is_finite() {
            s.heat.clamp(0.0, 4.0)
        } else {
            1.0
        };
        let m = [
            ws[0],
            ws[1],
            (self.frame % 997) as f32,
            keep,
            heat,
            ws[1] / 1080.0,
            0.0,
            0.0,
        ];
        gpu.queue
            .write_buffer(&self.u_melt, 0, bytemuck::cast_slice(&m));
        let k = ws[0] / self.size[0].max(1) as f32;
        gpu.queue.write_buffer(
            &self.u_dab,
            0,
            bytemuck::cast_slice(&[ws[0], ws[1], k, 0.0]),
        );
        let n = s.paint.len().min(MOST);
        let c = s.scrape.len().min(MOST - n);
        if n > 0 {
            gpu.queue
                .write_buffer(&self.dabs, 0, bytemuck::cast_slice(&s.paint[..n]));
        }
        if c > 0 {
            let at = (n * std::mem::size_of::<Dab>()) as u64;
            gpu.queue
                .write_buffer(&self.dabs, at, bytemuck::cast_slice(&s.scrape[..c]));
        }
        let p = self.pipes.wait();
        let mut rp = pass(enc, &b.wax[to], true);
        rp.set_pipeline(&p.melt);
        rp.set_bind_group(0, &b.melt[from], &[]);
        rp.draw(0..3, 0..1);
        if n + c > 0 {
            rp.set_bind_group(0, &self.b_dab, &[]);
            rp.set_vertex_buffer(0, self.dabs.slice(..));
        }
        if n > 0 {
            rp.set_pipeline(&p.dab);
            rp.draw(0..6, 0..n as u32);
        }
        if c > 0 {
            rp.set_pipeline(&p.scrape);
            rp.draw(0..6, n as u32..(n + c) as u32);
        }
        drop(rp);
        b.now = to;
    }

    /// The camera's look at the board, into `target`.
    #[allow(clippy::too_many_arguments)] // (the frame's every number, written together)
    pub fn compose(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        t: f32,
        pad: bool,
        motion: bool,
        cuts: &[Cut],
    ) {
        let b = &self.board;
        let mut d = [0f32; 40];
        d[0] = self.size[0] as f32;
        d[1] = self.size[1] as f32;
        d[2] = b.wsize[0] as f32;
        d[3] = b.wsize[1] as f32;
        d[4] = t % 1000.0;
        d[5] = if pad { 1.0 } else { 0.0 };
        d[6] = (self.frame % 997) as f32;
        d[7] = if motion { 1.0 } else { 0.0 };
        d[8] = self.atlas[0];
        d[9] = self.atlas[1];
        d[10] = self.atlas[2];
        for (i, c) in cuts.iter().take(3).enumerate() {
            let o = 12 + i * 8;
            d[o..o + 4].copy_from_slice(&c.at);
            d[o + 4] = c.row as f32;
            d[o + 6] = c.w;
            d[o + 7] = c.alpha;
        }
        gpu.queue
            .write_buffer(&self.u_compose, 0, bytemuck::cast_slice(&d));
        let p = self.pipes.wait();
        let mut rp = pass(enc, target, false);
        rp.set_pipeline(&p.compose);
        rp.set_bind_group(0, &b.compose[b.now], &[]);
        rp.draw(0..3, 0..1);
    }
}

impl Board {
    #[allow(clippy::too_many_arguments)] // (what a board is bound to, all made at once)
    fn new(
        gpu: &Gpu,
        l: &Layouts,
        size: [u32; 2],
        u_melt: &wgpu::Buffer,
        u_compose: &wgpu::Buffer,
        words: &wgpu::TextureView,
        s: &wgpu::Sampler,
    ) -> Board {
        let wsize = fit(size, WAX_SIDE);
        let ground = tex(gpu, "howl-ground", fit(size, GROUND_SIDE), GROUND);
        let wax = [
            tex(gpu, "howl-wax", wsize, WAX),
            tex(gpu, "howl-wax", wsize, WAX),
        ];
        let melt = [
            bind(gpu, &l.melt, u_melt, &[&wax[0]], Some(s)),
            bind(gpu, &l.melt, u_melt, &[&wax[1]], Some(s)),
        ];
        let compose = [
            bind(
                gpu,
                &l.compose,
                u_compose,
                &[&ground, &wax[0], words],
                Some(s),
            ),
            bind(
                gpu,
                &l.compose,
                u_compose,
                &[&ground, &wax[1], words],
                Some(s),
            ),
        ];
        Board {
            ground,
            wax,
            wsize,
            melt,
            compose,
            now: 0,
        }
    }
}
