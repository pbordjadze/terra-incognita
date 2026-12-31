//! The rostrum: the pieces on the stand (`cut::Stand`) painted onto a card the size of the screen
//! (`card.wgsl`, into a `Layer`) each time they are moved, then the 16 mm camera's exposure of it and the
//! colour print (`print.wgsl`, a `Backdrop` over the layer), every frame with the exposure's own grain,
//! weave and flicker. Pieces are moved by hand between exposures, twelve times a second, each placement
//! shot twice (on twos), so the motion steps as stop-frame does.

use crate::cut::{Stand, Vert};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::later::Later;
use toy_kit::layer::Layer;
use toy_kit::Gpu;

/// Exposures a second, and placements a second (on twos).
pub const HZ: f64 = 24.0;
pub const MOVES: f64 = 12.0;

const PRINT: &str = include_str!("print.wgsl");

pub struct Camera {
    pipe: Later<wgpu::RenderPipeline>,
    ubuf: wgpu::Buffer,
    bind: wgpu::BindGroup,
    vbuf: Option<(wgpu::Buffer, usize)>,
    ibuf: Option<(wgpu::Buffer, usize)>,
    count: u32,
    layer: Layer,
    print: Backdrop,
    size: [u32; 2],
    ppp: f32,
}

fn buffer(gpu: &Gpu, label: &str, bytes: usize, usage: wgpu::BufferUsages) -> wgpu::Buffer {
    gpu.buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: bytes as u64,
        usage: usage | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

fn card_pipeline(gpu: &Gpu, bgl: &wgpu::BindGroupLayout) -> wgpu::RenderPipeline {
    let shader = gpu.shader("ringing card", include_str!("card.wgsl"));
    let layout = gpu
        .device
        .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("card"),
            bind_group_layouts: &[Some(bgl)],
            immediate_size: 0,
        });
    let attrs =
        wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x4, 3 => Float32x4];
    gpu.device
        .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("card"),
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
    /// Whether the print's pipeline is made (it is made on a thread of its own: `toy_kit::backdrop`).
    pub fn ready(&mut self) -> bool {
        self.print.ready() & self.pipe.ready()
    }

    pub fn new(gpu: &Gpu, size: [u32; 2], ppp: f32) -> Camera {
        let dev = &gpu.device;
        let ubuf = buffer(gpu, "card u", 16, wgpu::BufferUsages::UNIFORM);
        let bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("card"),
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
            label: Some("card"),
            layout: &bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: ubuf.as_entire_binding(),
            }],
        });
        // the card's pipeline is made on a thread of its own (the driver's compile is the slow part of opening)
        let pipe = {
            let (gpu, bgl) = (gpu.clone(), bgl.clone());
            Later::new(move || card_pipeline(&gpu, &bgl))
        };
        let layer = Layer::new(gpu, size);
        let print = Backdrop::textured(gpu, "ringing print", PRINT, &layer.view);
        Camera {
            pipe,
            ubuf,
            bind,
            vbuf: None,
            ibuf: None,
            count: 0,
            layer,
            print,
            size,
            ppp,
        }
    }

    pub fn resize(&mut self, gpu: &Gpu, size: [u32; 2], ppp: f32) {
        if size != self.size {
            self.layer = Layer::new(gpu, size);
            self.print = Backdrop::textured(gpu, "ringing print", PRINT, &self.layer.view);
            self.size = size;
        }
        self.ppp = ppp;
    }

    /// The stand as it lies now, painted onto the card.
    pub fn lay(&mut self, gpu: &Gpu, stand: &Stand) {
        self.count = 0;
        if stand.idx.is_empty() {
            return;
        }
        let vbytes = std::mem::size_of_val(stand.verts.as_slice());
        let ibytes = std::mem::size_of_val(stand.idx.as_slice());
        // the buffers grow to the largest stand and are kept: nothing is made per exposure
        if self.vbuf.as_ref().is_none_or(|(_, n)| *n < vbytes) {
            let n = (vbytes * 5 / 4).max(1 << 16);
            self.vbuf = Some((buffer(gpu, "stand", n, wgpu::BufferUsages::VERTEX), n));
        }
        if self.ibuf.as_ref().is_none_or(|(_, n)| *n < ibytes) {
            let n = (ibytes * 5 / 4).max(1 << 16);
            self.ibuf = Some((buffer(gpu, "stand idx", n, wgpu::BufferUsages::INDEX), n));
        }
        let (Some((v, _)), Some((i, _))) = (&self.vbuf, &self.ibuf) else {
            return;
        };
        gpu.queue
            .write_buffer(v, 0, bytemuck::cast_slice(&stand.verts));
        gpu.queue
            .write_buffer(i, 0, bytemuck::cast_slice(&stand.idx));
        self.count = stand.idx.len() as u32;
        let size = [self.size[0] as f32, self.size[1] as f32];
        gpu.queue.write_buffer(
            &self.ubuf,
            0,
            bytemuck::cast_slice(&[size[0], size[1], self.ppp, 0.0]),
        );
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        {
            let mut rp = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("stand"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.layer.view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.2,
                            g: 0.17,
                            b: 0.14,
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
            rp.set_pipeline(self.pipe.wait());
            rp.set_bind_group(0, &self.bind, &[]);
            rp.set_vertex_buffer(0, v.slice(..vbytes as u64));
            rp.set_index_buffer(i.slice(..ibytes as u64), wgpu::IndexFormat::Uint32);
            rp.draw_indexed(0..self.count, 0, 0..1);
        }
        gpu.queue.submit([enc.finish()]);
    }

    /// Exposure `e` of the card, printed onto `out`. `steady` stills the weave and flicker (Reduce Motion).
    pub fn shoot(
        &mut self,
        gpu: &Gpu,
        out: &wgpu::TextureView,
        size: [u32; 2],
        e: i64,
        steady: bool,
    ) {
        let f = e as f32;
        let k = if steady { 0.0 } else { 1.0 };
        let h = |a: f32, b: f32| crate::cut::hash(a, b) - 0.5;
        // the gate's weave (px) and the lamps' flicker, kept to ±1.5% so the frame never flashes
        let weave = [
            h(f, 1.0) * 0.9 * self.ppp * k + 0.4 * self.ppp * (f * 0.21).sin() * k,
            h(f, 2.0) * 1.1 * self.ppp * k,
        ];
        let flicker = 1.0 + h(f, 3.0) * 0.03 * k;
        let params = BackdropParams {
            time: 0.0,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                weave[0],
                weave[1],
                flicker,
                (e.rem_euclid(100_000)) as f32,
                self.ppp,
                if steady { 1.0 } else { 0.0 },
                0.0,
                0.0,
            ],
        };
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        self.print.render(gpu, &mut enc, out, size, &params);
        gpu.queue.submit([enc.finish()]);
    }
}
