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
    /// The frame being shot: each plane is laid over what the planes under it left (the veil blends onto it).
    acc: wgpu::TextureView,
    /// Half the frame's size: the frame blurred one way (0), then the other (1); once the blur is done, 0
    /// takes the paper's mask (both in the mask's format, a plain 8-bit one like the frame's).
    half: [wgpu::TextureView; 2],
    veil: Vec<wgpu::BindGroup>,
    blur_h: wgpu::BindGroup,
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
    /// The frame-sized targets: none only while a resize lets the old ones go before making the new.
    t: Option<Targets>,
    /// Whether a picture has been made since the targets were (re)made.
    pub made: bool,
}

/// The veil's blend: the frame under the paper, seen through it (the fragment's alpha says how much of it
/// shows), with what the paper itself adds.
const SEEN: wgpu::BlendState = wgpu::BlendState {
    color: wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::One,
        dst_factor: wgpu::BlendFactor::SrcAlpha,
        operation: wgpu::BlendOperation::Add,
    },
    alpha: wgpu::BlendComponent::REPLACE,
};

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

/// A layout of the uniform, the sampler and `textures` textures from binding `first` on (glass.wgsl's numbers).
fn layout(gpu: &Gpu, first: u32, textures: u32) -> wgpu::BindGroupLayout {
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
            binding: first + k,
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
    first: u32,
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
            binding: first + k as u32,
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
    format: wgpu::TextureFormat,
    blend: Option<wgpu::BlendState>,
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

fn pass<'a>(
    enc: &'a mut wgpu::CommandEncoder,
    view: &'a wgpu::TextureView,
    clear: bool,
) -> wgpu::RenderPass<'a> {
    enc.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("naneghat glass"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view,
            resolve_target: None,
            depth_slice: None,
            ops: wgpu::Operations {
                load: if clear {
                    wgpu::LoadOp::Clear(wgpu::Color::BLACK)
                } else {
                    wgpu::LoadOp::Load
                },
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
        // the veil reads the blurred frame and the paper (glass.wgsl's bindings 3 and 4), not the frame it
        // is laid onto: that it reads through the blend, so one frame-sized target serves every plane
        let veil_bgl = layout(gpu, 3, 2);
        let blur_bgl = layout(gpu, 2, 1);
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
            veil_pipe: pipeline(
                gpu,
                "naneghat veil",
                src,
                "fs_veil",
                &veil_bgl,
                gpu.format,
                Some(SEEN),
            ),
            blur_pipe: pipeline(
                gpu,
                "naneghat blur",
                src,
                "fs_blur",
                &blur_bgl,
                MASK_FORMAT,
                None,
            ),
            film_pipe: pipeline(
                gpu,
                "naneghat film",
                src,
                "fs_film",
                &blur_bgl,
                gpu.format,
                None,
            ),
            veil_bgl,
            blur_bgl,
            veil_u,
            blur_u,
            film_u,
            sampler,
            t: Some(t),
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
        let acc = tex(gpu, "naneghat frame", size, gpu.format);
        let half = [
            tex(gpu, "naneghat blur a, then paper", half_size, MASK_FORMAT),
            tex(gpu, "naneghat blur b", half_size, MASK_FORMAT),
        ];
        let veil = (0..PLANES)
            .map(|p| group(gpu, veil_bgl, &veil_u[p], s, 3, &[&half[1], &half[0]]))
            .collect();
        let blur_h = group(gpu, blur_bgl, &blur_u[0], s, 2, &[&acc]);
        let blur_v = group(gpu, blur_bgl, &blur_u[1], s, 2, &[&half[0]]);
        let film = group(gpu, blur_bgl, film_u, s, 2, &[&acc]);
        Targets {
            acc,
            half,
            veil,
            blur_h,
            blur_v,
            film,
            size,
        }
    }

    pub fn resize(&mut self, gpu: &Gpu, size: [u32; 2]) {
        if self.t.as_ref().is_some_and(|t| t.size == size) {
            return;
        }
        // The old targets go first, and their memory is given back before the new are made (wgpu frees a
        // texture only once the GPU is done with the frames that used it): at a turn of the phone the stand
        // holds one set of frame-sized textures, not two. wgpu's memory pool keeps every page it has once
        // touched, so the most the stand ever holds at once is what the process keeps.
        self.t = None;
        toy_kit::gpu::textures::settle(gpu);
        self.t = Some(Self::targets(
            gpu,
            size,
            &self.veil_bgl,
            &self.blur_bgl,
            &self.veil_u,
            &self.blur_u,
            &self.film_u,
            &self.sampler,
        ));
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
        let Some(t) = &self.t else {
            return;
        };
        for p in 0..PLANES {
            gpu.queue
                .write_buffer(&self.veil_u[p], 0, bytemuck::bytes_of(&veil[p]));
        }
        for p in 0..PLANES {
            if p > 0 {
                {
                    let mut r = pass(enc, &t.half[0], true);
                    r.set_pipeline(&self.blur_pipe);
                    r.set_bind_group(0, &t.blur_h, &[]);
                    r.draw(0..3, 0..1);
                }
                {
                    let mut r = pass(enc, &t.half[1], true);
                    r.set_pipeline(&self.blur_pipe);
                    r.set_bind_group(0, &t.blur_v, &[]);
                    r.draw(0..3, 0..1);
                }
                // the blur done, its first half-size target takes the paper under this plane
                cuts.draw(enc, &t.half[0], paper[p].clone(), true, true, false);
            }
            {
                // the sky (plane 0) is painted fresh; every plane above is laid over what is there
                let mut r = pass(enc, &t.acc, p == 0);
                r.set_pipeline(&self.veil_pipe);
                r.set_bind_group(0, &t.veil[p], &[]);
                r.draw(0..3, 0..1);
            }
            // the front glass's pieces cast their shadows onto the glass beneath (stand.rs `lay`)
            let shadowed = p == PLANES - 1;
            cuts.draw(enc, &t.acc, pieces[p].clone(), false, false, shadowed);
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
        let Some(t) = &self.t else {
            return;
        };
        gpu.queue
            .write_buffer(&self.film_u, 0, bytemuck::bytes_of(u));
        let mut r = pass(enc, target, true);
        r.set_pipeline(&self.film_pipe);
        r.set_bind_group(0, &t.film, &[]);
        r.draw(0..3, 0..1);
    }
}
