//! The instrument on the GPU, in the order the light goes through it (SOURCES.md has what is attested of
//! Wilfred's machines and what is our reading):
//!
//! 1. `forms`: the lamp through the colour record onto the reflector strips, and each strip's caustic onto
//!    the back of the screen, added up (forms.wgsl), at half the screen's size, in floating point so the
//!    light can pile up past white where the strips fold it.
//! 2. `blur`: the frosted glass's halo, at a quarter and an eighth (blur.wgsl), each one direction at a time.
//! 3. `screen`: what is seen from the front: the sharp light and its halos, the lamp's colour, the flood
//!    lamp, the cut card of spruce, the lake's mirror and the glass's grain (screen.wgsl).

use crate::score::{self, LEN};
use toy_kit::Gpu;

const LIGHT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

struct Stage {
    view: wgpu::TextureView,
    size: [u32; 2],
}

struct Sized {
    size: [u32; 2],
    half: Stage,
    /// a quarter, across then down; an eighth, across then down
    quarter: [Stage; 2],
    eighth: [Stage; 2],
    blur_binds: [wgpu::BindGroup; 4],
    screen_bind: wgpu::BindGroup,
}

pub struct Lumia {
    uniform: wgpu::Buffer,
    blur_uniforms: [wgpu::Buffer; 4],
    sampler: wgpu::Sampler,
    forms_pipe: wgpu::RenderPipeline,
    forms_bind: wgpu::BindGroup,
    blur_pipe: wgpu::RenderPipeline,
    blur_bgl: wgpu::BindGroupLayout,
    screen_pipe: wgpu::RenderPipeline,
    screen_bgl: wgpu::BindGroupLayout,
    sized: Option<Sized>,
}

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

fn uniform_ty() -> wgpu::BindingType {
    wgpu::BindingType::Buffer {
        ty: wgpu::BufferBindingType::Uniform,
        has_dynamic_offset: false,
        min_binding_size: None,
    }
}

fn tex_ty() -> wgpu::BindingType {
    wgpu::BindingType::Texture {
        sample_type: wgpu::TextureSampleType::Float { filterable: true },
        view_dimension: wgpu::TextureViewDimension::D2,
        multisampled: false,
    }
}

fn tex(binding: u32, v: &wgpu::TextureView) -> wgpu::BindGroupEntry<'_> {
    wgpu::BindGroupEntry {
        binding,
        resource: wgpu::BindingResource::TextureView(v),
    }
}

const SAMPLER: wgpu::BindingType = wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering);

fn add() -> wgpu::BlendState {
    let c = wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::One,
        dst_factor: wgpu::BlendFactor::One,
        operation: wgpu::BlendOperation::Add,
    };
    wgpu::BlendState { color: c, alpha: c }
}

fn pipeline(
    gpu: &Gpu,
    label: &str,
    wgsl: &str,
    bgl: &wgpu::BindGroupLayout,
    format: wgpu::TextureFormat,
    blend: Option<wgpu::BlendState>,
) -> wgpu::RenderPipeline {
    let shader = gpu.shader(label, wgsl);
    let layout = gpu
        .device
        .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some(label),
            bind_group_layouts: &[Some(bgl)],
            immediate_size: 0,
        });
    gpu.device
        .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(label),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            multiview_mask: None,
            cache: None,
        })
}

fn stage(gpu: &Gpu, label: &str, size: [u32; 2]) -> Stage {
    let size = [size[0].max(1), size[1].max(1)];
    let view = gpu
        .texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width: size[0],
                height: size[1],
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: LIGHT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
        .create_view(&Default::default());
    Stage { view, size }
}

fn small_uniform(gpu: &Gpu, label: &str) -> wgpu::Buffer {
    gpu.buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: 16,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

fn pass(
    enc: &mut wgpu::CommandEncoder,
    label: &str,
    view: &wgpu::TextureView,
    pipe: &wgpu::RenderPipeline,
    bind: &wgpu::BindGroup,
    vertices: u32,
) {
    let mut p = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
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
    p.set_pipeline(pipe);
    p.set_bind_group(0, bind, &[]);
    if vertices > 0 {
        p.draw(0..vertices, 0..1);
    }
}

impl Lumia {
    pub fn new(gpu: &Gpu) -> Lumia {
        let uniform = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("aurora score"),
            size: (LEN * 16) as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let vf = wgpu::ShaderStages::VERTEX_FRAGMENT;
        let frag = wgpu::ShaderStages::FRAGMENT;
        let forms_bgl = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("aurora forms"),
                entries: &[entry(0, vf, uniform_ty())],
            });
        let blur_bgl = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("aurora blur"),
                entries: &[
                    entry(0, frag, uniform_ty()),
                    entry(1, frag, SAMPLER),
                    entry(2, frag, tex_ty()),
                ],
            });
        let screen_bgl = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("aurora screen"),
                entries: &[
                    entry(0, frag, uniform_ty()),
                    entry(1, frag, SAMPLER),
                    entry(2, frag, tex_ty()),
                    entry(3, frag, tex_ty()),
                    entry(4, frag, tex_ty()),
                ],
            });
        let forms_bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("aurora forms"),
            layout: &forms_bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            }],
        });
        let sampler = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("aurora glass"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            ..Default::default()
        });
        Lumia {
            forms_pipe: pipeline(
                gpu,
                "aurora forms",
                include_str!("forms.wgsl"),
                &forms_bgl,
                LIGHT,
                Some(add()),
            ),
            blur_pipe: pipeline(
                gpu,
                "aurora blur",
                include_str!("blur.wgsl"),
                &blur_bgl,
                LIGHT,
                None,
            ),
            screen_pipe: pipeline(
                gpu,
                "aurora screen",
                include_str!("screen.wgsl"),
                &screen_bgl,
                gpu.format,
                None,
            ),
            blur_uniforms: [
                small_uniform(gpu, "aurora blur 1"),
                small_uniform(gpu, "aurora blur 2"),
                small_uniform(gpu, "aurora blur 3"),
                small_uniform(gpu, "aurora blur 4"),
            ],
            uniform,
            sampler,
            forms_bind,
            blur_bgl,
            screen_bgl,
            sized: None,
        }
    }

    /// The light's stages for a screen of `size` pixels: half, quarter and eighth.
    fn sized(&mut self, gpu: &Gpu, size: [u32; 2]) {
        if self.sized.as_ref().is_some_and(|s| s.size == size) {
            return;
        }
        let at = |d: u32| [size[0].div_ceil(d), size[1].div_ceil(d)];
        let half = stage(gpu, "aurora light", at(2));
        let quarter = [
            stage(gpu, "aurora quarter a", at(4)),
            stage(gpu, "aurora quarter b", at(4)),
        ];
        let eighth = [
            stage(gpu, "aurora eighth a", at(8)),
            stage(gpu, "aurora eighth b", at(8)),
        ];
        let blur = |i: usize, src: &wgpu::TextureView| {
            gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("aurora blur"),
                layout: &self.blur_bgl,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: self.blur_uniforms[i].as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&self.sampler),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::TextureView(src),
                    },
                ],
            })
        };
        let blur_binds = [
            blur(0, &half.view),
            blur(1, &quarter[0].view),
            blur(2, &quarter[1].view),
            blur(3, &eighth[0].view),
        ];
        let screen_bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("aurora screen"),
            layout: &self.screen_bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.uniform.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
                tex(2, &half.view),
                tex(3, &quarter[1].view),
                tex(4, &eighth[1].view),
            ],
        });
        self.sized = Some(Sized {
            size,
            half,
            quarter,
            eighth,
            blur_binds,
            screen_bind,
        });
    }

    /// The light's stage size the score is written for (the half-size target).
    pub fn light_size(size: [u32; 2]) -> [u32; 2] {
        [size[0].div_ceil(2).max(1), size[1].div_ceil(2).max(1)]
    }

    /// Plays one frame of the score (`score::write`, `forms` forms in use) onto `target`, `size` pixels.
    pub fn draw(
        &mut self,
        gpu: &Gpu,
        target: &wgpu::TextureView,
        size: [u32; 2],
        score: &[[f32; 4]],
        forms: usize,
    ) {
        self.sized(gpu, size);
        let Some(s) = self.sized.as_ref() else {
            return;
        };
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::cast_slice(score));
        // each blur reads along one direction, in the texels of what it reads
        let steps = [
            ([1.0 / s.half.size[0] as f32, 0.0], 1.0),
            ([0.0, 1.0 / s.quarter[0].size[1] as f32], 1.0),
            ([1.0 / s.quarter[1].size[0] as f32, 0.0], 1.0),
            ([0.0, 1.0 / s.eighth[0].size[1] as f32], 1.0),
        ];
        for (b, (st, gain)) in self.blur_uniforms.iter().zip(steps) {
            let data: [f32; 4] = [st[0], st[1], gain, 0.0];
            gpu.queue.write_buffer(b, 0, bytemuck::cast_slice(&data));
        }
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        let n = score::vertices_per_form() * forms as u32;
        pass(
            &mut enc,
            "aurora forms",
            &s.half.view,
            &self.forms_pipe,
            &self.forms_bind,
            n,
        );
        let outs = [
            &s.quarter[0].view,
            &s.quarter[1].view,
            &s.eighth[0].view,
            &s.eighth[1].view,
        ];
        for (i, out) in outs.iter().enumerate() {
            pass(
                &mut enc,
                "aurora blur",
                out,
                &self.blur_pipe,
                &s.blur_binds[i],
                3,
            );
        }
        pass(
            &mut enc,
            "aurora screen",
            target,
            &self.screen_pipe,
            &s.screen_bind,
            3,
        );
        gpu.queue.submit([enc.finish()]);
    }
}
