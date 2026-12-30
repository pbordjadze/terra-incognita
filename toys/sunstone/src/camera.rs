//! The animation stand: the pieces on the black card (`cut::Stand`) shot one exposure at a time onto
//! black-and-white negative and printed (`print.wgsl`), as a silent film of 1924 reached the screen.
//! Eighteen exposures a second, each one laid afresh: the pieces moved by hand between every two.

use crate::cut::{hash, Stand, Vert};
use toy_kit::Gpu;

/// Exposures a second (a silent film's speed).
pub const HZ: f64 = 18.0;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Print {
    size: [f32; 2],
    ppp: f32,
    exposure: f32,
    /// the gate's weave (px), the lamps' flicker, Reduce Motion (1: steady)
    gate: [f32; 4],
}

/// The camera's two pipelines, made on a thread of their own (`toy_kit::later`): the paper and the print.
struct Pipes {
    paper: wgpu::RenderPipeline,
    print: wgpu::RenderPipeline,
}

pub struct Camera {
    pipes: toy_kit::later::Later<Pipes>,
    paper_u: wgpu::Buffer,
    paper_bind: wgpu::BindGroup,
    print_u: wgpu::Buffer,
    print_layout: wgpu::BindGroupLayout,
    print_bind: wgpu::BindGroup,
    sampler: wgpu::Sampler,
    scene: wgpu::TextureView,
    verts: Option<(wgpu::Buffer, u64)>,
    idx: Option<(wgpu::Buffer, u64)>,
    count: u32,
    size: [u32; 2],
    ppp: f32,
    /// the exposure last printed
    pub shot: Option<i64>,
}

fn uniform_layout(dev: &wgpu::Device, label: &str, more: bool) -> wgpu::BindGroupLayout {
    let vis = wgpu::ShaderStages::VERTEX_FRAGMENT;
    let mut entries = vec![wgpu::BindGroupLayoutEntry {
        binding: 0,
        visibility: vis,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }];
    if more {
        entries.push(wgpu::BindGroupLayoutEntry {
            binding: 1,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        });
        entries.push(wgpu::BindGroupLayoutEntry {
            binding: 2,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
            count: None,
        });
    }
    dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some(label),
        entries: &entries,
    })
}

fn paper_pipeline(gpu: &Gpu, bgl: &wgpu::BindGroupLayout) -> wgpu::RenderPipeline {
    let dev = &gpu.device;
    let shader = gpu.shader("sunstone paper", include_str!("paper.wgsl"));
    let layout = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("sunstone paper"),
        bind_group_layouts: &[Some(bgl)],
        immediate_size: 0,
    });
    let attrs =
        wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x4, 3 => Float32x4];
    dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("sunstone paper"),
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

fn scene(gpu: &Gpu, size: [u32; 2]) -> wgpu::TextureView {
    gpu.texture(&wgpu::TextureDescriptor {
        label: Some("sunstone stand"),
        size: wgpu::Extent3d {
            width: size[0].max(1),
            height: size[1].max(1),
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: gpu.format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    })
    .create_view(&Default::default())
}

fn print_bind(
    gpu: &Gpu,
    layout: &wgpu::BindGroupLayout,
    u: &wgpu::Buffer,
    view: &wgpu::TextureView,
    sampler: &wgpu::Sampler,
) -> wgpu::BindGroup {
    gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("sunstone print"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: u.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(view),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::Sampler(sampler),
            },
        ],
    })
}

fn uniform(gpu: &Gpu, label: &str, size: u64) -> wgpu::Buffer {
    gpu.buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

impl Camera {
    /// Whether the pipelines are made (for the toy's `warm`).
    pub fn ready(&mut self) -> bool {
        self.pipes.ready()
    }

    pub fn new(gpu: &Gpu, size: [u32; 2], ppp: f32) -> Camera {
        let dev = &gpu.device;
        let paper_u = uniform(gpu, "sunstone paper u", 16);
        let bgl = uniform_layout(dev, "sunstone paper", false);
        let paper_bind = dev.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("sunstone paper"),
            layout: &bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: paper_u.as_entire_binding(),
            }],
        });
        let print_layout = uniform_layout(dev, "sunstone print", true);
        let pipes = {
            let (gpu, bgl, pl) = (gpu.clone(), bgl.clone(), print_layout.clone());
            toy_kit::later::Later::new(move || {
                let shader = gpu.shader("sunstone print", include_str!("print.wgsl"));
                Pipes {
                    paper: paper_pipeline(&gpu, &bgl),
                    print: gpu.fullscreen_pipeline("sunstone print", &shader, &[&pl], None),
                }
            })
        };
        let print_u = uniform(gpu, "sunstone print u", std::mem::size_of::<Print>() as u64);
        let sampler = dev.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let view = scene(gpu, size);
        let print_bind = print_bind(gpu, &print_layout, &print_u, &view, &sampler);
        Camera {
            pipes,
            paper_u,
            paper_bind,
            print_u,
            print_layout,
            print_bind,
            sampler,
            scene: view,
            verts: None,
            idx: None,
            count: 0,
            size,
            ppp,
            shot: None,
        }
    }

    pub fn resize(&mut self, gpu: &Gpu, size: [u32; 2], ppp: f32) {
        if size != self.size {
            self.scene = scene(gpu, size);
            self.print_bind = print_bind(
                gpu,
                &self.print_layout,
                &self.print_u,
                &self.scene,
                &self.sampler,
            );
            self.size = size;
        }
        self.ppp = ppp;
        self.shot = None;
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
            label: Some("sunstone stand mesh"),
            size: cap,
            usage: usage | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        *slot = Some((b, cap));
    }

    /// The stand as it lies now, shot onto the negative (it shows from the next print).
    pub fn shoot(&mut self, gpu: &Gpu, stand: &Stand, exposure: i64) {
        self.count = 0;
        if !stand.idx.is_empty() {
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
        let size = [self.size[0] as f32, self.size[1] as f32];
        gpu.queue.write_buffer(
            &self.paper_u,
            0,
            bytemuck::cast_slice(&[size[0], size[1], self.ppp, (exposure % 10_000) as f32]),
        );
        let paper = &self.pipes.wait().paper;
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        {
            let mut rp = pass(&mut enc, &self.scene, "sunstone stand", [0.02, 0.02, 0.02]);
            if let (Some((v, _)), Some((i, _))) = (&self.verts, &self.idx) {
                if self.count > 0 {
                    rp.set_pipeline(paper);
                    rp.set_bind_group(0, &self.paper_bind, &[]);
                    rp.set_vertex_buffer(0, v.slice(..));
                    rp.set_index_buffer(i.slice(..), wgpu::IndexFormat::Uint32);
                    rp.draw_indexed(0..self.count, 0, 0..1);
                }
            }
        }
        gpu.queue.submit([enc.finish()]);
    }

    /// Exposure `d` printed onto `out`: its grain, the gate's weave and the lamps' flicker (`steady`:
    /// Reduce Motion stills the weave and the flicker).
    pub fn print(&mut self, gpu: &Gpu, out: &wgpu::TextureView, d: i64, steady: bool) {
        let f = d as f32;
        let ppp = self.ppp;
        let gate = if steady {
            [0.0, 0.0, 0.0, 1.0]
        } else {
            [
                (hash(f, 1.0) - 0.5) * 0.6 * ppp,
                (hash(f, 2.0) - 0.5) * 0.8 * ppp,
                // kept to ±1.2%: the whole frame's brightness changing 18 times a second must not count
                // as flashing (WCAG 2.3.1)
                (hash(f, 3.0) - 0.5) * 0.024,
                0.0,
            ]
        };
        let u = Print {
            size: [self.size[0] as f32, self.size[1] as f32],
            ppp,
            exposure: (d % 10_000) as f32,
            gate,
        };
        gpu.queue
            .write_buffer(&self.print_u, 0, bytemuck::bytes_of(&u));
        let print = &self.pipes.wait().print;
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        {
            let mut rp = pass(&mut enc, out, "sunstone print", [0.0, 0.0, 0.0]);
            rp.set_pipeline(print);
            rp.set_bind_group(0, &self.print_bind, &[]);
            rp.draw(0..3, 0..1);
        }
        gpu.queue.submit([enc.finish()]);
        self.shot = Some(d);
    }
}

fn pass<'a>(
    enc: &'a mut wgpu::CommandEncoder,
    view: &wgpu::TextureView,
    label: &str,
    clear: [f64; 3],
) -> wgpu::RenderPass<'a> {
    enc.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some(label),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view,
            resolve_target: None,
            depth_slice: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(wgpu::Color {
                    r: clear[0],
                    g: clear[1],
                    b: clear[2],
                    a: 1.0,
                }),
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    })
}
