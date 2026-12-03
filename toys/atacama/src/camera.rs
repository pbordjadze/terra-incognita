//! The animation stand's camera: the pieces on the stand (`cut::Stand`) drawn onto the white card
//! (`paper.wgsl`), then shot onto orthochromatic film and printed, tinted and toned (`print.wgsl`, on
//! `toy_kit::film`). The camera runs at 24 exposures a second, the speed of a sound film of 1931, and the
//! pieces are moved every second exposure (on twos, `lib.rs`), so each placement is shot twice with new
//! grain, new weave and new flicker. The flowers are coloured on the print through stencils (`stencil.rs`). (Lökbatan's camera, `toys/lokbatan/src/camera.rs`, copied.)

use crate::cut::{hash, Stand, Vert};
use toy_kit::film::Film;
use toy_kit::Gpu;
use wgpu::util::DeviceExt;

/// Exposures a second.
pub const HZ: f64 = 24.0;

pub struct Camera {
    pipe: wgpu::RenderPipeline,
    ubuf: wgpu::Buffer,
    bind: wgpu::BindGroup,
    mesh: Option<(wgpu::Buffer, wgpu::Buffer, u32)>,
    film: Film,
    stencil: crate::stencil::Stencil,
    size: [u32; 2],
    ppp: f32,
}

fn film(gpu: &Gpu, size: [u32; 2]) -> Film {
    // one cell a pixel: the film is grey, read at the screen's own resolution
    let short = size[0].min(size[1]).max(1) as f32;
    Film::new(
        gpu,
        "atacama print",
        include_str!("print.wgsl"),
        short,
        HZ,
        size,
    )
}

impl Camera {
    /// Whether the print's pipeline is made (for the toy's `warm`: `toy_kit::film` makes it on a thread).
    pub fn ready(&mut self) -> bool {
        self.film.ready()
    }

    pub fn new(gpu: &Gpu, size: [u32; 2], ppp: f32) -> Camera {
        let dev = &gpu.device;
        let shader = gpu.shader("atacama paper", include_str!("paper.wgsl"));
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
        Camera {
            pipe,
            ubuf,
            bind,
            mesh: None,
            film: film(gpu, size),
            stencil: crate::stencil::Stencil::new(gpu, size),
            size,
            ppp,
        }
    }

    pub fn resize(&mut self, gpu: &Gpu, size: [u32; 2], ppp: f32) {
        if size != self.size {
            self.film = film(gpu, size);
            self.stencil.resize(gpu, size);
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
        self.stencil.load(gpu, &stand.dye);
        if stand.idx.is_empty() {
            self.mesh = None;
            return;
        }
        let v = gpu
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("stand"),
                contents: bytemuck::cast_slice(&stand.verts),
                usage: wgpu::BufferUsages::VERTEX,
            });
        let i = gpu
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("stand idx"),
                contents: bytemuck::cast_slice(&stand.idx),
                usage: wgpu::BufferUsages::INDEX,
            });
        self.mesh = Some((v, i, stand.idx.len() as u32));
    }

    /// Exposure `d`: the stand shot and printed, then shown on `out`. `steady` stills the weave and the
    /// flicker (Reduce Motion).
    pub fn expose(&mut self, gpu: &Gpu, out: &wgpu::TextureView, d: i64, steady: bool) {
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
                        load: wgpu::LoadOp::Clear(wgpu::Color::WHITE),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            if let Some((v, i, n)) = &self.mesh {
                rp.set_pipeline(&self.pipe);
                rp.set_bind_group(0, &self.bind, &[]);
                rp.set_vertex_buffer(0, v.slice(..));
                rp.set_index_buffer(i.slice(..), wgpu::IndexFormat::Uint32);
                rp.draw_indexed(0..*n, 0, 0..1);
            }
        }
        self.film
            .read(gpu, &mut enc, d, gate(d, self.ppp, size, steady));
        self.stencil
            .colour(gpu, &mut enc, &self.film.scene, size, self.ppp, d);
        self.film.film(&mut enc, out);
        gpu.queue.submit([enc.finish()]);
    }
}

/// What the gate and the lamps did to exposure `d`: the weave (px), the flicker, a scratch's place.
fn gate(d: i64, ppp: f32, size: [f32; 2], steady: bool) -> [f32; 4] {
    if steady {
        return [0.0, 0.0, 0.0, -1.0];
    }
    let f = d as f32;
    let weave = [
        (hash(f, 1.0) - 0.5) * 0.9 * ppp + 0.5 * ppp * (f * 0.21).sin(),
        (hash(f, 2.0) - 0.5) * 1.2 * ppp,
    ];
    // the lamps' flicker kept to ±1.5%: at ±5% the whole frame's brightness, changing 24 times a
    // second, counted as flashes on the light sky (WCAG 2.3.1, toy_kit::flashes)
    let flicker = (hash(f, 3.0) - 0.5) * 0.03;
    // a scratch flicks past for a few frames now and then, wandering as the film rides in the gate
    // (held longer, it read as a seam in the picture)
    let run = (d / 5) as f32;
    let scratch = if hash(run, 4.0) < 0.06 {
        size[0] * (0.1 + 0.8 * hash(run, 5.0))
            + (f * 0.3).sin() * 4.0 * ppp
            + (hash(f, 7.0) - 0.5) * 3.0 * ppp
    } else {
        -1.0
    };
    [weave[0], weave[1], flicker, scratch]
}
