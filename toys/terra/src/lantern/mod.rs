//! The Earth as a lantern slide: Terra's home drawn as Carpenter & Westley's astronomical rackwork slides
//! were seen (London, c. 1850; `SOURCES.md` › The lantern). Two passes: the slide (`slide.wgsl`: what the
//! painted glass lets through, into a half-float texture) and the lantern (`screen.wgsl`: the limelight,
//! the lens and the screen, with the toys' lights pricked through the slide, painted by `doors` into a
//! layer of their own).

mod home;
pub mod sound;

use toy_kit::globe::ground::{sampler, tex2d, tex_array};
use toy_kit::{Ctx, Globe, Gpu};

const SLIDE_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct LampUniform {
    a: [f32; 4],
    sun: [f32; 4],
    b: [f32; 4],
    c: [f32; 4],
}

/// What the lantern is doing this frame.
pub struct Shine {
    pub t: f64,
    /// The dissolver: 1 open, less while a card is up.
    pub open: f64,
    pub reduce_motion: bool,
    /// The sun's direction in the globe's world (x, y, z as `common.wgsl`'s `ground_at`).
    pub sun: [f64; 3],
}

struct Targets {
    size: [u32; 2],
    slide: wgpu::TextureView,
    pub holes: wgpu::TextureView,
    screen_bind: wgpu::BindGroup,
}

pub struct Lantern {
    slide_pipe: wgpu::RenderPipeline,
    tex_layout: wgpu::BindGroupLayout,
    lamp_layout: wgpu::BindGroupLayout,
    lamp_bind: wgpu::BindGroup,
    screen_pipe: wgpu::RenderPipeline,
    screen_layout: wgpu::BindGroupLayout,
    uniform: wgpu::Buffer,
    sampler: wgpu::Sampler,
    targets: Option<Targets>,
    tex_bind: Option<(u32, u32, wgpu::BindGroup)>,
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
    shader: &wgpu::ShaderModule,
    layouts: &[&wgpu::BindGroupLayout],
    format: wgpu::TextureFormat,
) -> wgpu::RenderPipeline {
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
                module: shader,
                entry_point: Some("vs_main"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: shader,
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

fn pass<'a>(
    enc: &'a mut wgpu::CommandEncoder,
    view: &'a wgpu::TextureView,
    clear: bool,
) -> wgpu::RenderPass<'a> {
    enc.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("lantern"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view,
            resolve_target: None,
            depth_slice: None,
            ops: wgpu::Operations {
                load: if clear {
                    wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT)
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

impl Lantern {
    pub fn new(gpu: &Gpu, globe: &Globe) -> Lantern {
        let tex_layout = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("slide textures"),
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
        let lamp_layout = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("lamp"),
                entries: &[uniform_entry(0)],
            });
        let uniform = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("lamp"),
            size: std::mem::size_of::<LampUniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let lamp_bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("lamp"),
            layout: &lamp_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            }],
        });
        let shader = gpu.shader(
            "lantern slide",
            &toy_kit::globe::wgsl(include_str!("slide.wgsl")),
        );
        let slide_pipe = pipeline(
            gpu,
            "lantern slide",
            &shader,
            &[&globe.view_layout, &tex_layout, &lamp_layout],
            SLIDE_FORMAT,
        );
        let screen_layout = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("lantern screen"),
                entries: &[tex2d(0), tex2d(1), sampler(2), uniform_entry(3)],
            });
        let shader = gpu.shader("lantern screen", include_str!("screen.wgsl"));
        let screen_pipe = pipeline(
            gpu,
            "lantern screen",
            &shader,
            &[&screen_layout],
            gpu.format,
        );
        let sampler = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("lantern"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        Lantern {
            slide_pipe,
            tex_layout,
            lamp_layout,
            lamp_bind,
            screen_pipe,
            screen_layout,
            uniform,
            sampler,
            targets: None,
            tex_bind: None,
        }
    }

    fn texture(
        gpu: &Gpu,
        label: &str,
        size: [u32; 2],
        format: wgpu::TextureFormat,
    ) -> wgpu::TextureView {
        gpu.texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width: size[0],
                height: size[1],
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

    fn targets(&mut self, gpu: &Gpu, size: [u32; 2]) {
        if self.targets.as_ref().is_some_and(|t| t.size == size) {
            return;
        }
        let slide = Self::texture(gpu, "lantern slide", size, SLIDE_FORMAT);
        let holes = Self::texture(gpu, "lantern holes", size, gpu.format);
        let screen_bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("lantern screen"),
            layout: &self.screen_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&slide),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&holes),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: self.uniform.as_entire_binding(),
                },
            ],
        });
        self.targets = Some(Targets {
            size,
            slide,
            holes,
            screen_bind,
        });
    }

    fn tex_bind(&mut self, gpu: &Gpu, globe: &Globe) {
        let months = globe.textures.land_months;
        if self.tex_bind.as_ref().is_some_and(|b| (b.0, b.1) == months) {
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
            label: Some("slide textures"),
            layout: &self.tex_layout,
            entries: &entries,
        });
        self.tex_bind = Some((months.0, months.1, bind));
    }

    /// The layer the toys' lights are pricked into (cleared each frame by `draw`'s caller painting it).
    pub fn holes(&mut self, gpu: &Gpu, size: [u32; 2]) -> &wgpu::TextureView {
        self.targets(gpu, size);
        &self.targets.as_ref().expect("targets").holes
    }

    /// The aperture's radius (points): the circle of light round the Earth's disc, growing to fill the
    /// screen as the reader comes down (a lantern can't, but a screen to read the Earth on must).
    pub fn aperture(globe: &Globe) -> f64 {
        let v = globe.view();
        let (w, h) = (v.width as f64 / v.ppp, v.height as f64 / v.ppp);
        let half_diag = 0.5 * (w * w + h * h).sqrt();
        // the lantern's circle of light is the screen's: wider than the phone, its rim crossing the top
        // and the foot of a tall screen (and the whole of it at last as the reader comes down)
        let r = (v.disc.r * 1.1).max(0.42 * w.max(h)).min(half_diag * 1.05);
        let u = ((globe.camera.zoom - 1.0) / 0.8).clamp(0.0, 1.0);
        r + (half_diag * 1.05 - r).max(0.0) * u * u * (3.0 - 2.0 * u)
    }

    /// The slide, then the lantern onto `target` (the holes layer must be painted already).
    pub fn draw(&mut self, ctx: &Ctx, globe: &Globe, shine: &Shine, target: &wgpu::TextureView) {
        let gpu = &ctx.gpu;
        let size = [ctx.width, ctx.height];
        self.targets(gpu, size);
        self.tex_bind(gpu, globe);
        let v = globe.view();
        let u = LampUniform {
            a: [
                shine.t as f32,
                if shine.reduce_motion { 0.0 } else { 1.0 },
                shine.open as f32,
                if shine.reduce_motion { 1.0 } else { 0.0 },
            ],
            sun: [
                shine.sun[0] as f32,
                shine.sun[1] as f32,
                shine.sun[2] as f32,
                1.0,
            ],
            b: [Self::aperture(globe) as f32, 0.07, 1.0, 0.0],
            c: [v.disc.cx as f32, v.disc.cy as f32, v.ppp as f32, 0.0],
        };
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::bytes_of(&u));
        let t = self.targets.as_ref().expect("targets");
        let tex = &self.tex_bind.as_ref().expect("textures").2;
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        {
            let mut rp = pass(&mut enc, &t.slide, true);
            rp.set_pipeline(&self.slide_pipe);
            rp.set_bind_group(0, globe.view_bind(), &[]);
            rp.set_bind_group(1, tex, &[]);
            rp.set_bind_group(2, &self.lamp_bind, &[]);
            rp.draw(0..3, 0..1);
        }
        {
            let mut rp = pass(&mut enc, target, false);
            rp.set_pipeline(&self.screen_pipe);
            rp.set_bind_group(0, &t.screen_bind, &[]);
            rp.draw(0..3, 0..1);
        }
        gpu.queue.submit([enc.finish()]);
        let _ = &self.lamp_layout;
    }
}

/// The sun's direction in the globe's world at a time (seconds since 1970, UTC): its declination by the
/// day of the year, its longitude by the hour (the equation of time left out: a quarter hour at most).
pub fn sun_at(unix: f64) -> [f64; 3] {
    let days = unix / 86_400.0;
    let doy = (days - 10_957.5).rem_euclid(365.2422); // from J2000 (Jan 1.5, 2000)
    let decl = -23.44f64.to_radians() * (std::f64::consts::TAU * (doy + 10.0) / 365.2422).cos();
    let hours = (unix / 3600.0).rem_euclid(24.0);
    let lon = (-15.0 * (hours - 12.0)).to_radians();
    // (common.wgsl: lat = asin(y), lon = atan2(x, z))
    [decl.cos() * lon.sin(), decl.sin(), decl.cos() * lon.cos()]
}
