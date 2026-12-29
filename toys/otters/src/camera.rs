//! The animation camera: the background painting (`slough.wgsl`, painted once a size), each drawing's cels
//! laid over it (`cel.wgsl`), and the whole shot and printed in Cinecolor's two dyes (`print.wgsl`) every
//! frame, the grain and the gate's weave new at each of the camera's 24 exposures a second.

use crate::cel::{Cels, Vert, MAX_VERTS};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::Gpu;

/// Exposures a second.
pub const HZ: f64 = 24.0;

pub struct Camera {
    pipe: wgpu::RenderPipeline,
    ubuf: wgpu::Buffer,
    bind: wgpu::BindGroup,
    vbuf: wgpu::Buffer,
    ibuf: wgpu::Buffer,
    count: u32,
    painting: Layer,
    scene: Layer,
    slough: Backdrop,
    print: Backdrop,
    painted: bool,
    size: [u32; 2],
    ppp: f32,
    /// The channel runs down the screen (else across).
    down: bool,
    bank: f32,
}

fn print(gpu: &Gpu, scene: &Layer) -> Backdrop {
    Backdrop::textured(gpu, "otters print", include_str!("print.wgsl"), &scene.view)
}

impl Camera {
    pub fn new(gpu: &Gpu, size: [u32; 2], ppp: f32) -> Camera {
        let dev = &gpu.device;
        let shader = gpu.shader("otters cel", include_str!("cel.wgsl"));
        let ubuf = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("cel u"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let vbuf = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("cels"),
            size: (MAX_VERTS * std::mem::size_of::<Vert>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let ibuf = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("cels idx"),
            size: (MAX_VERTS * 3 * 4) as u64,
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("cel"),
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
            label: Some("cel"),
            layout: &bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: ubuf.as_entire_binding(),
            }],
        });
        let layout = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("cel"),
            bind_group_layouts: &[Some(&bgl)],
            immediate_size: 0,
        });
        let attrs = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x4];
        let pipe = dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("cel"),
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
        let painting = Layer::new(gpu, size);
        let scene = Layer::new(gpu, size);
        let print = print(gpu, &scene);
        Camera {
            pipe,
            ubuf,
            bind,
            vbuf,
            ibuf,
            count: 0,
            painting,
            scene,
            slough: Backdrop::new(gpu, "otters slough", include_str!("slough.wgsl")),
            print,
            painted: false,
            size,
            ppp,
            down: size[1] >= size[0],
            bank: 0.0,
        }
    }

    /// Whether the painting's and the print's pipelines are made (`Toy::warm`).
    pub fn ready(&mut self) -> bool {
        self.slough.ready() & self.print.ready()
    }

    pub fn resize(&mut self, gpu: &Gpu, size: [u32; 2], ppp: f32) {
        if size != self.size {
            self.painting = Layer::new(gpu, size);
            self.scene = Layer::new(gpu, size);
            self.print = print(gpu, &self.scene);
            self.size = size;
        }
        self.ppp = ppp;
        self.down = size[1] >= size[0];
        self.painted = false;
    }

    /// Where the banks are: their width in pixels (`scene.rs` keeps the otters clear of them).
    pub fn set_bank(&mut self, px: f32) {
        if (px - self.bank).abs() > 0.5 {
            self.bank = px;
            self.painted = false;
        }
    }

    /// A new drawing's cels, laid over the painting.
    pub fn load(&mut self, gpu: &Gpu, cels: &Cels) {
        let n = cels.idx.len().min(MAX_VERTS * 3);
        if cels.verts.is_empty() || n == 0 {
            self.count = 0;
            return;
        }
        gpu.queue
            .write_buffer(&self.vbuf, 0, bytemuck::cast_slice(&cels.verts));
        gpu.queue
            .write_buffer(&self.ibuf, 0, bytemuck::cast_slice(&cels.idx[..n]));
        self.count = n as u32;
        let size = [self.size[0] as f32, self.size[1] as f32];
        gpu.queue.write_buffer(
            &self.ubuf,
            0,
            bytemuck::cast_slice(&[size[0], size[1], self.ppp, 0.0]),
        );
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        if !self.painted {
            let p = BackdropParams {
                p: [
                    self.bank,
                    if self.down { 1.0 } else { 0.0 },
                    0.0,
                    0.0,
                    0.0,
                    0.0,
                    0.0,
                    0.0,
                ],
                ..Default::default()
            };
            self.slough
                .render(gpu, &mut enc, &self.painting.view, self.size, &p);
            self.painted = true;
        }
        self.painting.composite(&mut enc, &self.scene.view);
        {
            let mut rp = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("cels"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.scene.view,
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
            rp.set_pipeline(&self.pipe);
            rp.set_bind_group(0, &self.bind, &[]);
            rp.set_vertex_buffer(0, self.vbuf.slice(..));
            rp.set_index_buffer(self.ibuf.slice(..), wgpu::IndexFormat::Uint32);
            rp.draw_indexed(0..self.count, 0, 0..1);
        }
        gpu.queue.submit([enc.finish()]);
    }

    /// Exposure `d` printed onto `out`. `steady` stills the weave and the flicker (Reduce Motion).
    pub fn expose(&mut self, gpu: &Gpu, out: &wgpu::TextureView, d: i64, steady: bool) {
        let f = (d % 10_000) as f32;
        let k = self.ppp;
        let h = |a: f32, b: f32| {
            let x = (a * 127.1 + b * 311.7).sin() * 43_758.547;
            x - x.floor()
        };
        let (weave, flicker) = if steady {
            ([0.0, 0.0], 0.0)
        } else {
            (
                [
                    (h(f, 1.0) - 0.5) * 0.7 * k,
                    (h(f, 2.0) - 0.5) * 0.9 * k + 0.3 * k * (f * 0.21).sin(),
                ],
                // kept to ±1.2%: a whole frame's brightness changing 24 times a second counts as flashes
                (h(f, 3.0) - 0.5) * 0.024,
            )
        };
        let p = BackdropParams {
            time: f,
            p: [weave[0], weave[1], 0.7 * k, f, flicker, 0.0, 0.0, 0.0],
            ..Default::default()
        };
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        self.print.render(gpu, &mut enc, out, self.size, &p);
        gpu.queue.submit([enc.finish()]);
    }
}
