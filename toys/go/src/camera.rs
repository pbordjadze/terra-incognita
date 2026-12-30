//! The animation stand's camera (`toy_kit::film`): the pieces on the stand (`cut::Stand`) are drawn
//! onto the painted ground (`paper.wgsl`) and shot onto black-and-white film, then printed and tinted
//! as a silent print was (`print.wgsl`): amber by day, blue for night (the reader's dark appearance).
//! Exposures come 24 times a second; the pieces are laid again on every second one (on twos), or on
//! every one while a finger carries a stone, so the hand is never behind it.

use crate::cut::{hash, Stand, Vert, MAX_IDX, MAX_VERTS};
use toy_kit::film::Film;
use toy_kit::Gpu;

/// Exposures a second.
pub const HZ: f64 = 24.0;

pub struct Camera {
    pipe: wgpu::RenderPipeline,
    ubuf: wgpu::Buffer,
    bind: wgpu::BindGroup,
    /// The stand's corners and triangles: made once at their most, written each laying.
    vbuf: wgpu::Buffer,
    ibuf: wgpu::Buffer,
    count: u32,
    film: Film,
    size: [u32; 2],
    ppp: f32,
}

fn film(gpu: &Gpu, size: [u32; 2]) -> Film {
    let short = size[0].min(size[1]).max(1) as f32;
    Film::new(gpu, "go print", include_str!("print.wgsl"), short, HZ, size)
}

impl Camera {
    pub fn ready(&mut self) -> bool {
        self.film.ready()
    }

    pub fn new(gpu: &Gpu, size: [u32; 2], ppp: f32) -> Camera {
        let dev = &gpu.device;
        let shader = gpu.shader("go paper", include_str!("paper.wgsl"));
        let ubuf = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("paper u"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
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
        let attrs = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x4, 3 => Float32x2];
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
        Camera {
            pipe,
            ubuf,
            bind,
            vbuf,
            ibuf,
            count: 0,
            film: film(gpu, size),
            size,
            ppp,
        }
    }

    pub fn resize(&mut self, gpu: &Gpu, size: [u32; 2], ppp: f32) {
        if size != self.size {
            self.film = film(gpu, size);
            self.size = size;
        }
        self.ppp = ppp;
        self.film.drawn = None;
    }

    /// The exposure due at `t`, or None (the last print is shown on `out` meanwhile).
    pub fn due(&mut self, gpu: &Gpu, out: &wgpu::TextureView, t: f64) -> Option<i64> {
        self.film.next(gpu, out, t)
    }

    /// The stand as it lies now, for the exposures to come.
    pub fn load(&mut self, gpu: &Gpu, stand: &Stand) {
        let n = stand.idx.len().min(MAX_IDX);
        let v = stand.verts.len().min(MAX_VERTS);
        if n == 0 || v == 0 {
            self.count = 0;
            return;
        }
        gpu.queue
            .write_buffer(&self.vbuf, 0, bytemuck::cast_slice(&stand.verts[..v]));
        // (an index buffer's write must be a multiple of four bytes: u32s always are)
        gpu.queue
            .write_buffer(&self.ibuf, 0, bytemuck::cast_slice(&stand.idx[..n]));
        self.count = n as u32;
    }

    /// Exposure `d`: the stand shot and printed, then shown on `out`. `steady` stills the weave and the
    /// flicker (Reduce Motion); `night` prints it blue.
    pub fn expose(
        &mut self,
        gpu: &Gpu,
        out: &wgpu::TextureView,
        d: i64,
        steady: bool,
        night: bool,
    ) {
        let size = [self.size[0] as f32, self.size[1] as f32];
        gpu.queue.write_buffer(
            &self.ubuf,
            0,
            bytemuck::cast_slice(&[size[0], size[1], self.ppp, (d % 10_000) as f32]),
        );
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        {
            let mut rp = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("stand"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.film.scene,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.3,
                            g: 0.3,
                            b: 0.3,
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
        let mut a = gate(d, self.ppp, size, steady);
        if night {
            a[3] += NIGHT;
        }
        self.film.read(gpu, &mut enc, d, a);
        self.film.film(&mut enc, out);
        gpu.queue.submit([enc.finish()]);
    }
}

/// Added to the scratch's place to say the print is tinted for night (`print.wgsl` takes it off).
pub const NIGHT: f32 = 100_000.0;

/// What the gate and the lamps did to exposure `d`: the weave (px), the flicker, a scratch's place.
fn gate(d: i64, ppp: f32, size: [f32; 2], steady: bool) -> [f32; 4] {
    if steady {
        return [0.0, 0.0, 0.0, -1.0];
    }
    let f = d as f32;
    let weave = [
        (hash(f, 1.0) - 0.5) * 0.7 * ppp + 0.4 * ppp * (f * 0.21).sin(),
        (hash(f, 2.0) - 0.5) * 0.9 * ppp,
    ];
    // the lamps' flicker kept to ±1.5%, under what counts as flashing (WCAG 2.3.1, toy_kit::flashes)
    let flicker = (hash(f, 3.0) - 0.5) * 0.03;
    let run = (d / 40) as f32;
    let scratch = if hash(run, 4.0) < 0.2 {
        size[0] * (0.1 + 0.8 * hash(run, 5.0)) + (f * 0.3).sin() * 4.0 * ppp
    } else {
        -1.0
    };
    [weave[0], weave[1], flicker, scratch]
}
