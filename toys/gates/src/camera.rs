//! The animation stand's camera: the pieces lying on the stand (`cut::Stand`) drawn as engraved and
//! washed paper (`engrave.wgsl`), then shot onto colour reversal film and printed (`print.wgsl`). The
//! camera runs at 24 frames a second and the pieces move for every frame, one frame a move, as Jordan
//! animated; between frames the last one stays on the screen.

use crate::cut::{hash, Stand, Vert, MAX_IDX, MAX_VERTS};
use toy_kit::later::Later;
use toy_kit::Gpu;

/// Frames a second.
pub const HZ: f64 = 24.0;

struct Pipes {
    stand: wgpu::RenderPipeline,
    print: wgpu::RenderPipeline,
    blit: wgpu::RenderPipeline,
    stand_bgl: wgpu::BindGroupLayout,
    print_bgl: wgpu::BindGroupLayout,
}

fn pipes(gpu: Gpu) -> Pipes {
    let dev = &gpu.device;
    let uniform = |binding| wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    };
    let stand_bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("gates stand"),
        entries: &[uniform(0)],
    });
    let print_bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("gates print"),
        entries: &[
            uniform(0),
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 2,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                count: None,
            },
        ],
    });
    let engrave = gpu.shader("gates engrave", include_str!("engrave.wgsl"));
    let layout = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("gates stand"),
        bind_group_layouts: &[Some(&stand_bgl)],
        immediate_size: 0,
    });
    let attrs =
        wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x4, 3 => Float32x4];
    let stand = dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("gates stand"),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: &engrave,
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
            module: &engrave,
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
    let print_sh = gpu.shader("gates print", include_str!("print.wgsl"));
    let print = gpu.fullscreen_pipeline("gates print", &print_sh, &[&print_bgl], None);
    let blit = blit_pipe(&gpu, &print_bgl, &print_sh);
    Pipes {
        stand,
        print,
        blit,
        stand_bgl,
        print_bgl,
    }
}

fn blit_pipe(
    gpu: &Gpu,
    print_bgl: &wgpu::BindGroupLayout,
    print_sh: &wgpu::ShaderModule,
) -> wgpu::RenderPipeline {
    let dev = &gpu.device;
    let layout = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("gates blit"),
        bind_group_layouts: &[Some(print_bgl)],
        immediate_size: 0,
    });
    dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("gates blit"),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: print_sh,
            entry_point: Some("vs_main"),
            buffers: &[],
            compilation_options: Default::default(),
        },
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        fragment: Some(wgpu::FragmentState {
            module: print_sh,
            entry_point: Some("fs_blit"),
            targets: &[Some(wgpu::ColorTargetState {
                format: gpu.format,
                blend: None,
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: Default::default(),
        }),
        multiview_mask: None,
        cache: None,
    })
}

/// The screen-sized pictures: the stand as drawn, the print, and the bind groups that read them.
struct Frames {
    size: [u32; 2],
    scene: wgpu::TextureView,
    print: wgpu::TextureView,
    stand_bind: wgpu::BindGroup,
    print_bind: wgpu::BindGroup,
    blit_bind: wgpu::BindGroup,
}

pub struct Camera {
    gpu: Gpu,
    pipes: Later<Pipes>,
    frames: Option<Frames>,
    stand_u: wgpu::Buffer,
    print_u: wgpu::Buffer,
    verts: wgpu::Buffer,
    idx: wgpu::Buffer,
    count: u32,
    sampler: wgpu::Sampler,
    size: [u32; 2],
    ppp: f32,
    /// The frame last shot (None: shoot one).
    pub shot: Option<i64>,
}

/// What the lamps and the gate did to frame `d`: the lamps' colour and exposure, then the weave (px),
/// the flicker and a scratch's place.
pub struct Light {
    pub lamp: [f32; 4],
}

impl Camera {
    pub fn new(gpu: &Gpu, size: [u32; 2], ppp: f32) -> Camera {
        let g = gpu.clone();
        let buf = |label, size, usage| {
            gpu.buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size,
                usage: usage | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        Camera {
            gpu: gpu.clone(),
            pipes: Later::new(move || pipes(g)),
            frames: None,
            stand_u: buf("gates stand u", 16, wgpu::BufferUsages::UNIFORM),
            print_u: buf("gates print u", 48, wgpu::BufferUsages::UNIFORM),
            verts: buf(
                "gates verts",
                (MAX_VERTS * std::mem::size_of::<Vert>()) as u64,
                wgpu::BufferUsages::VERTEX,
            ),
            idx: buf("gates idx", (MAX_IDX * 4) as u64, wgpu::BufferUsages::INDEX),
            count: 0,
            sampler: gpu.device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("gates lin"),
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                address_mode_u: wgpu::AddressMode::MirrorRepeat,
                address_mode_v: wgpu::AddressMode::MirrorRepeat,
                ..Default::default()
            }),
            size,
            ppp,
            shot: None,
        }
    }

    pub fn ready(&mut self) -> bool {
        self.pipes.ready()
    }

    pub fn resize(&mut self, size: [u32; 2], ppp: f32) {
        self.size = [size[0].max(1), size[1].max(1)];
        self.ppp = ppp;
        self.shot = None;
    }

    fn frames(&mut self) -> &Frames {
        let stale = self.frames.as_ref().is_none_or(|f| f.size != self.size);
        if stale {
            let gpu = &self.gpu;
            let p = self.pipes.wait();
            let tex = |label| {
                gpu.texture(&wgpu::TextureDescriptor {
                    label: Some(label),
                    size: wgpu::Extent3d {
                        width: self.size[0],
                        height: self.size[1],
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: gpu.format,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                        | wgpu::TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                })
                .create_view(&Default::default())
            };
            let (scene, print) = (tex("gates scene"), tex("gates print"));
            let read = |view: &wgpu::TextureView| {
                gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("gates read"),
                    layout: &p.print_bgl,
                    entries: &[
                        wgpu::BindGroupEntry {
                            binding: 0,
                            resource: self.print_u.as_entire_binding(),
                        },
                        wgpu::BindGroupEntry {
                            binding: 1,
                            resource: wgpu::BindingResource::TextureView(view),
                        },
                        wgpu::BindGroupEntry {
                            binding: 2,
                            resource: wgpu::BindingResource::Sampler(&self.sampler),
                        },
                    ],
                })
            };
            let stand_bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("gates stand"),
                layout: &p.stand_bgl,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.stand_u.as_entire_binding(),
                }],
            });
            let (print_bind, blit_bind) = (read(&scene), read(&print));
            self.frames = Some(Frames {
                size: self.size,
                scene,
                print,
                stand_bind,
                print_bind,
                blit_bind,
            });
        }
        self.frames.as_ref().expect("made above")
    }

    /// The stand as it lies now, for the frame to come.
    pub fn load(&mut self, stand: &Stand) {
        let n = stand.idx.len().min(MAX_IDX);
        let nv = stand.verts.len().min(MAX_VERTS);
        if n == 0 || nv == 0 || stand.idx[..n].iter().any(|&i| i as usize >= nv) {
            self.count = 0;
            return;
        }
        let q = &self.gpu.queue;
        q.write_buffer(&self.verts, 0, bytemuck::cast_slice(&stand.verts[..nv]));
        // (an index buffer write must be a multiple of four bytes: u32s always are)
        q.write_buffer(&self.idx, 0, bytemuck::cast_slice(&stand.idx[..n]));
        self.count = n as u32;
    }

    /// Frame `d`: the stand shot and printed under `light`; `steady` stills the weave, flicker and
    /// scratches (Reduce Motion).
    pub fn shoot(&mut self, d: i64, light: &Light, steady: bool) {
        let size = [self.size[0] as f32, self.size[1] as f32];
        let ppp = self.ppp;
        let g = gate(d, ppp, size, steady);
        let dd = (d % 10_000) as f32;
        let gpu = self.gpu.clone();
        gpu.queue.write_buffer(
            &self.stand_u,
            0,
            bytemuck::cast_slice(&[size[0], size[1], ppp, dd]),
        );
        let pu: [f32; 12] = [
            size[0],
            size[1],
            ppp,
            dd,
            light.lamp[0],
            light.lamp[1],
            light.lamp[2],
            light.lamp[3],
            g[0],
            g[1],
            g[2],
            g[3],
        ];
        gpu.queue
            .write_buffer(&self.print_u, 0, bytemuck::cast_slice(&pu));
        let count = self.count;
        self.frames();
        let p = self.pipes.wait();
        let f = self.frames.as_ref().expect("made by frames()");
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        {
            let mut rp = pass(&mut enc, &f.scene, wgpu::LoadOp::Clear(wgpu::Color::WHITE));
            if count > 0 {
                rp.set_pipeline(&p.stand);
                rp.set_bind_group(0, &f.stand_bind, &[]);
                rp.set_vertex_buffer(0, self.verts.slice(..));
                rp.set_index_buffer(self.idx.slice(..), wgpu::IndexFormat::Uint32);
                rp.draw_indexed(0..count, 0, 0..1);
            }
        }
        {
            let mut rp = pass(&mut enc, &f.print, wgpu::LoadOp::Clear(wgpu::Color::BLACK));
            rp.set_pipeline(&p.print);
            rp.set_bind_group(0, &f.print_bind, &[]);
            rp.draw(0..3, 0..1);
        }
        gpu.queue.submit([enc.finish()]);
        self.shot = Some(d);
    }

    /// The last print, shown on `out`.
    pub fn show(&mut self, out: &wgpu::TextureView) {
        if self.shot.is_none() {
            return;
        }
        self.frames();
        let p = self.pipes.wait();
        let f = self.frames.as_ref().expect("made by frames()");
        let mut enc = self.gpu.device.create_command_encoder(&Default::default());
        {
            let mut rp = pass(&mut enc, out, wgpu::LoadOp::Clear(wgpu::Color::BLACK));
            rp.set_pipeline(&p.blit);
            rp.set_bind_group(0, &f.blit_bind, &[]);
            rp.draw(0..3, 0..1);
        }
        self.gpu.queue.submit([enc.finish()]);
    }
}

fn pass<'a>(
    enc: &'a mut wgpu::CommandEncoder,
    view: &'a wgpu::TextureView,
    load: wgpu::LoadOp<wgpu::Color>,
) -> wgpu::RenderPass<'a> {
    enc.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("gates"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view,
            resolve_target: None,
            depth_slice: None,
            ops: wgpu::Operations {
                load,
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    })
}

/// What the gate did to frame `d`: the weave (px), the flicker, a scratch's x (below 0 none).
fn gate(d: i64, ppp: f32, size: [f32; 2], steady: bool) -> [f32; 4] {
    if steady {
        return [0.0, 0.0, 0.0, -1.0];
    }
    let f = d as f32;
    let weave = [
        (hash(f, 1.0) - 0.5) * 0.7 * ppp + 0.4 * ppp * (f * 0.19).sin(),
        (hash(f, 2.0) - 0.5) * 1.0 * ppp,
    ];
    // the flicker kept to ±1.5%: a whole frame's brightness changing 24 times a second counts as a flash
    let flicker = (hash(f, 3.0) - 0.5) * 0.03;
    let run = (d / 48) as f32;
    let scratch = if hash(run, 4.0) < 0.2 {
        size[0] * (0.1 + 0.8 * hash(run, 5.0)) + (f * 0.3).sin() * 3.0 * ppp
    } else {
        -1.0
    };
    [weave[0], weave[1], flicker, scratch]
}
