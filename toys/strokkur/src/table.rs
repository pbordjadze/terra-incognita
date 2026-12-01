//! The animation table and its camera: a lamp under frosted glass, the cut pieces laid on the glass, and a
//! camera above that takes one frame each time the pieces have been moved (24 a second, as Ōfuji shot). Each
//! frame is shot into `shot` once (`shoot`) and shown on every display frame until the next (`show`), so the
//! phone's 60 or 120 Hz shows the film's 24 as a projector does.
//!
//! The table itself is a texture of what light gets through (`tab`): cleared to bare lamp, each piece multiplies
//! in its colour (stacked cellophane multiplies, so two blues make a deeper blue, and blue on amber makes green),
//! and paraffin paper adds its milkiness to the alpha (`table.wgsl`).

use crate::cut::{Cuts, V};
use toy_kit::Gpu;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct U {
    size: [f32; 2],
    ppp: f32,
    frame: f32,
    a: [f32; 4],
}

/// How a frame is shot: the gate's weave (px), the lamp's flicker this frame, the frame's number (its grain).
#[derive(Clone, Copy, Default)]
pub struct Shot {
    pub weave: [f32; 2],
    pub flicker: f32,
    pub frame: f32,
}

struct Targets {
    tab: wgpu::TextureView,
    shot: wgpu::TextureView,
    camera_bind: wgpu::BindGroup,
    show_bind: wgpu::BindGroup,
    size: [u32; 2],
}

pub struct Table {
    piece_pipe: wgpu::RenderPipeline,
    card_pipe: wgpu::RenderPipeline,
    camera_pipe: wgpu::RenderPipeline,
    show_pipe: wgpu::RenderPipeline,
    piece_bind: wgpu::BindGroup,
    camera_layout: wgpu::BindGroupLayout,
    show_layout: wgpu::BindGroupLayout,
    ubuf: wgpu::Buffer,
    sampler: wgpu::Sampler,
    vbuf: Option<(wgpu::Buffer, u64)>,
    ibuf: Option<(wgpu::Buffer, u64)>,
    targets: Option<Targets>,
    ppp: f32,
}

const TAB: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

fn entry(
    binding: u32,
    vis: wgpu::ShaderStages,
    ty: wgpu::BindingType,
) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: vis,
        ty,
        count: None,
    }
}

fn tex_ty(filterable: bool) -> wgpu::BindingType {
    wgpu::BindingType::Texture {
        sample_type: wgpu::TextureSampleType::Float { filterable },
        view_dimension: wgpu::TextureViewDimension::D2,
        multisampled: false,
    }
}

const UNIFORM: wgpu::BindingType = wgpu::BindingType::Buffer {
    ty: wgpu::BufferBindingType::Uniform,
    has_dynamic_offset: false,
    min_binding_size: None,
};

fn pipeline(
    gpu: &Gpu,
    label: &str,
    shader: &wgpu::ShaderModule,
    layout: &wgpu::BindGroupLayout,
    (vs, fs): (&str, &str),
    buffers: &[Option<wgpu::VertexBufferLayout>],
    target: wgpu::ColorTargetState,
) -> wgpu::RenderPipeline {
    let pl = gpu
        .device
        .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some(label),
            bind_group_layouts: &[Some(layout)],
            immediate_size: 0,
        });
    gpu.device
        .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(label),
            layout: Some(&pl),
            vertex: wgpu::VertexState {
                module: shader,
                entry_point: Some(vs),
                buffers,
                compilation_options: Default::default(),
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: shader,
                entry_point: Some(fs),
                targets: &[Some(target)],
                compilation_options: Default::default(),
            }),
            multiview_mask: None,
            cache: None,
        })
}

/// The pieces' two pipelines: the coloured and paraffin pieces, and the black card.
fn piece_pipes(
    gpu: &Gpu,
    shader: &wgpu::ShaderModule,
    piece_layout: &wgpu::BindGroupLayout,
) -> (wgpu::RenderPipeline, wgpu::RenderPipeline) {
    let attrs = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x2, 3 => Float32x3, 4 => Float32x2, 5 => Float32];
    let vlayout = wgpu::VertexBufferLayout {
        array_stride: std::mem::size_of::<V>() as u64,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &attrs,
    };
    // stacked pieces multiply what gets through; paraffin's milk adds up
    let multiply = wgpu::BlendState {
        color: wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::Zero,
            dst_factor: wgpu::BlendFactor::Src,
            operation: wgpu::BlendOperation::Add,
        },
        alpha: wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::One,
            dst_factor: wgpu::BlendFactor::One,
            operation: wgpu::BlendOperation::Add,
        },
    };
    let piece_pipe = pipeline(
        gpu,
        "strokkur pieces",
        shader,
        piece_layout,
        ("vs_piece", "fs_piece"),
        &[Some(vlayout.clone())],
        wgpu::ColorTargetState {
            format: TAB,
            blend: Some(multiply),
            write_mask: wgpu::ColorWrites::ALL,
        },
    );
    // card: its colour multiplies as any piece's; and what it covers loses its milk
    let card = wgpu::BlendState {
        color: multiply.color,
        alpha: wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::Zero,
            dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
            operation: wgpu::BlendOperation::Add,
        },
    };
    let card_pipe = pipeline(
        gpu,
        "strokkur card",
        shader,
        piece_layout,
        ("vs_piece", "fs_piece"),
        &[Some(vlayout.clone())],
        wgpu::ColorTargetState {
            format: TAB,
            blend: Some(card),
            write_mask: wgpu::ColorWrites::ALL,
        },
    );
    (piece_pipe, card_pipe)
}

impl Table {
    pub fn new(gpu: &Gpu) -> Table {
        let shader = gpu.shader("strokkur table", include_str!("table.wgsl"));
        let dev = &gpu.device;
        let vf = wgpu::ShaderStages::VERTEX_FRAGMENT;
        let fr = wgpu::ShaderStages::FRAGMENT;
        let piece_layout = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("strokkur pieces"),
            entries: &[entry(0, vf, UNIFORM)],
        });
        let camera_layout = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("strokkur camera"),
            entries: &[
                entry(0, vf, UNIFORM),
                entry(1, fr, tex_ty(true)),
                entry(
                    2,
                    fr,
                    wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                ),
            ],
        });
        let show_layout = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("strokkur show"),
            entries: &[entry(3, fr, tex_ty(false))],
        });
        let ubuf = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("strokkur u"),
            size: std::mem::size_of::<U>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let piece_bind = dev.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("strokkur pieces"),
            layout: &piece_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: ubuf.as_entire_binding(),
            }],
        });
        let (piece_pipe, card_pipe) = piece_pipes(gpu, &shader, &piece_layout);
        let plain = |format| wgpu::ColorTargetState {
            format,
            blend: None,
            write_mask: wgpu::ColorWrites::ALL,
        };
        let camera_pipe = pipeline(
            gpu,
            "strokkur camera",
            &shader,
            &camera_layout,
            ("vs_full", "fs_camera"),
            &[],
            plain(gpu.format),
        );
        let show_pipe = pipeline(
            gpu,
            "strokkur show",
            &shader,
            &show_layout,
            ("vs_full", "fs_show"),
            &[],
            plain(gpu.format),
        );
        let sampler = dev.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            ..Default::default()
        });
        Table {
            piece_pipe,
            card_pipe,
            camera_pipe,
            show_pipe,
            piece_bind,
            camera_layout,
            show_layout,
            ubuf,
            sampler,
            vbuf: None,
            ibuf: None,
            targets: None,
            ppp: 1.0,
        }
    }

    fn targets(&mut self, gpu: &Gpu, size: [u32; 2]) {
        if self.targets.as_ref().is_some_and(|t| t.size == size) {
            return;
        }
        let make = |label, format, usage| {
            gpu.texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size: wgpu::Extent3d {
                    width: size[0].max(1),
                    height: size[1].max(1),
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage,
                view_formats: &[],
            })
            .create_view(&Default::default())
        };
        let use_ = wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING;
        let tab = make("strokkur table", TAB, use_);
        let shot = make("strokkur shot", gpu.format, use_);
        let camera_bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("strokkur camera"),
            layout: &self.camera_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.ubuf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&tab),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        });
        let show_bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("strokkur show"),
            layout: &self.show_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 3,
                resource: wgpu::BindingResource::TextureView(&shot),
            }],
        });
        self.targets = Some(Targets {
            tab,
            shot,
            camera_bind,
            show_bind,
            size,
        });
    }

    fn upload(&mut self, gpu: &Gpu, cuts: &Cuts) {
        let vb = bytemuck::cast_slice::<V, u8>(&cuts.v);
        let mut all = Vec::with_capacity(cuts.i.len() + cuts.card.len());
        all.extend_from_slice(&cuts.i);
        all.extend_from_slice(&cuts.card);
        let ib = bytemuck::cast_slice::<u32, u8>(&all);
        let grow = |slot: &mut Option<(wgpu::Buffer, u64)>, bytes: &[u8], usage, label| {
            let need = (bytes.len() as u64).max(256);
            if slot.as_ref().is_none_or(|(_, cap)| *cap < need) {
                let cap = need.next_power_of_two();
                *slot = Some((
                    gpu.buffer(&wgpu::BufferDescriptor {
                        label: Some(label),
                        size: cap,
                        usage: usage | wgpu::BufferUsages::COPY_DST,
                        mapped_at_creation: false,
                    }),
                    cap,
                ));
            }
            if let Some((b, _)) = slot {
                gpu.queue.write_buffer(b, 0, bytes);
            }
        };
        grow(
            &mut self.vbuf,
            vb,
            wgpu::BufferUsages::VERTEX,
            "strokkur pieces",
        );
        grow(
            &mut self.ibuf,
            ib,
            wgpu::BufferUsages::INDEX,
            "strokkur cuts",
        );
    }

    /// Lays `cuts` on the lit table and takes the frame.
    pub fn shoot(&mut self, gpu: &Gpu, size: [u32; 2], ppp: f64, cuts: &Cuts, s: Shot) {
        self.ppp = ppp as f32;
        self.targets(gpu, size);
        self.upload(gpu, cuts);
        let u = U {
            size: [size[0] as f32, size[1] as f32],
            ppp: self.ppp,
            frame: s.frame,
            a: [s.weave[0], s.weave[1], s.flicker, 0.0],
        };
        gpu.queue
            .write_buffer(&self.ubuf, 0, bytemuck::bytes_of(&u));
        let (Some(t), Some((vb, _)), Some((ib, _))) = (&self.targets, &self.vbuf, &self.ibuf)
        else {
            return;
        };
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("strokkur table"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &t.tab,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 1.0,
                            g: 1.0,
                            b: 1.0,
                            a: 0.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            if !cuts.i.is_empty() {
                pass.set_pipeline(&self.piece_pipe);
                pass.set_bind_group(0, &self.piece_bind, &[]);
                pass.set_vertex_buffer(0, vb.slice(..));
                pass.set_index_buffer(ib.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(0..cuts.i.len() as u32, 0, 0..1);
            }
            if !cuts.card.is_empty() {
                let (a, b) = (cuts.i.len() as u32, (cuts.i.len() + cuts.card.len()) as u32);
                pass.set_pipeline(&self.card_pipe);
                pass.set_bind_group(0, &self.piece_bind, &[]);
                pass.set_vertex_buffer(0, vb.slice(..));
                pass.set_index_buffer(ib.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(a..b, 0, 0..1);
            }
        }
        full(
            &mut enc,
            &t.shot,
            &self.camera_pipe,
            &t.camera_bind,
            "strokkur camera",
        );
        gpu.queue.submit([enc.finish()]);
    }

    /// Shows the last frame taken.
    pub fn show(&self, gpu: &Gpu, target: &wgpu::TextureView) {
        let Some(t) = &self.targets else { return };
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        full(
            &mut enc,
            target,
            &self.show_pipe,
            &t.show_bind,
            "strokkur show",
        );
        gpu.queue.submit([enc.finish()]);
    }

    pub fn ready(&self, size: [u32; 2]) -> bool {
        self.targets.as_ref().is_some_and(|t| t.size == size)
    }
}

fn full(
    enc: &mut wgpu::CommandEncoder,
    view: &wgpu::TextureView,
    pipe: &wgpu::RenderPipeline,
    bind: &wgpu::BindGroup,
    label: &str,
) {
    let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some(label),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view,
            resolve_target: None,
            depth_slice: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    pass.set_pipeline(pipe);
    pass.set_bind_group(0, bind, &[]);
    pass.draw(0..3, 0..1);
}
