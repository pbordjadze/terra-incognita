//! The stand's camera and the projector: the pieces on the stand (`stand::Stand`) shot onto the card
//! (`paper.wgsl`) whenever a new drawing is laid (twelve a second, on twos), then the hand-coloured print
//! of it shown every frame (`print.wgsl`), weaving, flickering and grained anew at the projector's 24.

use crate::stand::{Stand, Vert};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::Gpu;

/// The stand's texture: plain eight-bit numbers (grey, dye, sheen), never colour-managed.
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

pub struct Camera {
    pieces: wgpu::RenderPipeline,
    shadows: wgpu::RenderPipeline,
    ubuf: wgpu::Buffer,
    bind: wgpu::BindGroup,
    /// The stand's mesh buffers, kept and grown when a drawing needs more.
    verts: Option<(wgpu::Buffer, u64)>,
    idx: Option<(wgpu::Buffer, u64)>,
    sidx: Option<(wgpu::Buffer, u64)>,
    shot: wgpu::TextureView,
    print: Backdrop,
    size: [u32; 2],
}

fn shot_texture(gpu: &Gpu, size: [u32; 2]) -> wgpu::TextureView {
    gpu.texture(&wgpu::TextureDescriptor {
        label: Some("icejam stand"),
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
    })
    .create_view(&Default::default())
}

fn pipeline(
    gpu: &Gpu,
    layout: &wgpu::PipelineLayout,
    shader: &wgpu::ShaderModule,
    entry: &str,
    mask: wgpu::ColorWrites,
) -> wgpu::RenderPipeline {
    let attrs =
        wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x4, 3 => Float32x2];
    gpu.device
        .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(entry),
            layout: Some(layout),
            vertex: wgpu::VertexState {
                module: shader,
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
                module: shader,
                entry_point: Some(entry),
                targets: &[Some(wgpu::ColorTargetState {
                    format: FORMAT,
                    blend: Some(Gpu::over()),
                    write_mask: mask,
                })],
                compilation_options: Default::default(),
            }),
            multiview_mask: None,
            cache: None,
        })
}

impl Camera {
    pub fn new(gpu: &Gpu, size: [u32; 2]) -> Camera {
        let dev = &gpu.device;
        let shader = gpu.shader("icejam paper", include_str!("paper.wgsl"));
        let ubuf = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("icejam paper u"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("icejam paper"),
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
            label: Some("icejam paper"),
            layout: &bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: ubuf.as_entire_binding(),
            }],
        });
        let layout = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("icejam paper"),
            bind_group_layouts: &[Some(&bgl)],
            immediate_size: 0,
        });
        let pieces = pipeline(gpu, &layout, &shader, "fs_main", wgpu::ColorWrites::ALL);
        let shadows = pipeline(gpu, &layout, &shader, "fs_shadow", wgpu::ColorWrites::RED);
        let shot = shot_texture(gpu, size);
        let print = Backdrop::textured(gpu, "icejam print", include_str!("print.wgsl"), &shot);
        Camera {
            pieces,
            shadows,
            ubuf,
            bind,
            verts: None,
            idx: None,
            sidx: None,
            shot,
            print,
            size,
        }
    }

    /// Whether the print's pipeline is made (it is made on a thread of its own: toy_kit::backdrop).
    pub fn ready(&mut self) -> bool {
        self.print.ready()
    }

    pub fn resize(&mut self, gpu: &Gpu, size: [u32; 2]) {
        if size == self.size {
            return;
        }
        self.size = size;
        self.shot = shot_texture(gpu, size);
        self.print =
            Backdrop::textured(gpu, "icejam print", include_str!("print.wgsl"), &self.shot);
    }

    fn upload(
        gpu: &Gpu,
        slot: &mut Option<(wgpu::Buffer, u64)>,
        bytes: &[u8],
        usage: wgpu::BufferUsages,
    ) {
        let need = (bytes.len() as u64).max(16).next_multiple_of(4);
        let small = slot.as_ref().is_none_or(|(_, have)| *have < need);
        if small {
            let size = need.next_power_of_two();
            *slot = Some((
                gpu.buffer(&wgpu::BufferDescriptor {
                    label: Some("icejam stand mesh"),
                    size,
                    usage: usage | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                }),
                size,
            ));
        }
        if let Some((b, _)) = slot {
            let n = bytes.len() / 4 * 4;
            if n > 0 {
                gpu.queue.write_buffer(b, 0, &bytes[..n]);
            }
        }
    }

    /// Shoots the stand as it lies now: the next drawing.
    pub fn shoot(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        stand: &Stand,
        drawing: i64,
    ) {
        let size = [self.size[0] as f32, self.size[1] as f32];
        gpu.queue.write_buffer(
            &self.ubuf,
            0,
            bytemuck::cast_slice(&[size[0], size[1], stand.ppp, (drawing % 10_000) as f32]),
        );
        let any = !stand.verts.is_empty();
        if any {
            Camera::upload(
                gpu,
                &mut self.verts,
                bytemuck::cast_slice(&stand.verts),
                wgpu::BufferUsages::VERTEX,
            );
            Camera::upload(
                gpu,
                &mut self.idx,
                bytemuck::cast_slice(&stand.idx),
                wgpu::BufferUsages::INDEX,
            );
            Camera::upload(
                gpu,
                &mut self.sidx,
                bytemuck::cast_slice(&stand.sidx),
                wgpu::BufferUsages::INDEX,
            );
        }
        let mut rp = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("icejam stand"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &self.shot,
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
        let (Some((v, _)), Some((i, _)), Some((s, _))) = (&self.verts, &self.idx, &self.sidx)
        else {
            return;
        };
        if !any {
            return;
        }
        rp.set_bind_group(0, &self.bind, &[]);
        rp.set_vertex_buffer(0, v.slice(..));
        for l in &stand.layers {
            if l.shadows[1] > l.shadows[0] {
                rp.set_pipeline(&self.shadows);
                rp.set_index_buffer(s.slice(..), wgpu::IndexFormat::Uint32);
                rp.draw_indexed(l.shadows[0]..l.shadows[1], 0, 0..1);
            }
            if l.pieces[1] > l.pieces[0] {
                rp.set_pipeline(&self.pieces);
                rp.set_index_buffer(i.slice(..), wgpu::IndexFormat::Uint32);
                rp.draw_indexed(l.pieces[0]..l.pieces[1], 0, 0..1);
            }
        }
    }

    /// The print of the last drawing on `out`, for projector frame `frame`.
    pub fn project(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        out: &wgpu::TextureView,
        p: Projector,
    ) {
        let params = BackdropParams {
            time: p.time,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                (p.drawing % 997) as f32,
                p.ppp,
                p.iris,
                if p.steady { 0.0 } else { 1.0 },
                p.weave[0],
                p.weave[1],
                p.flicker,
                (p.frame % 1009) as f32,
            ],
        };
        self.print.render(gpu, enc, out, self.size, &params);
    }
}

/// What the projector does to one frame.
#[derive(Clone, Copy, Debug)]
pub struct Projector {
    pub time: f32,
    pub drawing: i64,
    pub frame: i64,
    pub ppp: f32,
    pub iris: f32,
    pub steady: bool,
    pub weave: [f32; 2],
    pub flicker: f32,
}

impl Projector {
    /// The gate's weave and the lamp's flicker for projector frame `frame` (stilled with Reduce Motion).
    pub fn gate(frame: i64, ppp: f32, steady: bool) -> ([f32; 2], f32) {
        if steady {
            return ([0.0, 0.0], 0.0);
        }
        let f = frame as f32;
        let h = crate::stand::hash;
        let weave = [
            (h(f, 1.0) - 0.5) * 0.8 * ppp + 0.4 * ppp * (f * 0.19).sin(),
            (h(f, 2.0) - 0.5) * 1.1 * ppp,
        ];
        // kept to ±1.5%: more, changing 24 times a second, counts as flashing (toy_kit::flashes)
        (weave, (h(f, 3.0) - 0.5) * 0.03)
    }
}
