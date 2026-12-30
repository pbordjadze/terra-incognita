//! The camera over the table: the papers as they lie (`cut::Stand`) photographed each frame. The pieces
//! are moved by hand twelve times a second (on twos, `lib.rs`); between moves the same placement is
//! shown again. *Ayam* was shot digitally, so there is no film's grain or gate here: only the papers.

use crate::cut::{Stand, Vert};
use toy_kit::Gpu;

pub struct Camera {
    pipe: toy_kit::later::Later<wgpu::RenderPipeline>,
    u: wgpu::Buffer,
    bind: wgpu::BindGroup,
    verts: Option<(wgpu::Buffer, u64)>,
    idx: Option<(wgpu::Buffer, u64)>,
    count: u32,
}

fn pipeline(gpu: &Gpu, bgl: &wgpu::BindGroupLayout) -> wgpu::RenderPipeline {
    let dev = &gpu.device;
    let shader = gpu.shader("mintea paper", include_str!("paper.wgsl"));
    let layout = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("mintea paper"),
        bind_group_layouts: &[Some(bgl)],
        immediate_size: 0,
    });
    let attrs =
        wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x4, 3 => Float32x4];
    dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("mintea paper"),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs_main"),
            buffers: &[Some(wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<Vert>() as u64,
                step_mode: wgpu::VertexStepMode::Vertex,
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

impl Camera {
    /// Whether the pipeline is made (for the toy's `warm`).
    pub fn ready(&mut self) -> bool {
        self.pipe.ready()
    }

    pub fn new(gpu: &Gpu) -> Camera {
        let dev = &gpu.device;
        let u = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("mintea paper u"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("mintea paper"),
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
            label: Some("mintea paper"),
            layout: &bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: u.as_entire_binding(),
            }],
        });
        let pipe = {
            let gpu = gpu.clone();
            toy_kit::later::Later::new(move || pipeline(&gpu, &bgl))
        };
        Camera {
            pipe,
            u,
            bind,
            verts: None,
            idx: None,
            count: 0,
        }
    }

    /// A buffer of at least `bytes`, kept and reused while it is big enough.
    fn room(
        gpu: &Gpu,
        slot: &mut Option<(wgpu::Buffer, u64)>,
        bytes: u64,
        usage: wgpu::BufferUsages,
    ) {
        if slot.as_ref().is_some_and(|(_, cap)| *cap >= bytes) {
            return;
        }
        let cap = bytes.next_power_of_two().max(4096);
        let b = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("mintea table mesh"),
            size: cap,
            usage: usage | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        *slot = Some((b, cap));
    }

    /// The papers as they lie now, ready to be photographed.
    pub fn place(&mut self, gpu: &Gpu, stand: &Stand) {
        self.count = 0;
        if stand.idx.is_empty() {
            return;
        }
        let vb = bytemuck::cast_slice::<Vert, u8>(&stand.verts);
        let ib = bytemuck::cast_slice::<u32, u8>(&stand.idx);
        Self::room(
            gpu,
            &mut self.verts,
            vb.len() as u64,
            wgpu::BufferUsages::VERTEX,
        );
        Self::room(
            gpu,
            &mut self.idx,
            ib.len() as u64,
            wgpu::BufferUsages::INDEX,
        );
        if let (Some((v, _)), Some((i, _))) = (&self.verts, &self.idx) {
            gpu.queue.write_buffer(v, 0, vb);
            gpu.queue.write_buffer(i, 0, ib);
            self.count = stand.idx.len() as u32;
        }
    }

    /// The frame: the table photographed onto `out` (cleared to the brown paper's shade first).
    pub fn shoot(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        out: &wgpu::TextureView,
        size: [u32; 2],
        ppp: f32,
    ) {
        gpu.queue.write_buffer(
            &self.u,
            0,
            bytemuck::cast_slice(&[size[0] as f32, size[1] as f32, ppp, 0.0]),
        );
        let pipe = self.pipe.wait();
        let mut rp = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("mintea table"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: out,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: 0.36,
                        g: 0.25,
                        b: 0.16,
                        a: 1.0,
                    }),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        if self.count > 0 {
            if let (Some((v, _)), Some((i, _))) = (&self.verts, &self.idx) {
                rp.set_pipeline(pipe);
                rp.set_bind_group(0, &self.bind, &[]);
                rp.set_vertex_buffer(0, v.slice(..));
                rp.set_index_buffer(i.slice(..), wgpu::IndexFormat::Uint32);
                rp.draw_indexed(0..self.count, 0, 0..1);
            }
        }
    }
}
