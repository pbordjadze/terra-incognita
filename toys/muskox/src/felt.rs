//! The GPU side of the puppets (`felt.wgsl`): a frame's parts in one instanced draw, painter's order, over
//! the set. Its pipeline is made on a thread of its own (`Later`), as the set's is.

use toy_kit::later::Later;
use toy_kit::Gpu;

/// The kinds of part (`felt.wgsl`).
pub const FUR: f32 = 0.0;
pub const SMOOTH: f32 = 1.0;
pub const SHADOW: f32 = 2.0;
pub const ROD: f32 = 3.0;
pub const THREAD: f32 = 4.0;
pub const KNIT: f32 = 5.0;
pub const PUFF: f32 = 6.0;
pub const FELT: f32 = 7.0;
pub const BEAD: f32 = 8.0;

/// One part: an ellipse (`a` its centre, `r` its half-axes, `rot` their turn) or a rod from `a` to `b`
/// (`r` its radius at each end), in pixels; `col` straight RGBA; `p` the kind's own: hair length, seed,
/// horn (1) or a seam (felt), the horn's dark tip sooner; a string's x is 1 for wool.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, Debug, Default)]
pub struct Part {
    pub a: [f32; 2],
    pub b: [f32; 2],
    pub r: [f32; 2],
    pub rk: [f32; 2],
    pub col: [f32; 4],
    pub p: [f32; 4],
}

/// The nearest a part is drawn to the lens (m).
pub const NEAREST: f64 = 2.4;

/// The most parts a frame draws (more are left off).
pub const MOST: usize = 4096;

/// A frame's parts, each with its distance from the lens, sorted far to near before they are drawn.
#[derive(Default)]
pub struct Parts {
    pub list: Vec<(f32, Part)>,
    /// Shadows and kicked snow on the ground, drawn first, under every puppet.
    pub ground: Vec<Part>,
}

impl Parts {
    pub fn with_capacity(n: usize) -> Parts {
        Parts {
            list: Vec::with_capacity(n),
            ground: Vec::with_capacity(n / 4),
        }
    }
    pub fn clear(&mut self) {
        self.list.clear();
        self.ground.clear();
    }
    pub fn push(&mut self, depth: f64, p: Part) {
        // nothing comes nearer the lens than this: a puppet there would fill the frame
        if self.list.len() < MOST && depth.is_finite() && depth > NEAREST && finite(&p) {
            self.list.push((depth as f32, p));
        }
    }
    pub fn under(&mut self, p: Part) {
        if self.ground.len() < MOST / 4 && finite(&p) {
            self.ground.push(p);
        }
    }
    fn sort(&mut self) {
        self.list
            .sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    }
}

fn finite(p: &Part) -> bool {
    p.a.iter()
        .chain(&p.b)
        .chain(&p.r)
        .chain(&p.rk)
        .chain(&p.col)
        .chain(&p.p)
        .all(|v| v.is_finite())
}

/// The lamps the puppets are lit by (`felt.wgsl`'s uniform).
#[derive(Clone, Copy, Debug)]
pub struct Lamps {
    pub light: [f32; 3],
    pub key: [f32; 3],
    pub fill: [f32; 3],
}

pub struct Felt {
    buf: wgpu::Buffer,
    uniform: wgpu::Buffer,
    bind: wgpu::BindGroup,
    pipe: Later<wgpu::RenderPipeline>,
    staged: Vec<Part>,
}

const WGSL: &str = include_str!("felt.wgsl");

impl Felt {
    pub fn new(gpu: &Gpu) -> Felt {
        let dev = &gpu.device;
        let uniform = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("muskox felt"),
            size: 64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("muskox felt"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let bind = dev.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("muskox felt"),
            layout: &bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            }],
        });
        let pipe = {
            let gpu = gpu.clone();
            Later::new(move || pipeline(&gpu, &bgl))
        };
        Felt {
            buf: gpu.buffer(&wgpu::BufferDescriptor {
                label: Some("muskox parts"),
                size: (MOST * std::mem::size_of::<Part>()) as u64,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
            uniform,
            bind,
            pipe,
            staged: Vec::with_capacity(MOST),
        }
    }

    pub fn ready(&mut self) -> bool {
        self.pipe.ready()
    }

    /// Lays the frame's parts over `view` (of `size` px): the ground's first, then the puppets far to near.
    #[allow(clippy::too_many_arguments)] // the pass's target, its size, the lamps and the clock: one call a frame
    pub fn draw(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        size: [u32; 2],
        ppp: f64,
        t: f64,
        lamps: &Lamps,
        parts: &mut Parts,
    ) {
        parts.sort();
        self.staged.clear();
        self.staged.extend(parts.ground.iter().copied());
        self.staged.extend(parts.list.iter().map(|(_, p)| *p));
        self.staged.truncate(MOST);
        if self.staged.is_empty() {
            return;
        }
        let l = lamps;
        let u: [f32; 16] = [
            size[0] as f32,
            size[1] as f32,
            ppp as f32,
            (t % 1000.0) as f32,
            l.light[0],
            l.light[1],
            l.light[2],
            0.0,
            l.key[0],
            l.key[1],
            l.key[2],
            0.0,
            l.fill[0],
            l.fill[1],
            l.fill[2],
            0.0,
        ];
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::cast_slice(&u));
        gpu.queue
            .write_buffer(&self.buf, 0, bytemuck::cast_slice(&self.staged));
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("muskox felt"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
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
        pass.set_pipeline(self.pipe.wait());
        pass.set_bind_group(0, &self.bind, &[]);
        pass.set_vertex_buffer(0, self.buf.slice(..));
        pass.draw(0..6, 0..self.staged.len() as u32);
    }
}

fn pipeline(gpu: &Gpu, bgl: &wgpu::BindGroupLayout) -> wgpu::RenderPipeline {
    let dev = &gpu.device;
    let shader = gpu.shader("muskox felt", WGSL);
    let layout = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("muskox felt"),
        bind_group_layouts: &[Some(bgl)],
        immediate_size: 0,
    });
    dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("muskox felt"),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs_main"),
            buffers: &[Some(wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<Part>() as u64,
                step_mode: wgpu::VertexStepMode::Instance,
                attributes: &wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x2, 3 => Float32x2, 4 => Float32x4, 5 => Float32x4],
            })],
            compilation_options: Default::default(),
        },
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fs_main"),
            targets: &[Some(wgpu::ColorTargetState {
                format: gpu.format,
                blend: Some(Gpu::over()),
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: Default::default(),
        }),
        multiview_mask: None,
        cache: None,
    })
}
