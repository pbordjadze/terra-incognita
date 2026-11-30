//! The glass under the camera, the long way (glass.wgsl). Giersz painted his films on one board, cardboard
//! or a pane of glass, repainting it for each phase of the movement, photographing it, washing the drawing
//! off and painting the next ("maluję … robię zdjęcie, zmywam ten rysunek", SOURCES.md), one or two frames
//! a phase. So here there is one board of wet paint that is never cleared: each phase the last one is
//! wiped (not quite clean: its traces stay) and its wet paint dragged along the water's way, then this
//! phase's strokes are laid over it with a loaded brush; between phases the camera photographs the same
//! board, frame after frame, under its lamps.

use bytemuck::{Pod, Zeroable};
use toy_kit::Gpu;

/// The board's format: colour, and the paint's thickness in alpha (the strokes heap it up).
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
/// The most strokes a phase lays.
pub const MAX_SEGS: usize = 24_000;

/// One segment of a stroke (glass.wgsl's `S`).
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct Seg {
    /// its ends, board px
    pub ab: [f32; 4],
    /// half-widths at a and b, and the stroke's run (px) at a and b
    pub ws: [f32; 4],
    /// the paint, and how loaded the brush is
    pub color: [f32; 4],
    /// seed, the stroke's whole length (px), pickup of the wet paint under it, kind (0 brush, 1 knife, 2 dab, 3 smear)
    pub p: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug, Default)]
struct Uniform {
    size: [f32; 2],
    grid: [f32; 2],
    phase: f32,
    frame: f32,
    ppp: f32,
    flick: f32,
    board: [f32; 4],
    shot: [f32; 4],
}

/// The colour of the bare board: grey card, warm.
pub const BOARD: [f32; 3] = [0.56, 0.52, 0.45];

struct Board {
    view: wgpu::TextureView,
    _texture: wgpu::Texture,
    /// a bind group that reads this board
    bind: wgpu::BindGroup,
}

pub struct Glass {
    pub size: [u32; 2],
    pub ppp: f32,
    grid: [u32; 2],
    boards: [Board; 2],
    /// the board painted last (the one the camera photographs)
    now: usize,
    flow: wgpu::Texture,
    uniform: wgpu::Buffer,
    segs: wgpu::Buffer,
    smear: wgpu::RenderPipeline,
    brush: wgpu::RenderPipeline,
    shot: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    flow_view: wgpu::TextureView,
    /// fresh: nothing painted yet
    pub fresh: bool,
}

impl Glass {
    pub fn new(gpu: &Gpu, size: [u32; 2], ppp: f32, grid: [u32; 2]) -> Glass {
        let dev = &gpu.device;
        let shader = gpu.shader("maelstrom glass", include_str!("glass.wgsl"));
        let layout = bind_layout(dev);
        let [smear, shot, brush] = pipelines(gpu, &shader, &layout);
        let uniform = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("glass u"),
            size: std::mem::size_of::<Uniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let segs = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("glass strokes"),
            size: (MAX_SEGS * std::mem::size_of::<Seg>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let sampler = dev.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("glass"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            ..Default::default()
        });
        let flow = gpu.texture(&wgpu::TextureDescriptor {
            label: Some("glass flow"),
            size: wgpu::Extent3d {
                width: grid[0],
                height: grid[1],
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba32Float,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let flow_view = flow.create_view(&Default::default());
        let boards = [
            board(gpu, &layout, &uniform, &sampler, &flow_view, size),
            board(gpu, &layout, &uniform, &sampler, &flow_view, size),
        ];
        Glass {
            size,
            ppp,
            grid,
            boards,
            now: 0,
            flow,
            uniform,
            segs,
            smear,
            brush,
            shot,
            layout,
            sampler,
            flow_view,
            fresh: true,
        }
    }

    /// A new board for a new screen (the paint starts again).
    pub fn resize(&mut self, gpu: &Gpu, size: [u32; 2], ppp: f32) {
        if size == self.size && ppp == self.ppp {
            return;
        }
        self.size = size;
        self.ppp = ppp;
        self.boards = [
            board(
                gpu,
                &self.layout,
                &self.uniform,
                &self.sampler,
                &self.flow_view,
                size,
            ),
            board(
                gpu,
                &self.layout,
                &self.uniform,
                &self.sampler,
                &self.flow_view,
                size,
            ),
        ];
        self.fresh = true;
    }

    pub fn grid(&self) -> [u32; 2] {
        self.grid
    }

    fn write_uniform(&self, gpu: &Gpu, phase: f32, frame: f32, flick: f32, weave: f32) {
        let u = Uniform {
            size: [self.size[0] as f32, self.size[1] as f32],
            grid: [self.grid[0] as f32, self.grid[1] as f32],
            phase,
            frame,
            ppp: self.ppp,
            flick,
            board: [BOARD[0], BOARD[1], BOARD[2], 1.0],
            shot: [self.size[0] as f32, self.size[1] as f32, weave, 0.0],
        };
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::bytes_of(&u));
    }

    /// One phase: the last one wiped and dragged by `flow` (a cell each: where the paint came from, px,
    /// and the wipe), then `segs` painted over it. Its own encoder and submission, since the uniform is
    /// written for it.
    pub fn phase(&mut self, gpu: &Gpu, flow: &[[f32; 4]], segs: &[Seg], phase: u32) {
        let n = segs.len().min(MAX_SEGS);
        let cells = (self.grid[0] * self.grid[1]) as usize;
        if flow.len() >= cells {
            gpu.queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &self.flow,
                    mip_level: 0,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                bytemuck::cast_slice(&flow[..cells]),
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(self.grid[0] * 16),
                    rows_per_image: Some(self.grid[1]),
                },
                wgpu::Extent3d {
                    width: self.grid[0],
                    height: self.grid[1],
                    depth_or_array_layers: 1,
                },
            );
        }
        if n > 0 {
            gpu.queue
                .write_buffer(&self.segs, 0, bytemuck::cast_slice(&segs[..n]));
        }
        self.write_uniform(gpu, (phase % 4096) as f32, 0.0, 0.0, 0.0);
        let (from, to) = (self.now, 1 - self.now);
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        {
            let mut pass = begin(&mut enc, &self.boards[to].view, self.fresh, "glass phase");
            pass.set_bind_group(0, &self.boards[from].bind, &[]);
            if !self.fresh {
                pass.set_pipeline(&self.smear);
                pass.draw(0..3, 0..1);
            }
            if n > 0 {
                pass.set_pipeline(&self.brush);
                pass.set_vertex_buffer(0, self.segs.slice(..));
                pass.draw(0..6, 0..n as u32);
            }
        }
        gpu.queue.submit([enc.finish()]);
        self.now = to;
        self.fresh = false;
    }

    /// The camera's frame: the board as it is now, under the lamps.
    pub fn shoot(
        &self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        frame: u32,
        flick: f32,
    ) {
        self.write_uniform(gpu, 0.0, (frame % 4096) as f32, flick, 0.8 * self.ppp);
        let mut pass = begin(enc, target, false, "glass shot");
        pass.set_pipeline(&self.shot);
        pass.set_bind_group(0, &self.boards[self.now].bind, &[]);
        pass.draw(0..3, 0..1);
    }
}

fn entry(binding: u32, ty: wgpu::BindingType) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
        ty,
        count: None,
    }
}

fn board(
    gpu: &Gpu,
    layout: &wgpu::BindGroupLayout,
    uniform: &wgpu::Buffer,
    sampler: &wgpu::Sampler,
    flow: &wgpu::TextureView,
    size: [u32; 2],
) -> Board {
    let texture = gpu.texture(&wgpu::TextureDescriptor {
        label: Some("glass board"),
        size: wgpu::Extent3d {
            width: size[0].max(1),
            height: size[1].max(1),
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
    let view = texture.create_view(&Default::default());
    let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("glass board"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(&view),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::Sampler(sampler),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: wgpu::BindingResource::TextureView(flow),
            },
        ],
    });
    Board {
        view,
        _texture: texture,
        bind,
    }
}

fn begin<'a>(
    enc: &'a mut wgpu::CommandEncoder,
    view: &'a wgpu::TextureView,
    clear: bool,
    label: &str,
) -> wgpu::RenderPass<'a> {
    let b = BOARD;
    enc.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some(label),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view,
            resolve_target: None,
            depth_slice: None,
            ops: wgpu::Operations {
                load: if clear {
                    wgpu::LoadOp::Clear(wgpu::Color {
                        r: b[0] as f64,
                        g: b[1] as f64,
                        b: b[2] as f64,
                        a: 0.0,
                    })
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

/// The board's bindings: the uniform, a board to read, its sampler, the flow grid.
fn bind_layout(dev: &wgpu::Device) -> wgpu::BindGroupLayout {
    dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("glass"),
        entries: &[
            entry(
                0,
                wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
            ),
            entry(
                1,
                wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
            ),
            entry(
                2,
                wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
            ),
            entry(
                3,
                wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: false },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
            ),
        ],
    })
}

/// The three passes: the smear (wipe and drag), the shot (to the screen), the brush.
fn pipelines(
    gpu: &Gpu,
    shader: &wgpu::ShaderModule,
    layout: &wgpu::BindGroupLayout,
) -> [wgpu::RenderPipeline; 3] {
    let dev = &gpu.device;
    let pl = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("glass"),
        bind_group_layouts: &[Some(layout)],
        immediate_size: 0,
    });
    let full = |label: &str, fs: &str, format: wgpu::TextureFormat| {
        dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(label),
            layout: Some(&pl),
            vertex: wgpu::VertexState {
                module: shader,
                entry_point: Some("vs_full"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: shader,
                entry_point: Some(fs),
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
    };
    let smear = full("glass smear", "fs_smear", FORMAT);
    let shot = full("glass shot", "fs_shot", gpu.format);
    let attrs =
        wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4];
    // the paint goes over what is there; its thickness heaps up
    let blend = wgpu::BlendState {
        color: wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::SrcAlpha,
            dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
            operation: wgpu::BlendOperation::Add,
        },
        alpha: wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::One,
            dst_factor: wgpu::BlendFactor::One,
            operation: wgpu::BlendOperation::Add,
        },
    };
    let brush = dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("glass brush"),
        layout: Some(&pl),
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some("vs_brush"),
            buffers: &[Some(wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<Seg>() as u64,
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
            entry_point: Some("fs_brush"),
            targets: &[Some(wgpu::ColorTargetState {
                format: FORMAT,
                blend: Some(blend),
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: Default::default(),
        }),
        multiview_mask: None,
        cache: None,
    });
    [smear, shot, brush]
}
