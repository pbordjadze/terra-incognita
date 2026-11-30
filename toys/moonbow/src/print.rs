//! The print and its projection. Each drawing (fourteen a second, the speed Méliès's films were shown at) is
//! made once into `frame`, a film frame at a fraction of the screen's pixels: first the photograph, a grey
//! picture of a painted stage, then the colourists' dyes laid over it, each colourist one paint, each frame
//! painted anew by hand (`print.wgsl`). Every screen frame then projects the current film frame
//! (`project.wgsl`): the gate's weave, the arc lamp's flicker and hot centre, the dust of a worn print.

use toy_kit::Gpu;

/// Drawings a second: Méliès showed his films at 12 to 16 frames a second; the restored *Voyage dans la
/// Lune* runs at 16, and Méliès preferred 12 to 14.
pub const HZ: f64 = 14.0;
/// The film frame's pixels as a share of the screen's (the grain is the film's, not the screen's).
const FILM_SCALE: f32 = 0.5;
/// The film frame's longest side at most (a big iPad's screen needs no bigger print).
const FILM_MAX: u32 = 1400;

/// What one drawing needs: the stage, the bow, the bands and how far each has flooded.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, Default)]
pub struct PrintU {
    /// film px wide, high, the drawing's number, its time (seconds)
    pub a: [f32; 4],
    /// the stage's height over its width, the horizon's height (stage units), the vanishing point's x,
    /// the floods' origin (radians)
    pub stage: [f32; 4],
    /// the bow's centre x, y (stage units), stage units a degree, the spray (0 low water .. 1 flood)
    pub bow: [f32; 4],
    /// the second bow (0..1), the first bow's middle and the second's (degrees), Reduce Motion (0/1)
    pub look: [f32; 4],
    /// each band: inner, outer (degrees), fill 0..1, sparkle 0..1
    pub bands: [[f32; 4]; 12],
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, Default)]
struct ProjectU {
    /// screen px wide, high, the drawing's number, Reduce Motion (0/1)
    a: [f32; 4],
}

pub struct Print {
    frame: wgpu::TextureView,
    size: [u32; 2],
    print_pipe: wgpu::RenderPipeline,
    print_u: wgpu::Buffer,
    print_bind: wgpu::BindGroup,
    project_pipe: wgpu::RenderPipeline,
    project_u: wgpu::Buffer,
    project_layout: wgpu::BindGroupLayout,
    project_bind: wgpu::BindGroup,
    sampler: wgpu::Sampler,
    /// the drawing now in `frame` (None: make one)
    pub drawn: Option<i64>,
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

/// The film frame's size for a screen of `screen` pixels.
pub fn film_size(screen: [u32; 2]) -> [u32; 2] {
    let s = (screen[0].max(screen[1]) as f32 * FILM_SCALE).min(FILM_MAX as f32)
        / screen[0].max(screen[1]).max(1) as f32;
    [
        ((screen[0] as f32 * s).round() as u32).max(8),
        ((screen[1] as f32 * s).round() as u32).max(8),
    ]
}

fn film(gpu: &Gpu, size: [u32; 2]) -> wgpu::TextureView {
    gpu.texture(&wgpu::TextureDescriptor {
        label: Some("moonbow film"),
        size: wgpu::Extent3d {
            width: size[0],
            height: size[1],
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

fn project_bind(
    gpu: &Gpu,
    layout: &wgpu::BindGroupLayout,
    u: &wgpu::Buffer,
    frame: &wgpu::TextureView,
    sampler: &wgpu::Sampler,
) -> wgpu::BindGroup {
    gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("moonbow project"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: u.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(frame),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::Sampler(sampler),
            },
        ],
    })
}

fn buffer(gpu: &Gpu, label: &str, size: u64) -> wgpu::Buffer {
    gpu.buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

impl Print {
    pub fn new(gpu: &Gpu, screen: [u32; 2]) -> Print {
        let size = film_size(screen);
        let frame = film(gpu, size);
        let dev = &gpu.device;
        let print_layout = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("moonbow print"),
            entries: &[uniform_entry(0)],
        });
        let print_u = buffer(gpu, "moonbow print", std::mem::size_of::<PrintU>() as u64);
        let print_bind = dev.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("moonbow print"),
            layout: &print_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: print_u.as_entire_binding(),
            }],
        });
        let shader = gpu.shader("moonbow print", include_str!("print.wgsl"));
        let print_pipe = gpu.fullscreen_pipeline("moonbow print", &shader, &[&print_layout], None);
        let project_layout = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("moonbow project"),
            entries: &[
                uniform_entry(0),
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let project_u = buffer(gpu, "moonbow project", 16);
        let sampler = dev.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("moonbow film"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let project_bind = project_bind(gpu, &project_layout, &project_u, &frame, &sampler);
        let shader = gpu.shader("moonbow project", include_str!("project.wgsl"));
        let project_pipe =
            gpu.fullscreen_pipeline("moonbow project", &shader, &[&project_layout], None);
        Print {
            frame,
            size,
            print_pipe,
            print_u,
            print_bind,
            project_pipe,
            project_u,
            project_layout,
            project_bind,
            sampler,
            drawn: None,
        }
    }

    /// The screen changed: a new film frame of the new shape, drawn afresh.
    pub fn resize(&mut self, gpu: &Gpu, screen: [u32; 2]) {
        let size = film_size(screen);
        if size != self.size {
            self.size = size;
            self.frame = film(gpu, size);
            self.project_bind = project_bind(
                gpu,
                &self.project_layout,
                &self.project_u,
                &self.frame,
                &self.sampler,
            );
        }
        self.drawn = None;
    }

    /// Fits the film frame to a screen of `screen` pixels (a new one only if its shape changed).
    pub fn fit(&mut self, gpu: &Gpu, screen: [u32; 2]) {
        if film_size(screen) != self.size {
            self.resize(gpu, screen);
        }
    }

    pub fn size(&self) -> [u32; 2] {
        self.size
    }

    /// Makes drawing number `drawing` (its uniform `u`) into the film frame: the photograph and its dyes.
    pub fn make(&mut self, gpu: &Gpu, enc: &mut wgpu::CommandEncoder, u: &PrintU, drawing: i64) {
        gpu.queue
            .write_buffer(&self.print_u, 0, bytemuck::bytes_of(u));
        let mut pass = pass(enc, &self.frame, "moonbow print");
        pass.set_pipeline(&self.print_pipe);
        pass.set_bind_group(0, &self.print_bind, &[]);
        pass.draw(0..3, 0..1);
        self.drawn = Some(drawing);
    }

    /// Projects the film frame onto the screen.
    pub fn project(
        &self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        screen: [u32; 2],
        reduce_motion: bool,
    ) {
        let u = ProjectU {
            a: [
                screen[0] as f32,
                screen[1] as f32,
                self.drawn.unwrap_or(0) as f32,
                if reduce_motion { 1.0 } else { 0.0 },
            ],
        };
        gpu.queue
            .write_buffer(&self.project_u, 0, bytemuck::bytes_of(&u));
        let mut pass = pass(enc, target, "moonbow project");
        pass.set_pipeline(&self.project_pipe);
        pass.set_bind_group(0, &self.project_bind, &[]);
        pass.draw(0..3, 0..1);
    }
}

fn pass<'a>(
    enc: &'a mut wgpu::CommandEncoder,
    view: &'a wgpu::TextureView,
    label: &'a str,
) -> wgpu::RenderPass<'a> {
    enc.begin_render_pass(&wgpu::RenderPassDescriptor {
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
    })
}
