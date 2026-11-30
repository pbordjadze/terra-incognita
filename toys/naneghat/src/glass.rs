//! The stand and the camera over it (SOURCES.md › The style): four sheets of glass one above another, a
//! tracing-paper sheet's worth of fog able to lie on each, lamps from above, and a movie camera at the top
//! shooting one frame at a time. A film frame is made plane by plane, from the bottom glass up: what is
//! already there is seen through the paper on the next glass (blurred as far as the paper is lifted from it,
//! and whitened by the lamps' light the paper catches), and then that glass's own cut-outs are laid on top.
//! Each frame's picture is kept; the projector (`film`) shows it, 24 frames a second, with the stock's grain
//! and the gate's weave, while the drawings change 12 times a second (shot on twos).

use crate::cuts::{CutPass, MASK_FORMAT};
use toy_kit::Gpu;

pub const PLANES: usize = 4;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct VeilU {
    pub size: [f32; 2],
    pub plane: f32,
    pub frame: f32,
    /// the paper's drift on this glass (px), for its fibres
    pub drift: [f32; 2],
    /// dust left on this glass, and the lamps' light
    pub dust: f32,
    pub light: f32,
    /// the sky (plane 0): where the horizon's bright band is (px), and the wind's strength
    pub horizon: f32,
    pub wind: f32,
    pub ppp: f32,
    pub _p: f32,
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct FilmU {
    pub size: [f32; 2],
    pub frame: f32,
    pub flicker: f32,
    pub weave: [f32; 2],
    pub ppp: f32,
    pub still: f32,
}

struct Targets {
    acc: [wgpu::TextureView; 2],
    half: [wgpu::TextureView; 2],
    mask: wgpu::TextureView,
    veil: Vec<wgpu::BindGroup>,
    blur_h: [wgpu::BindGroup; 2],
    blur_v: wgpu::BindGroup,
    film: wgpu::BindGroup,
    size: [u32; 2],
}

pub struct Glass {
    veil_pipe: wgpu::RenderPipeline,
    blur_pipe: wgpu::RenderPipeline,
    film_pipe: wgpu::RenderPipeline,
    veil_bgl: wgpu::BindGroupLayout,
    blur_bgl: wgpu::BindGroupLayout,
    veil_u: Vec<wgpu::Buffer>,
    blur_u: [wgpu::Buffer; 2],
    film_u: wgpu::Buffer,
    sampler: wgpu::Sampler,
    t: Targets,
    /// Whether a picture has been made since the targets were (re)made.
    pub made: bool,
}

fn tex(gpu: &Gpu, label: &str, size: [u32; 2], format: wgpu::TextureFormat) -> wgpu::TextureView {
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

fn ubuf(gpu: &Gpu, size: u64) -> wgpu::Buffer {
    gpu.buffer(&wgpu::BufferDescriptor {
        label: Some("naneghat glass"),
        size,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

fn layout(gpu: &Gpu, textures: u32) -> wgpu::BindGroupLayout {
    let mut entries = vec![
        wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        },
        wgpu::BindGroupLayoutEntry {
            binding: 1,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
            count: None,
        },
    ];
    for k in 0..textures {
        entries.push(wgpu::BindGroupLayoutEntry {
            binding: 2 + k,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        });
    }
    gpu.device
        .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("naneghat glass"),
            entries: &entries,
        })
}

fn group(
    gpu: &Gpu,
    bgl: &wgpu::BindGroupLayout,
    u: &wgpu::Buffer,
    s: &wgpu::Sampler,
    views: &[&wgpu::TextureView],
) -> wgpu::BindGroup {
    let mut entries = vec![
        wgpu::BindGroupEntry {
            binding: 0,
            resource: u.as_entire_binding(),
        },
        wgpu::BindGroupEntry {
            binding: 1,
            resource: wgpu::BindingResource::Sampler(s),
        },
    ];
    for (k, v) in views.iter().enumerate() {
        entries.push(wgpu::BindGroupEntry {
            binding: 2 + k as u32,
            resource: wgpu::BindingResource::TextureView(v),
        });
    }
    gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("naneghat glass"),
        layout: bgl,
        entries: &entries,
    })
}

fn pipeline(
    gpu: &Gpu,
    label: &str,
    src: &str,
    entry: &str,
    bgl: &wgpu::BindGroupLayout,
) -> wgpu::RenderPipeline {
    let shader = gpu.shader(label, src);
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
                entry_point: Some(entry),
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

fn pass<'a>(
    enc: &'a mut wgpu::CommandEncoder,
    view: &'a wgpu::TextureView,
) -> wgpu::RenderPass<'a> {
    enc.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("naneghat glass"),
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
    })
}

impl Glass {
    pub fn new(gpu: &Gpu, size: [u32; 2]) -> Glass {
        let src = include_str!("glass.wgsl");
        let veil_bgl = layout(gpu, 3);
        let blur_bgl = layout(gpu, 1);
        let sampler = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("naneghat glass"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            ..Default::default()
        });
        let veil_u: Vec<wgpu::Buffer> = (0..PLANES)
            .map(|_| ubuf(gpu, std::mem::size_of::<VeilU>() as u64))
            .collect();
        let blur_u = [ubuf(gpu, 48), ubuf(gpu, 48)];
        gpu.queue.write_buffer(
            &blur_u[0],
            0,
            bytemuck::cast_slice(&[1.0f32, 0.0, 0.5, 0.0]),
        );
        gpu.queue.write_buffer(
            &blur_u[1],
            0,
            bytemuck::cast_slice(&[0.0f32, 1.0, 1.0, 0.0]),
        );
        let film_u = ubuf(gpu, 48);
        let t = Self::targets(
            gpu, size, &veil_bgl, &blur_bgl, &veil_u, &blur_u, &film_u, &sampler,
        );
        Glass {
            veil_pipe: pipeline(gpu, "naneghat veil", src, "fs_veil", &veil_bgl),
            blur_pipe: pipeline(gpu, "naneghat blur", src, "fs_blur", &blur_bgl),
            film_pipe: pipeline(gpu, "naneghat film", src, "fs_film", &blur_bgl),
            veil_bgl,
            blur_bgl,
            veil_u,
            blur_u,
            film_u,
            sampler,
            t,
            made: false,
        }
    }

    #[allow(clippy::too_many_arguments)] // the layouts, buffers and sampler the targets are bound with
    fn targets(
        gpu: &Gpu,
        size: [u32; 2],
        veil_bgl: &wgpu::BindGroupLayout,
        blur_bgl: &wgpu::BindGroupLayout,
        veil_u: &[wgpu::Buffer],
        blur_u: &[wgpu::Buffer; 2],
        film_u: &wgpu::Buffer,
        s: &wgpu::Sampler,
    ) -> Targets {
        let half_size = [size[0].div_ceil(2), size[1].div_ceil(2)];
        let acc = [
            tex(gpu, "naneghat frame a", size, gpu.format),
            tex(gpu, "naneghat frame b", size, gpu.format),
        ];
        let half = [
            tex(gpu, "naneghat blur a", half_size, gpu.format),
            tex(gpu, "naneghat blur b", half_size, gpu.format),
        ];
        let mask = tex(gpu, "naneghat paper", half_size, MASK_FORMAT);
        // plane p reads the frame the plane under it left: p = 1 reads a, 2 reads b, 3 reads a (0 reads none)
        let veil = (0..PLANES)
            .map(|p| {
                group(
                    gpu,
                    veil_bgl,
                    &veil_u[p],
                    s,
                    &[&acc[(p + 1) % 2], &half[1], &mask],
                )
            })
            .collect();
        let blur_h = [
            group(gpu, blur_bgl, &blur_u[0], s, &[&acc[0]]),
            group(gpu, blur_bgl, &blur_u[0], s, &[&acc[1]]),
        ];
        let blur_v = group(gpu, blur_bgl, &blur_u[1], s, &[&half[0]]);
        let film = group(gpu, blur_bgl, film_u, s, &[&acc[(PLANES - 1) % 2]]);
        Targets {
            acc,
            half,
            mask,
            veil,
            blur_h,
            blur_v,
            film,
            size,
        }
    }

    pub fn resize(&mut self, gpu: &Gpu, size: [u32; 2]) {
        if size == self.t.size {
            return;
        }
        self.t = Self::targets(
            gpu,
            size,
            &self.veil_bgl,
            &self.blur_bgl,
            &self.veil_u,
            &self.blur_u,
            &self.film_u,
            &self.sampler,
        );
        self.made = false;
    }

    /// Shoots one frame: plane by plane, the paper over what is under it, then the glass's own pieces.
    /// `paper[p]` and `pieces[p]` are vertex ranges in the uploaded list (paper for the sheet under plane p).
    pub fn shoot(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        cuts: &CutPass,
        veil: &[VeilU; PLANES],
        paper: &[std::ops::Range<u32>; PLANES],
        pieces: &[std::ops::Range<u32>; PLANES],
    ) {
        for p in 0..PLANES {
            gpu.queue
                .write_buffer(&self.veil_u[p], 0, bytemuck::bytes_of(&veil[p]));
        }
        for p in 0..PLANES {
            let out = p % 2;
            if p > 0 {
                cuts.draw(enc, &self.t.mask, paper[p].clone(), true, true);
                {
                    let mut r = pass(enc, &self.t.half[0]);
                    r.set_pipeline(&self.blur_pipe);
                    r.set_bind_group(0, &self.t.blur_h[(p + 1) % 2], &[]);
                    r.draw(0..3, 0..1);
                }
                let mut r = pass(enc, &self.t.half[1]);
                r.set_pipeline(&self.blur_pipe);
                r.set_bind_group(0, &self.t.blur_v, &[]);
                r.draw(0..3, 0..1);
            }
            {
                let mut r = pass(enc, &self.t.acc[out]);
                r.set_pipeline(&self.veil_pipe);
                r.set_bind_group(0, &self.t.veil[p], &[]);
                r.draw(0..3, 0..1);
            }
            cuts.draw(enc, &self.t.acc[out], pieces[p].clone(), false, false);
        }
        self.made = true;
    }

    /// Projects the last frame shot onto `target`.
    pub fn film(
        &self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        u: &FilmU,
    ) {
        gpu.queue
            .write_buffer(&self.film_u, 0, bytemuck::bytes_of(u));
        let mut r = pass(enc, target);
        r.set_pipeline(&self.film_pipe);
        r.set_bind_group(0, &self.t.film, &[]);
        r.draw(0..3, 0..1);
    }
}
