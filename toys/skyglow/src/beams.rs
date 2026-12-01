//! The beams pass (`beams.wgsl`): each projector's light standing in the haze, as McCall's film draws it, and
//! the cars' headlights the same way. One mesh (a cone's surface, around by along), instanced, added to what is
//! there.

use crate::camera::{self, Camera};
use bytemuck::{Pod, Zeroable};
use toy_kit::Gpu;
use wgpu::util::DeviceExt;

/// One beam (beams.wgsl's `In`, locations 1 to 4).
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug, Default)]
pub struct Beam {
    /// the lamp, metres from the eye, and how far the beam reaches (m)
    pub apex: [f32; 3],
    pub len: f32,
    /// the beam's axis (a unit vector) and the tangent of its half-angle
    pub axis: [f32; 3],
    pub tan_half: f32,
    /// the light's colour and power
    pub col: [f32; 3],
    pub power: f32,
    /// where the line began (turns), how far it has drawn (turns), a seed, the pen's extra brightness
    pub arc0: f32,
    pub arc: f32,
    pub seed: f32,
    pub pen: f32,
}

/// Steps around the cone and along it.
const AROUND: u32 = 64;
const ALONG: u32 = 14;
/// At most this many beams a frame.
pub const MAX: usize = 400;

pub struct BeamPass {
    pipeline: wgpu::RenderPipeline,
    bind: wgpu::BindGroup,
    uniform: wgpu::Buffer,
    mesh: wgpu::Buffer,
    index: wgpu::Buffer,
    indices: u32,
    instances: wgpu::Buffer,
}

fn mesh() -> (Vec<[f32; 2]>, Vec<u32>) {
    let mut v = Vec::new();
    for j in 0..=ALONG {
        // rings closer near the lamp, where the cone is narrow and bright
        let t = j as f32 / ALONG as f32;
        for i in 0..=AROUND {
            v.push([i as f32 / AROUND as f32, t * t * 0.4 + t * 0.6]);
        }
    }
    let mut idx = Vec::new();
    let w = AROUND + 1;
    for j in 0..ALONG {
        for i in 0..AROUND {
            let a = j * w + i;
            idx.extend_from_slice(&[a, a + 1, a + w, a + 1, a + w + 1, a + w]);
        }
    }
    (v, idx)
}

impl BeamPass {
    pub fn new(gpu: &Gpu) -> BeamPass {
        let src = format!("{}\n{}", camera::WGSL, include_str!("beams.wgsl"));
        let shader = gpu.shader("skyglow-beams", &src);
        let (verts, idx) = mesh();
        let mesh = gpu
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("skyglow-beam-mesh"),
                contents: bytemuck::cast_slice(&verts),
                usage: wgpu::BufferUsages::VERTEX,
            });
        let index = gpu
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("skyglow-beam-index"),
                contents: bytemuck::cast_slice(&idx),
                usage: wgpu::BufferUsages::INDEX,
            });
        let instances = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("skyglow-beams"),
            size: (MAX * std::mem::size_of::<Beam>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let uniform = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("skyglow-beams"),
            size: 48,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bgl = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("skyglow-beams"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            });
        let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("skyglow-beams"),
            layout: &bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            }],
        });
        let pipeline = pipeline(gpu, &shader, &bgl);
        BeamPass {
            pipeline,
            bind,
            uniform,
            mesh,
            index,
            indices: idx.len() as u32,
            instances,
        }
    }

    /// Adds `beams` to `view`. `a`: time, the wind east and north (m/s), the haze's gain.
    pub fn render(
        &self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        cam: &Camera,
        a: [f32; 4],
        beams: &[Beam],
    ) {
        let n = beams.len().min(MAX);
        if n == 0 {
            return;
        }
        let c = cam.uniform();
        let u: [f32; 12] = [
            c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7], a[0], a[1], a[2], a[3],
        ];
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::cast_slice(&u));
        gpu.queue
            .write_buffer(&self.instances, 0, bytemuck::cast_slice(&beams[..n]));
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("skyglow-beams"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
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
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.bind, &[]);
        pass.set_vertex_buffer(0, self.mesh.slice(..));
        pass.set_vertex_buffer(1, self.instances.slice(..));
        pass.set_index_buffer(self.index.slice(..), wgpu::IndexFormat::Uint32);
        pass.draw_indexed(0..self.indices, 0, 0..n as u32);
    }
}

fn pipeline(
    gpu: &Gpu,
    shader: &wgpu::ShaderModule,
    bgl: &wgpu::BindGroupLayout,
) -> wgpu::RenderPipeline {
    let layout = gpu
        .device
        .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("skyglow-beams"),
            bind_group_layouts: &[Some(bgl)],
            immediate_size: 0,
        });
    let mesh_attrs = wgpu::vertex_attr_array![0 => Float32x2];
    let inst_attrs =
        wgpu::vertex_attr_array![1 => Float32x4, 2 => Float32x4, 3 => Float32x4, 4 => Float32x4];
    let add = wgpu::BlendState {
        color: wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::One,
            dst_factor: wgpu::BlendFactor::One,
            operation: wgpu::BlendOperation::Add,
        },
        alpha: wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::Zero,
            dst_factor: wgpu::BlendFactor::One,
            operation: wgpu::BlendOperation::Add,
        },
    };
    gpu.device
        .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("skyglow-beams"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: shader,
                entry_point: Some("vs_main"),
                buffers: &[
                    Some(wgpu::VertexBufferLayout {
                        array_stride: 8,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &mesh_attrs,
                    }),
                    Some(wgpu::VertexBufferLayout {
                        array_stride: std::mem::size_of::<Beam>() as u64,
                        step_mode: wgpu::VertexStepMode::Instance,
                        attributes: &inst_attrs,
                    }),
                ],
                compilation_options: Default::default(),
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: gpu.format,
                    blend: Some(add),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            multiview_mask: None,
            cache: None,
        })
}
