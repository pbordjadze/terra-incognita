//! The wings' globes on the GPU: one full-screen pass for each (`animation.wgsl`, `sound.wgsl`,
//! `science.wgsl`), drawn over what is already there with its own opacity, so one wing's Earth dissolves
//! into the next's. Each reads the same Earth the kit's ground does (`Globe::textures`) and paints it its
//! own way; the Place wing is the kit's ground itself and has no pass here.

use toy_kit::globe::ground::{sampler, tex2d, tex_array};
use toy_kit::info::Kind;
use toy_kit::{Globe, Gpu};

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct HallUniform {
    /// seconds, how much shows (0..1), Reduce Motion (1 on), the drawing's number (the cel's, on twos)
    a: [f32; 4],
    /// the camera's longitude and latitude (degrees), its zoom, unused
    b: [f32; 4],
}

/// What a wing's globe needs this frame.
pub struct Frame {
    pub t: f64,
    pub alpha: f64,
    pub reduce_motion: bool,
}

pub struct Passes {
    /// Animation, Sound, Science, in that order.
    pipes: [wgpu::RenderPipeline; 3],
    tex_layout: wgpu::BindGroupLayout,
    hall_layout: wgpu::BindGroupLayout,
    /// One uniform for each Earth drawn in a frame (two or more while they dissolve one into the next): a
    /// queue's buffer writes all land before the frame's passes run, so passes sharing one would all draw
    /// with the last one written.
    slots: Vec<(wgpu::Buffer, wgpu::BindGroup)>,
    tex_bind: Option<((u32, u32), wgpu::BindGroup)>,
}

fn uniform_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}

fn pipeline(
    gpu: &Gpu,
    label: &str,
    src: &str,
    layouts: &[&wgpu::BindGroupLayout],
) -> wgpu::RenderPipeline {
    let shader = gpu.shader(label, &toy_kit::globe::wgsl(src));
    let layouts: Vec<Option<&wgpu::BindGroupLayout>> = layouts.iter().copied().map(Some).collect();
    let layout = gpu
        .device
        .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some(label),
            bind_group_layouts: &layouts,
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
                // (premultiplied: each pass returns its colour times how much shows, and that much alpha)
                targets: &[Some(wgpu::ColorTargetState {
                    format: gpu.format,
                    blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            multiview_mask: None,
            cache: None,
        })
}

impl Passes {
    pub fn new(gpu: &Gpu, globe: &Globe) -> Passes {
        let tex_layout = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("hall textures"),
                entries: &[
                    tex2d(0),
                    tex2d(1),
                    tex2d(2),
                    tex_array(3),
                    tex2d(4),
                    tex2d(5),
                    sampler(6),
                ],
            });
        let hall_layout = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("hall"),
                entries: &[uniform_entry(0)],
            });
        let layouts = [&globe.view_layout, &tex_layout, &hall_layout];
        let head = include_str!("hall.wgsl");
        let pipes = [
            ("animation", include_str!("animation.wgsl")),
            ("sound", include_str!("sound.wgsl")),
            ("science", include_str!("science.wgsl")),
        ]
        .map(|(name, src)| pipeline(gpu, name, &format!("{head}\n{src}"), &layouts));
        Passes {
            pipes,
            tex_layout,
            hall_layout,
            slots: Vec::new(),
            tex_bind: None,
        }
    }

    /// The uniform of the `slot`-th Earth drawn this frame, made the first time a frame draws that many.
    fn slot(&mut self, gpu: &Gpu, slot: usize) -> &(wgpu::Buffer, wgpu::BindGroup) {
        while self.slots.len() <= slot {
            let uniform = gpu.buffer(&wgpu::BufferDescriptor {
                label: Some("hall"),
                size: std::mem::size_of::<HallUniform>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("hall"),
                layout: &self.hall_layout,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniform.as_entire_binding(),
                }],
            });
            self.slots.push((uniform, bind));
        }
        &self.slots[slot]
    }

    fn tex_bind(&mut self, gpu: &Gpu, globe: &Globe) {
        let months = globe.textures.land_months;
        if self.tex_bind.as_ref().is_some_and(|b| b.0 == months) {
            return;
        }
        let tx = &globe.textures;
        let views = [
            &tx.geo.view,
            &tx.terrain.view,
            &tx.floor.view,
            &tx.ice.view,
            &tx.land_a.view,
            &tx.land_b.view,
        ];
        let mut entries: Vec<wgpu::BindGroupEntry> = views
            .iter()
            .enumerate()
            .map(|(i, v)| wgpu::BindGroupEntry {
                binding: i as u32,
                resource: wgpu::BindingResource::TextureView(v),
            })
            .collect();
        entries.push(wgpu::BindGroupEntry {
            binding: 6,
            resource: wgpu::BindingResource::Sampler(&tx.linear_wrap_x),
        });
        let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("hall textures"),
            layout: &self.tex_layout,
            entries: &entries,
        });
        self.tex_bind = Some((months, bind));
    }

    /// Wing `kind`'s Earth over what `enc` has drawn into `target` (the Place wing draws nothing here).
    #[allow(clippy::too_many_arguments)] // a drawing call: each argument is one thing it draws with
    pub fn draw(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        globe: &Globe,
        kind: Kind,
        f: &Frame,
        slot: usize,
        target: &wgpu::TextureView,
    ) {
        let i = match kind {
            Kind::Look => 0,
            Kind::Sound => 1,
            Kind::Real => 2,
            Kind::Place => return,
        };
        if f.alpha <= 0.0 {
            return;
        }
        self.tex_bind(gpu, globe);
        let cam = globe.camera;
        // the cel's drawing: a new one every second frame of the film's 24 (on twos), none under Reduce Motion
        let drawing = if f.reduce_motion {
            0.0
        } else {
            (f.t * 12.0).floor() % 4096.0
        };
        let u = HallUniform {
            a: [
                (f.t % 3600.0) as f32,
                f.alpha.clamp(0.0, 1.0) as f32,
                if f.reduce_motion { 1.0 } else { 0.0 },
                drawing as f32,
            ],
            b: [cam.lon as f32, cam.lat as f32, cam.zoom as f32, 0.0],
        };
        self.slot(gpu, slot);
        let (uniform, hall_bind) = &self.slots[slot];
        gpu.queue.write_buffer(uniform, 0, bytemuck::bytes_of(&u));
        let tex = &self.tex_bind.as_ref().expect("textures").1;
        let mut rp = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("hall"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target,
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
        rp.set_pipeline(&self.pipes[i]);
        rp.set_bind_group(0, globe.view_bind(), &[]);
        rp.set_bind_group(1, tex, &[]);
        rp.set_bind_group(2, hall_bind, &[]);
        rp.draw(0..3, 0..1);
    }
}
