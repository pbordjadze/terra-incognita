//! The GPU's side: the table (a backdrop), the skin's shadow cast on it, and the skin itself, engraved
//! (engrave.wgsl), drawn over a depth buffer so the ball's far side and a lower gore hide behind.

use crate::sheet::{indices, Vertex};
use bytemuck::{Pod, Zeroable};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::gpu::Loading;
use toy_kit::{Assets, Gpu};

const ENGRAVE: &str = include_str!("engrave.wgsl");
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default)]
pub struct Uniform {
    pub size: [f32; 2],
    pub ppp: f32,
    pub time: f32,
    pub flags: [f32; 4],
    pub shadow: [f32; 4],
}

/// The table: a pale limewashed board in the workshop's light, a little darker away from the window.
const TABLE: &str = r#"
fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> {
  let uv = px / u.size;
  let d = uv - vec2<f32>(0.32, 0.28);
  let fall = 1.0 - 0.22 * dot(d, d);
  let grain = 0.985 + 0.015 * noise2(vec2<f32>(px.x * 0.004, px.y * 0.06)) + 0.01 * noise2(px * 0.02);
  let c = vec3<f32>(0.905, 0.895, 0.868) * fall * grain;
  return vec4<f32>(c, 1.0);
}
"#;

pub struct Render {
    table: Backdrop,
    uniform: wgpu::Buffer,
    vbuf: wgpu::Buffer,
    ibuf: wgpu::Buffer,
    count: u32,
    sheet_pipe: wgpu::RenderPipeline,
    shadow_pipe: wgpu::RenderPipeline,
    bgl: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    loads: Vec<Loading>,
    bind: Option<wgpu::BindGroup>,
    depth: Option<([u32; 2], wgpu::TextureView)>,
}

fn entry(binding: u32, ty: wgpu::BindingType) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
        ty,
        count: None,
    }
}

fn tex(filterable: bool) -> wgpu::BindingType {
    wgpu::BindingType::Texture {
        sample_type: wgpu::TextureSampleType::Float { filterable },
        view_dimension: wgpu::TextureViewDimension::D2,
        multisampled: false,
    }
}

const ATTRS: [wgpu::VertexAttribute; 6] = wgpu::vertex_attr_array![
    0 => Float32x3, 1 => Float32x2, 2 => Float32, 3 => Float32x3, 4 => Float32, 5 => Float32
];

fn layout() -> wgpu::VertexBufferLayout<'static> {
    wgpu::VertexBufferLayout {
        array_stride: std::mem::size_of::<Vertex>() as u64,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &ATTRS,
    }
}

impl Render {
    pub fn new(gpu: &Gpu, assets: &dyn Assets) -> anyhow::Result<Render> {
        let loads = vec![
            Loading::new("plate", assets.read("plate.png")?, 4, false),
            Loading::new("countries", assets.read("countries.png")?, 1, false),
        ];
        let uniform = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("gores uniform"),
            size: std::mem::size_of::<Uniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let n_verts =
            (crate::skin::GORES * (crate::skin::ROWS + 1) * (crate::skin::COLS + 1)) as u64;
        let vbuf = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("gores vertices"),
            size: n_verts * std::mem::size_of::<Vertex>() as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let idx = indices();
        let ibuf = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("gores indices"),
            size: (idx.len() * 4) as u64,
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        gpu.queue.write_buffer(&ibuf, 0, bytemuck::cast_slice(&idx));
        let bgl = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("gores"),
                entries: &[
                    entry(
                        0,
                        wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                    ),
                    entry(1, tex(true)),
                    entry(2, tex(true)),
                    entry(
                        3,
                        wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    ),
                ],
            });
        let shader = gpu.shader("gores engrave", ENGRAVE);
        let pl = gpu
            .device
            .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("gores"),
                bind_group_layouts: &[Some(&bgl)],
                immediate_size: 0,
            });
        let sheet_pipe = pipeline(gpu, &pl, &shader, "vs_main", "fs_main", true);
        let shadow_pipe = pipeline(gpu, &pl, &shader, "vs_shadow", "fs_shadow", false);
        let sampler = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("gores"),
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            ..Default::default()
        });
        Ok(Render {
            table: Backdrop::new(gpu, "gores table", TABLE),
            uniform,
            vbuf,
            ibuf,
            count: idx.len() as u32,
            sheet_pipe,
            shadow_pipe,
            bgl,
            sampler,
            loads,
            bind: None,
            depth: None,
        })
    }

    /// One piece of the loading; true once the plates are on the GPU.
    pub fn warm(&mut self, gpu: &Gpu) -> anyhow::Result<bool> {
        if self.bind.is_some() {
            return Ok(self.table.ready());
        }
        for l in self.loads.iter_mut() {
            if !l.step(gpu)? {
                return Ok(false);
            }
        }
        let views: Vec<&wgpu::TextureView> = self
            .loads
            .iter()
            .map(|l| &l.texture().expect("loaded").view)
            .collect();
        self.bind = Some(gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("gores"),
            layout: &self.bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.uniform.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(views[0]),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(views[1]),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        }));
        Ok(self.table.ready())
    }

    fn depth(&mut self, gpu: &Gpu, size: [u32; 2]) -> wgpu::TextureView {
        if self.depth.as_ref().is_none_or(|d| d.0 != size) {
            let t = gpu.texture(&wgpu::TextureDescriptor {
                label: Some("gores depth"),
                size: wgpu::Extent3d {
                    width: size[0].max(1),
                    height: size[1].max(1),
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: DEPTH,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            });
            self.depth = Some((size, t.create_view(&Default::default())));
        }
        self.depth.as_ref().expect("made").1.clone()
    }

    pub fn render(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        size: [u32; 2],
        u: &Uniform,
        verts: &[Vertex],
    ) {
        self.table.render(
            gpu,
            enc,
            target,
            size,
            &BackdropParams {
                time: u.time,
                scale: 1.0,
                ..Default::default()
            },
        );
        if self.bind.is_none() {
            return;
        }
        let depth = self.depth(gpu, size);
        let bind = self.bind.as_ref().expect("checked");
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::bytes_of(u));
        gpu.queue
            .write_buffer(&self.vbuf, 0, bytemuck::cast_slice(verts));
        let mut rp = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("gores"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &depth,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Discard,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        rp.set_bind_group(0, bind, &[]);
        rp.set_vertex_buffer(0, self.vbuf.slice(..));
        rp.set_index_buffer(self.ibuf.slice(..), wgpu::IndexFormat::Uint32);
        rp.set_pipeline(&self.shadow_pipe);
        rp.draw_indexed(0..self.count, 0, 0..1);
        rp.set_pipeline(&self.sheet_pipe);
        rp.draw_indexed(0..self.count, 0, 0..1);
    }
}

fn pipeline(
    gpu: &Gpu,
    pl: &wgpu::PipelineLayout,
    shader: &wgpu::ShaderModule,
    vs: &str,
    fs: &str,
    sheet: bool,
) -> wgpu::RenderPipeline {
    // the shadow darkens the table once wherever any of the skin falls (a minimum, so overlaps don't
    // darken twice); the skin is over it, nearest first
    let blend = if sheet {
        toy_kit::Gpu::over()
    } else {
        let min = wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::One,
            dst_factor: wgpu::BlendFactor::One,
            operation: wgpu::BlendOperation::Min,
        };
        wgpu::BlendState {
            color: min,
            alpha: min,
        }
    };
    gpu.device
        .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(if sheet { "gores sheet" } else { "gores shadow" }),
            layout: Some(pl),
            vertex: wgpu::VertexState {
                module: shader,
                entry_point: Some(vs),
                buffers: &[Some(layout())],
                compilation_options: Default::default(),
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH,
                depth_write_enabled: Some(sheet),
                depth_compare: Some(if sheet {
                    wgpu::CompareFunction::LessEqual
                } else {
                    wgpu::CompareFunction::Always
                }),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: shader,
                entry_point: Some(fs),
                targets: &[Some(wgpu::ColorTargetState {
                    format: gpu.format,
                    blend: Some(blend),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            multiview_mask: None,
            cache: None,
        })
}
