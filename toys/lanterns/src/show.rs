//! The show on the GPU: the slides' plates (painted on the CPU, `slides.rs` and `valley.rs`), the furo pass
//! that throws each lamp through its slide onto the back of the screen (`furo.wgsl`), and the screen as the
//! audience sees it (`screen.wgsl`). The light lands in a target of its own at half the screen's resolution
//! (the furo's simple lenses were never sharper than that), kept in sRGB so its darks keep their steps.

use bytemuck::{Pod, Zeroable};
use toy_kit::gpu::Texture;
use toy_kit::Gpu;

/// Furo the shader holds (five in hands, the valley's, the moon's, one spare).
pub const MAX_FURO: usize = 8;
const LIGHT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default)]
pub struct FuroU {
    pub rect: [f32; 4],
    pub uv: [f32; 4],
    pub s: [f32; 4],
    pub x: [f32; 4],
    pub lamp: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default)]
pub struct Uniform {
    pub screen: [f32; 4],
    pub out: [f32; 4],
    pub furo: [FuroU; MAX_FURO],
}

/// The painted plates, as the GPU holds them.
pub struct Plates {
    pub lanterns: Texture,
    pub scenery: Texture,
    pub washi: Texture,
}

struct Sized {
    size: [u32; 2],
    light: wgpu::TextureView,
    small: wgpu::TextureView,
    spare: wgpu::TextureView,
    furo_bind: wgpu::BindGroup,
    small_bind: wgpu::BindGroup,
    across_bind: wgpu::BindGroup,
    down_bind: wgpu::BindGroup,
    screen_bind: wgpu::BindGroup,
}

pub struct Show {
    uniform: wgpu::Buffer,
    clamp_s: wgpu::Sampler,
    repeat_s: wgpu::Sampler,
    furo_bgl: wgpu::BindGroupLayout,
    screen_bgl: wgpu::BindGroupLayout,
    furo_pipe: wgpu::RenderPipeline,
    small_pipe: wgpu::RenderPipeline,
    across_pipe: wgpu::RenderPipeline,
    down_pipe: wgpu::RenderPipeline,
    screen_pipe: wgpu::RenderPipeline,
    sized: Option<Sized>,
}

fn entry(binding: u32, ty: wgpu::BindingType) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT | wgpu::ShaderStages::VERTEX,
        ty,
        count: None,
    }
}

fn tex() -> wgpu::BindingType {
    wgpu::BindingType::Texture {
        sample_type: wgpu::TextureSampleType::Float { filterable: true },
        view_dimension: wgpu::TextureViewDimension::D2,
        multisampled: false,
    }
}

fn samp() -> wgpu::BindingType {
    wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering)
}

fn ubuf() -> wgpu::BindingType {
    wgpu::BindingType::Buffer {
        ty: wgpu::BufferBindingType::Uniform,
        has_dynamic_offset: false,
        min_binding_size: None,
    }
}

fn layout(gpu: &Gpu, label: &str, rest: &[wgpu::BindingType]) -> wgpu::BindGroupLayout {
    let mut e = vec![entry(0, ubuf())];
    for (i, t) in rest.iter().enumerate() {
        e.push(entry(i as u32 + 1, *t));
    }
    gpu.device
        .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some(label),
            entries: &e,
        })
}

fn pipeline(
    gpu: &Gpu,
    label: &str,
    body: &str,
    (vs, fs): (&str, &str),
    bgl: &wgpu::BindGroupLayout,
    format: wgpu::TextureFormat,
    blend: Option<wgpu::BlendState>,
) -> wgpu::RenderPipeline {
    let shader = gpu.shader(label, &format!("{}\n{body}", include_str!("show.wgsl")));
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
                entry_point: Some(vs),
                buffers: &[],
                compilation_options: Default::default(),
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some(fs),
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

fn target(gpu: &Gpu, label: &str, size: [u32; 2]) -> wgpu::TextureView {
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
        format: LIGHT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    })
    .create_view(&Default::default())
}

/// The light target's size for an output of `size` px: half.
pub fn light_size(size: [u32; 2]) -> [u32; 2] {
    [size[0].div_ceil(2).max(1), size[1].div_ceil(2).max(1)]
}

/// One of the show's passes.
struct Pass {
    label: &'static str,
    entries: (&'static str, &'static str),
    /// takes the furo's layout and adds (the lamps); else the screen's, replacing
    furo: bool,
    /// draws to the output; else to the light
    out: bool,
}

const fn pass(label: &'static str, fs: &'static str, furo: bool, out: bool) -> Pass {
    let vs = if furo { "vs_furo" } else { "vs_full" };
    Pass {
        label,
        entries: (vs, fs),
        furo,
        out,
    }
}

const PASSES: [Pass; 5] = [
    pass("lanterns-furo", "fs_furo", true, false),
    pass("lanterns-small", "fs_small", false, false),
    pass("lanterns-across", "fs_across", false, false),
    pass("lanterns-down", "fs_down", false, false),
    pass("lanterns-screen", "fs_screen", false, true),
];

/// The show being set up, a pass's pipeline per warming slice (all five at once took a slice past budget).
pub struct Building {
    uniform: wgpu::Buffer,
    clamp_s: wgpu::Sampler,
    repeat_s: wgpu::Sampler,
    furo_bgl: wgpu::BindGroupLayout,
    screen_bgl: wgpu::BindGroupLayout,
    pipes: Vec<wgpu::RenderPipeline>,
}

impl Building {
    pub fn new(gpu: &Gpu) -> Building {
        let uniform = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("lanterns-uniform"),
            size: std::mem::size_of::<Uniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let sampler = |mode| {
            gpu.device.create_sampler(&wgpu::SamplerDescriptor {
                address_mode_u: mode,
                address_mode_v: mode,
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                mipmap_filter: wgpu::MipmapFilterMode::Linear,
                ..Default::default()
            })
        };
        Building {
            uniform,
            clamp_s: sampler(wgpu::AddressMode::ClampToEdge),
            repeat_s: sampler(wgpu::AddressMode::Repeat),
            furo_bgl: layout(gpu, "lanterns-furo", &[tex(), tex(), samp()]),
            screen_bgl: layout(
                gpu,
                "lanterns-screen",
                &[tex(), tex(), tex(), samp(), samp()],
            ),
            pipes: Vec::new(),
        }
    }

    /// Builds the next pass's pipeline; the show once all are built.
    pub fn step(&mut self, gpu: &Gpu) -> Option<Show> {
        if let Some(&Pass {
            label,
            entries,
            furo,
            out,
        }) = PASSES.get(self.pipes.len())
        {
            let add = wgpu::BlendState {
                color: wgpu::BlendComponent {
                    src_factor: wgpu::BlendFactor::One,
                    dst_factor: wgpu::BlendFactor::One,
                    operation: wgpu::BlendOperation::Add,
                },
                alpha: wgpu::BlendComponent::REPLACE,
            };
            let (src, bgl) = match furo {
                true => (include_str!("furo.wgsl"), &self.furo_bgl),
                false => (include_str!("screen.wgsl"), &self.screen_bgl),
            };
            let format = if out { gpu.format } else { LIGHT };
            self.pipes.push(pipeline(
                gpu,
                label,
                src,
                entries,
                bgl,
                format,
                furo.then_some(add),
            ));
            return None;
        }
        let mut p = std::mem::take(&mut self.pipes).into_iter();
        let mut next = || p.next().expect("five passes");
        Some(Show {
            uniform: self.uniform.clone(),
            clamp_s: self.clamp_s.clone(),
            repeat_s: self.repeat_s.clone(),
            furo_bgl: self.furo_bgl.clone(),
            screen_bgl: self.screen_bgl.clone(),
            furo_pipe: next(),
            small_pipe: next(),
            across_pipe: next(),
            down_pipe: next(),
            screen_pipe: next(),
            sized: None,
        })
    }
}

impl Show {
    fn sized(&mut self, gpu: &Gpu, plates: &Plates, size: [u32; 2]) {
        if self.sized.as_ref().is_some_and(|s| s.size == size) {
            return;
        }
        let ls = light_size(size);
        let light = target(gpu, "lanterns-light", ls);
        let ss = [ls[0].div_ceil(4), ls[1].div_ceil(4)];
        let small = target(gpu, "lanterns-small", ss);
        let spare = target(gpu, "lanterns-spare", ss);
        // a stand-in for what a pass is writing (a pass can't read its own target)
        let blank = target(gpu, "lanterns-blank", [1, 1]);
        let furo_bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("lanterns-furo"),
            layout: &self.furo_bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.uniform.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&plates.lanterns.view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&plates.scenery.view),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::Sampler(&self.clamp_s),
                },
            ],
        });
        let screen = |reads_small: &wgpu::TextureView| {
            gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("lanterns-screen"),
                layout: &self.screen_bgl,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: self.uniform.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(&light),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::TextureView(reads_small),
                    },
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: wgpu::BindingResource::TextureView(&plates.washi.view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 4,
                        resource: wgpu::BindingResource::Sampler(&self.clamp_s),
                    },
                    wgpu::BindGroupEntry {
                        binding: 5,
                        resource: wgpu::BindingResource::Sampler(&self.repeat_s),
                    },
                ],
            })
        };
        let small_bind = screen(&blank);
        let across_bind = screen(&small);
        let down_bind = screen(&spare);
        let screen_bind = screen(&small);
        self.sized = Some(Sized {
            size,
            light,
            small,
            spare,
            furo_bind,
            small_bind,
            across_bind,
            down_bind,
            screen_bind,
        });
    }

    pub fn draw(
        &mut self,
        gpu: &Gpu,
        plates: &Plates,
        target: &wgpu::TextureView,
        size: [u32; 2],
        u: &Uniform,
        n: u32,
    ) {
        self.sized(gpu, plates, size);
        let Some(s) = &self.sized else { return };
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::bytes_of(u));
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        let pass = |enc: &mut wgpu::CommandEncoder,
                    view: &wgpu::TextureView,
                    pipe: &wgpu::RenderPipeline,
                    bind: &wgpu::BindGroup,
                    verts: u32,
                    inst: u32| {
            let mut p = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("lanterns"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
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
            p.draw(0..verts, 0..inst);
        };
        pass(&mut enc, &s.light, &self.furo_pipe, &s.furo_bind, 6, n);
        pass(&mut enc, &s.small, &self.small_pipe, &s.small_bind, 3, 1);
        pass(&mut enc, &s.spare, &self.across_pipe, &s.across_bind, 3, 1);
        pass(&mut enc, &s.small, &self.down_pipe, &s.down_bind, 3, 1);
        pass(&mut enc, target, &self.screen_pipe, &s.screen_bind, 3, 1);
        gpu.queue.submit([enc.finish()]);
    }
}
