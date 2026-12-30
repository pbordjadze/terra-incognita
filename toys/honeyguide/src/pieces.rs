//! The set's pieces on the GPU: every piece of scrap on the table (a cut of tin, a strip of inner tube, a
//! length of wire, a bottle cap, a rag, a tuft of cotton wool) is one instance, its outline a distance
//! field and its stuff a material (`set.wgsl`), lit by the stand's lamp. Laid back to front into the frame
//! the camera takes; each piece's shadow goes down on what is behind it first.

use toy_kit::Gpu;

/// Outlines (`set.wgsl` › shape).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Shape {
    Ellipse = 0,
    Box = 1,
    /// a length of wire, a limb, a branch: along x, its radius the half height
    Rod = 2,
    /// a leaf, a wing, a feather: pointed at both ends
    Leaf = 3,
    /// a bottle cap, crimped round its rim
    Cap = 4,
    /// a cut of tin, snipped with shears: straight cuts at odd angles
    Shard = 5,
    /// pointing along +x
    Tri = 6,
    /// a tuft of cotton wool
    Tuft = 7,
}

/// Stuff (`set.wgsl` › stuff).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Mat {
    Paint = 0,
    Tin = 1,
    /// tin from a printed can: its bands of colour and lettering
    Can = 2,
    Rubber = 3,
    Wire = 4,
    Hessian = 5,
    /// a rag of printed cloth (a capulana's print)
    Cloth = 6,
    Cotton = 7,
    /// a scrap of orange cellophane over the lamp: the fire
    Cello = 8,
    Sponge = 9,
    Honey = 10,
    Wood = 11,
    Shadow = 12,
    /// a bottle cap's bare metal
    Metal = 13,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Piece {
    /// centre and half size (pixels)
    pub ch: [f32; 4],
    /// turn (radians), shape, stuff, seed
    pub misc: [f32; 4],
    pub col: [f32; 4],
    /// a second colour (a print's, rust's); its w a shape's own number (a box's rounding, a shadow's blur)
    pub col2: [f32; 4],
}

/// The most pieces a frame lays.
pub const MOST: usize = 6144;

#[derive(Default)]
pub struct Pieces {
    pub list: Vec<Piece>,
    /// how far out of focus the pieces laid now are (pixels): the lens's depth of field
    pub blur: f32,
}

impl Pieces {
    pub fn with_capacity(n: usize) -> Pieces {
        Pieces {
            list: Vec::with_capacity(n),
            blur: 0.0,
        }
    }

    pub fn clear(&mut self) {
        self.list.clear();
    }

    pub fn len(&self) -> usize {
        self.list.len()
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    #[allow(clippy::too_many_arguments)] // a piece is all of these, laid at once
    pub fn put(
        &mut self,
        c: [f64; 2],
        h: [f64; 2],
        rot: f64,
        shape: Shape,
        mat: Mat,
        seed: u32,
        col: [f32; 4],
        col2: [f32; 4],
    ) {
        if self.list.len() >= MOST
            || !(c[0].is_finite() && c[1].is_finite() && h[0].is_finite() && h[1].is_finite())
            || !rot.is_finite()
            || h[0] < 0.05
            || h[1] < 0.05
        {
            return;
        }
        self.list.push(Piece {
            ch: [c[0] as f32, c[1] as f32, h[0] as f32, h[1] as f32],
            misc: [
                rot as f32,
                shape as u32 as f32,
                mat as u32 as f32,
                (seed % 4096) as f32 + 4096.0 * (self.blur * 4.0).clamp(0.0, 255.0).floor(),
            ],
            col,
            col2,
        });
    }
}

/// The lamp over the stand, as the shader reads it.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Lamp {
    pub size: [f32; 2],
    /// where the light comes from (screen x right, y up), and how far a shadow falls (pixels)
    pub dir: [f32; 2],
    pub key: [f32; 4],
    pub fill: [f32; 4],
    /// the frame's number, pixels a point, the shadow's strength, 0
    pub p: [f32; 4],
}

pub struct PiecePass {
    buf: wgpu::Buffer,
    uniform: wgpu::Buffer,
    bind: wgpu::BindGroup,
    pipe: wgpu::RenderPipeline,
}

const WGSL: &str = include_str!("set.wgsl");

impl PiecePass {
    pub fn new(gpu: &Gpu) -> PiecePass {
        let dev = &gpu.device;
        let shader = gpu.shader("honeyguide set", WGSL);
        let uniform = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("honeyguide lamp"),
            size: std::mem::size_of::<Lamp>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("honeyguide lamp"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let bind = dev.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("honeyguide lamp"),
            layout: &bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            }],
        });
        let layout = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("honeyguide set"),
            bind_group_layouts: &[Some(&bgl)],
            immediate_size: 0,
        });
        let pipe = dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("honeyguide set"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Piece>() as u64,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4],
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
        });
        PiecePass {
            buf: gpu.buffer(&wgpu::BufferDescriptor {
                label: Some("honeyguide pieces"),
                size: (MOST * std::mem::size_of::<Piece>()) as u64,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
            uniform,
            bind,
            pipe,
        }
    }

    /// Clears `view` and lays every piece on it, in order.
    pub fn draw(
        &self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        lamp: &Lamp,
        p: &Pieces,
    ) {
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::bytes_of(lamp));
        let n = p.list.len().min(MOST);
        if n > 0 {
            gpu.queue
                .write_buffer(&self.buf, 0, bytemuck::cast_slice(&p.list[..n]));
        }
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("honeyguide set"),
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
        });
        if n > 0 {
            pass.set_pipeline(&self.pipe);
            pass.set_bind_group(0, &self.bind, &[]);
            pass.set_vertex_buffer(0, self.buf.slice(..));
            pass.draw(0..6, 0..n as u32);
        }
    }
}
