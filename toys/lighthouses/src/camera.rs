//! The rostrum camera over the stand: the pieces as they lie (`cut::Stand`), shaded by `paper.wgsl`
//! straight onto the frame. The pieces are moved twelve times a second (on twos, at the 24 frames of
//! 35 mm); each placement is shot once, into a layer the size of the screen, and that layer is shown on
//! every frame until the next (the paper's shading, every pixel's noise, costs only at 12 Hz).

use crate::cut::{Stand, Vert, MAX_VERTS};
use toy_kit::layer::Layer;
use toy_kit::Gpu;

/// Placements a second.
pub const HZ: f64 = 12.0;
const MAX_IDX: usize = MAX_VERTS * 3;

pub struct Camera {
    pipe: wgpu::RenderPipeline,
    ubuf: wgpu::Buffer,
    bind: wgpu::BindGroup,
    vbuf: wgpu::Buffer,
    ibuf: wgpu::Buffer,
    count: u32,
    /// The placement as shot, shown each frame, and which placement it holds (none: shoot it again).
    layer: Option<Layer>,
    held: Option<i64>,
}

impl Camera {
    pub fn new(gpu: &Gpu) -> Camera {
        let dev = &gpu.device;
        let shader = gpu.shader("lighthouses paper", include_str!("paper.wgsl"));
        let ubuf = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("paper u"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let vbuf = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("stand"),
            size: (MAX_VERTS * std::mem::size_of::<Vert>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let ibuf = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("stand idx"),
            size: (MAX_IDX * 4) as u64,
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("paper"),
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
            label: Some("paper"),
            layout: &bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: ubuf.as_entire_binding(),
            }],
        });
        let layout = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("paper"),
            bind_group_layouts: &[Some(&bgl)],
            immediate_size: 0,
        });
        let attrs = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x4, 3 => Float32x4];
        let pipe = dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("paper"),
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
        });
        Camera {
            pipe,
            ubuf,
            bind,
            vbuf,
            ibuf,
            count: 0,
            layer: None,
            held: None,
        }
    }

    /// The stand as it lies now, for the frames to come.
    pub fn load(&mut self, gpu: &Gpu, stand: &Stand) {
        self.held = None;
        let nv = stand.verts.len().min(MAX_VERTS);
        let mut ni = stand.idx.len().min(MAX_IDX);
        ni -= ni % 3;
        if nv == 0 || ni == 0 {
            self.count = 0;
            return;
        }
        gpu.queue
            .write_buffer(&self.vbuf, 0, bytemuck::cast_slice(&stand.verts[..nv]));
        gpu.queue
            .write_buffer(&self.ibuf, 0, bytemuck::cast_slice(&stand.idx[..ni]));
        self.count = ni as u32;
    }

    /// The stand shot onto `out` (`size` px, `drawing` the placement's number, for the grain): shot into
    /// the layer when it is a new placement (or a new size), then the layer laid on `out`.
    pub fn shoot(
        &mut self,
        gpu: &Gpu,
        out: &wgpu::TextureView,
        size: [u32; 2],
        ppp: f32,
        drawing: i64,
    ) {
        if self.layer.as_ref().map(|l| l.size) != Some(size) {
            self.layer = Some(Layer::new(gpu, size));
            self.held = None;
        }
        let Some(layer) = self.layer.as_ref() else {
            return;
        };
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        if self.held != Some(drawing) {
            self.held = Some(drawing);
            self.stand(gpu, &mut enc, &layer.view, size, ppp, drawing);
        }
        layer.composite(&mut enc, out);
        gpu.queue.submit([enc.finish()]);
    }

    /// The pieces as they lie, shaded, onto `out`.
    fn stand(
        &self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        out: &wgpu::TextureView,
        size: [u32; 2],
        ppp: f32,
        drawing: i64,
    ) {
        gpu.queue.write_buffer(
            &self.ubuf,
            0,
            bytemuck::cast_slice(&[
                size[0] as f32,
                size[1] as f32,
                ppp,
                (drawing % 10_000) as f32,
            ]),
        );
        {
            let mut rp = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("stand"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: out,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.03,
                            g: 0.04,
                            b: 0.08,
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
                rp.set_pipeline(&self.pipe);
                rp.set_bind_group(0, &self.bind, &[]);
                rp.set_vertex_buffer(0, self.vbuf.slice(..));
                rp.set_index_buffer(self.ibuf.slice(..), wgpu::IndexFormat::Uint32);
                rp.draw_indexed(0..self.count, 0, 0..1);
            }
        }
    }
}
