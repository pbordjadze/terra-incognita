//! A full-screen pass of the toy's own: a fragment shader over the whole target, given the toy's uniform (the
//! camera and the film's numbers, `U` in the shaders) and some textures. The background is painted by one once,
//! the waves' sixteen drawings by another once, and the camera shoots every frame through a third (`camera.wgsl`).
//! Its pipeline is made on a thread of its own from `new` (`Later`), for the toy's `warm` to wait on.

use toy_kit::later::Later;
use toy_kit::Gpu;

/// The uniform's floats (sixteen vec4s).
pub const FLOATS: usize = 64;

/// What every pass's shader begins with: the uniform and the camera's helpers.
pub const PRELUDE: &str = include_str!("common.wgsl");

pub struct Pass {
    pipeline: Later<wgpu::RenderPipeline>,
    layout: wgpu::BindGroupLayout,
    uniform: wgpu::Buffer,
    sampler: wgpu::Sampler,
    bind: Option<wgpu::BindGroup>,
}

impl Pass {
    /// A pass whose shader (`body`, after the prelude) reads `textures` pictures as `t0`, `t1`, …, through `samp`.
    pub fn new(
        gpu: &Gpu,
        label: &str,
        body: &str,
        textures: u32,
        format: wgpu::TextureFormat,
    ) -> Pass {
        let mut entries = vec![wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        }];
        entries.push(wgpu::BindGroupLayoutEntry {
            binding: 1,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
            count: None,
        });
        let mut head = String::new();
        for i in 0..textures {
            entries.push(wgpu::BindGroupLayoutEntry {
                binding: 2 + i,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            });
            head.push_str(&format!(
                "@group(0) @binding({}) var t{i}: texture_2d<f32>;\n",
                2 + i
            ));
        }
        let layout = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some(label),
                entries: &entries,
            });
        let uniform = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(label),
            size: (FLOATS * 4) as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let sampler = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some(label),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            ..Default::default()
        });
        let src = format!("{PRELUDE}\n{head}\n{body}");
        let pipeline = {
            let (gpu, label, layout) = (gpu.clone(), label.to_string(), layout.clone());
            Later::new(move || pipeline(&gpu, &label, &src, &layout, format))
        };
        Pass {
            pipeline,
            layout,
            uniform,
            sampler,
            bind: None,
        }
    }

    pub fn ready(&mut self) -> bool {
        self.pipeline.ready()
    }

    /// The pictures it reads (in the order of `t0`, `t1`, …).
    pub fn bind(&mut self, gpu: &Gpu, views: &[&wgpu::TextureView]) {
        let mut entries = vec![
            wgpu::BindGroupEntry {
                binding: 0,
                resource: self.uniform.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(&self.sampler),
            },
        ];
        for (i, v) in views.iter().enumerate() {
            entries.push(wgpu::BindGroupEntry {
                binding: 2 + i as u32,
                resource: wgpu::BindingResource::TextureView(v),
            });
        }
        self.bind = Some(gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("bottle-pass"),
            layout: &self.layout,
            entries: &entries,
        }));
    }

    /// Draws into `view` with the uniform `u`.
    pub fn render(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        u: &[f32; FLOATS],
    ) {
        self.render_band(gpu, enc, view, u, None);
    }

    /// Renders only the rows `band` (top, height) of `view` when given, keeping the rest: a picture painted once
    /// is painted a band at a time, so no slice of the warm-up takes long.
    pub fn render_band(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        u: &[f32; FLOATS],
        band: Option<([u32; 2], [u32; 2])>,
    ) {
        let Some(bind) = self.bind.as_ref() else {
            return;
        };
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::cast_slice(u));
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("bottle-pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: if band.is_some() {
                        wgpu::LoadOp::Load
                    } else {
                        wgpu::LoadOp::Clear(wgpu::Color::BLACK)
                    },
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(self.pipeline.wait());
        pass.set_bind_group(0, bind, &[]);
        if let Some(([w, h], [top, rows])) = band {
            let top = top.min(h);
            pass.set_scissor_rect(0, top, w, rows.min(h - top));
        }
        pass.draw(0..3, 0..1);
    }
}

/// A texture of the screen's size to paint into once and read after.
pub fn target(
    gpu: &Gpu,
    label: &str,
    size: [u32; 2],
    format: wgpu::TextureFormat,
) -> wgpu::TextureView {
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
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    })
    .create_view(&Default::default())
}

/// The pass's pipeline: the full-screen triangle and its fragment shader, writing `format` unblended.
fn pipeline(
    gpu: &Gpu,
    label: &str,
    src: &str,
    layout: &wgpu::BindGroupLayout,
    format: wgpu::TextureFormat,
) -> wgpu::RenderPipeline {
    let shader = gpu.shader(label, src);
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
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            multiview_mask: None,
            cache: None,
        })
}
