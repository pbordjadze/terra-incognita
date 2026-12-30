//! The pen and the colourist: every drawn shape in the picture (the fishers, the net, the canoe, the palms'
//! leaves) is one instanced quad drawn by `brush.wgsl`, a capsule with one clean edge: the clear line
//! (`line`), or a shape's flat colour (`flat`, `dab`). A figure is drawn as the film's were: its line
//! first, a little wider than the shape, then the colour laid flat inside it (`form`).
//!
//! Its instance buffer is kept and grown, never made anew a frame.

use bytemuck::{Pod, Zeroable};
use toy_kit::Gpu;

const WGSL: &str = include_str!("brush.wgsl");

/// One stroke from `a` to `b` (pixels), half-wide `w[0]` at `a` and `w[1]` at `b`, its colour straight RGBA,
/// `k`: kind (0 flat, 1 liner, 2 dab), seed, dryness 0..1, bristle lanes.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct Stroke {
    pub a: [f32; 2],
    pub b: [f32; 2],
    pub w: [f32; 2],
    pub color: [f32; 4],
    pub k: [f32; 4],
}

pub struct Brush {
    pipeline: wgpu::RenderPipeline,
    bind: wgpu::BindGroup,
    uniform: wgpu::Buffer,
    buffer: wgpu::Buffer,
    cap: usize,
    pub strokes: Vec<Stroke>,
    seed: f32,
}

/// The cels' line: a deep brown-black.
pub const LINE: [f32; 4] = [0.09, 0.05, 0.04, 1.0];

pub fn shade(c: [f32; 4], k: f32) -> [f32; 4] {
    [c[0] * k, c[1] * k, c[2] * k, c[3]]
}

impl Brush {
    pub fn new(gpu: &Gpu, format: wgpu::TextureFormat) -> Brush {
        let dev = &gpu.device;
        let shader = gpu.shader("seine brush", WGSL);
        let uniform = dev.create_buffer(&wgpu::BufferDescriptor {
            label: Some("seine brush u"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("seine brush"),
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
            label: Some("seine brush"),
            layout: &bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            }],
        });
        let layout = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("seine brush"),
            bind_group_layouts: &[Some(&bgl)],
            immediate_size: 0,
        });
        let attrs = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x2, 3 => Float32x4, 4 => Float32x4];
        let pipeline = dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("seine brush"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Stroke>() as u64,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &attrs,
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
                    format,
                    blend: Some(Gpu::over()),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            multiview_mask: None,
            cache: None,
        });
        let cap = 1024;
        Brush {
            pipeline,
            bind,
            uniform,
            buffer: Brush::make(gpu, cap),
            cap,
            strokes: Vec::with_capacity(cap),
            seed: 1.0,
        }
    }

    fn make(gpu: &Gpu, cap: usize) -> wgpu::Buffer {
        gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("seine strokes"),
            size: (cap * std::mem::size_of::<Stroke>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    fn next_seed(&mut self) -> f32 {
        self.seed = (self.seed * std::f32::consts::GOLDEN_RATIO + 0.371).fract() * 97.0;
        self.seed
    }

    /// A flat brush's stroke, `dry` 0 (loaded) to 1 (running out by its end).
    pub fn flat(&mut self, a: [f32; 2], b: [f32; 2], w: [f32; 2], color: [f32; 4], dry: f32) {
        let s = self.next_seed();
        let lanes = (w[0].max(w[1]) * 0.55).clamp(4.0, 22.0);
        self.strokes.push(Stroke {
            a,
            b,
            w,
            color,
            k: [0.0, s, dry, lanes],
        });
    }

    /// A round liner's line, `w` half-wide.
    pub fn line(&mut self, a: [f32; 2], b: [f32; 2], w: f32, color: [f32; 4]) {
        let s = self.next_seed();
        self.strokes.push(Stroke {
            a,
            b,
            w: [w, w],
            color,
            k: [1.0, s, 0.0, 0.0],
        });
    }

    /// A dab, from `a` to `b` (a short touch).
    pub fn dab(&mut self, a: [f32; 2], b: [f32; 2], w: f32, color: [f32; 4]) {
        let s = self.next_seed();
        self.strokes.push(Stroke {
            a,
            b,
            w: [w, w],
            color,
            k: [2.0, s, 0.0, 0.0],
        });
    }

    /// A limb or a body as a cel is drawn: the clear line (`ink` wide) traced round it, the colour laid
    /// flat inside. `w` half-widths at the two ends.
    pub fn form(&mut self, a: [f32; 2], b: [f32; 2], w: [f32; 2], color: [f32; 4], ink: f32) {
        let k = ink.max(0.6);
        self.line_tapered(
            a,
            b,
            [w[0] + k, w[1] + k],
            [LINE[0], LINE[1], LINE[2], color[3]],
        );
        self.fill(a, b, w, color);
    }

    /// A shape's colour alone, flat (a cel's), half-wide `w` at its ends.
    pub fn fill(&mut self, a: [f32; 2], b: [f32; 2], w: [f32; 2], color: [f32; 4]) {
        let s = self.next_seed();
        self.strokes.push(Stroke {
            a,
            b,
            w,
            color,
            k: [0.0, s, 0.0, 0.0],
        });
    }

    /// A décor's element: its line in a darker shade of its own colour, the gouache laid inside.
    pub fn decor(&mut self, a: [f32; 2], b: [f32; 2], w: [f32; 2], color: [f32; 4], ink: f32) {
        let k = ink.max(0.5);
        self.line_tapered(a, b, [w[0] + k, w[1] + k], shade(color, 0.55));
        let s = self.next_seed();
        self.strokes.push(Stroke {
            a,
            b,
            w,
            color,
            k: [0.0, s, 1.0, 0.0],
        });
    }

    /// A liner line whose width runs from one end to the other.
    pub fn line_tapered(&mut self, a: [f32; 2], b: [f32; 2], w: [f32; 2], color: [f32; 4]) {
        let s = self.next_seed();
        self.strokes.push(Stroke {
            a,
            b,
            w,
            color,
            k: [1.0, s, 0.0, 0.0],
        });
    }

    /// Draws (and forgets) the strokes into `view`; `clear` clears it first. `boil` moves the strokes'
    /// bristles from one drawing to the next.
    pub fn render(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        size: [u32; 2],
        clear: Option<wgpu::Color>,
        boil: f32,
    ) {
        if self.strokes.len() > self.cap {
            self.cap = self.strokes.len().next_power_of_two();
            self.buffer = Brush::make(gpu, self.cap);
        }
        gpu.queue.write_buffer(
            &self.uniform,
            0,
            bytemuck::cast_slice(&[size[0] as f32, size[1] as f32, boil, 0.0]),
        );
        if !self.strokes.is_empty() {
            gpu.queue
                .write_buffer(&self.buffer, 0, bytemuck::cast_slice(&self.strokes));
        }
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("seine brush"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: match clear {
                        Some(c) => wgpu::LoadOp::Clear(c),
                        None => wgpu::LoadOp::Load,
                    },
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        if !self.strokes.is_empty() {
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.bind, &[]);
            pass.set_vertex_buffer(0, self.buffer.slice(..));
            pass.draw(0..6, 0..self.strokes.len() as u32);
        }
        drop(pass);
        self.strokes.clear();
        self.seed = 1.0;
    }
}
