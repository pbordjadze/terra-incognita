//! The studio and the set on the GPU (`tube.wgsl`): the cameras' texture (three black-and-white signals, one a
//! channel, at a surveillance camera's few lines), the synthesizer's picture, and the set that shows the
//! broadcast on the screen. The cameras and the synthesizer run thirty times a second, as NTSC's frames came;
//! the set draws every frame, for the magnet. Nothing is kept from one picture to the next (the feedback is
//! summed in the shader), so a picture is the same however often the toy is drawn.

use toy_kit::paint::Painter;
use toy_kit::Gpu;

/// The lines of an NTSC picture that carry it (of 525).
pub const LINES: u32 = 486;

#[repr(C)]
#[derive(Clone, Copy, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Uniform {
    pub size: [f32; 2],
    pub cam: [f32; 2],
    pub right: [f32; 4],
    pub fwd: [f32; 4],
    pub up: [f32; 4],
    pub yoke: [f32; 4],
    pub yoke2: [f32; 4],
    pub magnet: [f32; 4],
    pub knobs: [f32; 4],
    pub fb: [f32; 4],
    pub out: [f32; 4],
}

/// The three pipelines, made on a thread of their own from `new` (a cold driver can take longer than a
/// warming slice may).
pub struct Pipes {
    layout: wgpu::BindGroupLayout,
    cameras: wgpu::RenderPipeline,
    synth: wgpu::RenderPipeline,
    set: wgpu::RenderPipeline,
}

pub fn pipes(gpu: &Gpu) -> toy_kit::later::Later<Pipes> {
    let gpu = gpu.clone();
    toy_kit::later::Later::new(move || Pipes::new(&gpu))
}

impl Pipes {
    fn new(gpu: &Gpu) -> Pipes {
        let shader = gpu.shader("jindo tube", include_str!("tube.wgsl"));
        let tex = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        };
        let layout = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("jindo"),
                entries: &[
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
                    tex(1),
                    tex(2),
                    wgpu::BindGroupLayoutEntry {
                        binding: 3,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                        count: None,
                    },
                ],
            });
        let pl = gpu
            .device
            .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("jindo"),
                bind_group_layouts: &[Some(&layout)],
                immediate_size: 0,
            });
        let make = |fs: &str, format| pipeline(gpu, &pl, &shader, fs, format);
        Pipes {
            cameras: make("fs_cameras", CAM_FORMAT),
            synth: make("fs_synth", CAM_FORMAT),
            set: make("fs_set", gpu.format),
            layout,
        }
    }
}

const CAM_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

fn pipeline(
    gpu: &Gpu,
    layout: &wgpu::PipelineLayout,
    shader: &wgpu::ShaderModule,
    fs: &str,
    format: wgpu::TextureFormat,
) -> wgpu::RenderPipeline {
    gpu.device
        .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(fs),
            layout: Some(layout),
            vertex: wgpu::VertexState {
                module: shader,
                entry_point: Some("vs_full"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: shader,
                entry_point: Some(fs),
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

/// The textures at one screen size, and the bind groups that read them.
struct Sized {
    cam: [u32; 2],
    camera: wgpu::TextureView,
    /// the synthesizer's picture; the cameras' pass binds it unread, the synthesizer's reads the cameras and
    /// writes it, the set's reads it
    feed: wgpu::TextureView,
    cameras_bg: wgpu::BindGroup,
    synth_bg: wgpu::BindGroup,
    set_bg: wgpu::BindGroup,
}

pub struct Tube {
    ubuf: wgpu::Buffer,
    sampler: wgpu::Sampler,
    pub painter: Painter,
    sized: Option<Sized>,
    /// the screen takes sRGB (the set's output is written in its gamma)
    pub srgb: bool,
}

impl Tube {
    pub fn new(gpu: &Gpu) -> Tube {
        Tube {
            ubuf: gpu.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("jindo u"),
                size: std::mem::size_of::<Uniform>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
            sampler: gpu.device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("jindo"),
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                address_mode_u: wgpu::AddressMode::MirrorRepeat,
                address_mode_v: wgpu::AddressMode::ClampToEdge,
                ..Default::default()
            }),
            painter: Painter::with_format(gpu, CAM_FORMAT),
            sized: None,
            srgb: false,
        }
    }

    /// The cameras' size for a screen: NTSC's lines tall (fewer on a small screen), and as wide as a
    /// surveillance camera of the day resolved, about three quarters of the lines for the picture's width.
    pub fn cam_size(screen: [u32; 2]) -> [u32; 2] {
        let (w, h) = (screen[0].max(1) as f64, screen[1].max(1) as f64);
        let lines = (LINES as f64).min((h / 2.0).max(8.0));
        let wide = (lines * w / h * 0.75).clamp(8.0, 720.0);
        [wide.round() as u32, lines.round() as u32]
    }

    /// The cameras' texture size now.
    pub fn cam(&self) -> [u32; 2] {
        self.sized.as_ref().map(|s| s.cam).unwrap_or([8, 8])
    }

    /// Makes the textures for a screen (and forgets the last picture).
    pub fn resize(&mut self, gpu: &Gpu, pipes: &Pipes, screen: [u32; 2]) {
        let cam = Tube::cam_size(screen);
        if self.sized.as_ref().is_some_and(|s| s.cam == cam) {
            return;
        }
        let tex = |label| {
            gpu.texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size: wgpu::Extent3d {
                    width: cam[0],
                    height: cam[1],
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: CAM_FORMAT,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
            .create_view(&Default::default())
        };
        let camera = tex("jindo cameras");
        let feed = tex("jindo synthesizer");
        let bg = |a: &wgpu::TextureView, b: &wgpu::TextureView| {
            gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("jindo"),
                layout: &pipes.layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: self.ubuf.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(a),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::TextureView(b),
                    },
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: wgpu::BindingResource::Sampler(&self.sampler),
                    },
                ],
            })
        };
        let cameras_bg = bg(&feed, &feed);
        let synth_bg = bg(&camera, &camera);
        let set_bg = bg(&feed, &camera);
        // black until the first picture
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        clear(&mut enc, &feed);
        gpu.queue.submit([enc.finish()]);
        self.sized = Some(Sized {
            cam,
            camera,
            feed,
            cameras_bg,
            synth_bg,
            set_bg,
        });
    }

    /// A new picture: the cameras, the torches painted into theirs (the painter's shapes), and the
    /// synthesizer.
    pub fn shoot(&mut self, gpu: &Gpu, pipes: &Pipes, u: &Uniform) {
        let Some(s) = self.sized.as_ref() else {
            return;
        };
        gpu.queue.write_buffer(&self.ubuf, 0, bytemuck::bytes_of(u));
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        full(&mut enc, &s.camera, &pipes.cameras, &s.cameras_bg);
        self.painter.render(gpu, &mut enc, &s.camera, s.cam, None);
        full(&mut enc, &s.feed, &pipes.synth, &s.synth_bg);
        gpu.queue.submit([enc.finish()]);
    }

    /// The set: the newest picture on the screen, with the magnet.
    pub fn show(&self, gpu: &Gpu, pipes: &Pipes, u: &Uniform, target: &wgpu::TextureView) {
        let Some(s) = self.sized.as_ref() else {
            return;
        };
        gpu.queue.write_buffer(&self.ubuf, 0, bytemuck::bytes_of(u));
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        full(&mut enc, target, &pipes.set, &s.set_bg);
        gpu.queue.submit([enc.finish()]);
    }
}

fn clear(enc: &mut wgpu::CommandEncoder, view: &wgpu::TextureView) {
    enc.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("jindo clear"),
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
}

fn full(
    enc: &mut wgpu::CommandEncoder,
    view: &wgpu::TextureView,
    pipe: &wgpu::RenderPipeline,
    bg: &wgpu::BindGroup,
) {
    let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("jindo"),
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
    pass.set_pipeline(pipe);
    pass.set_bind_group(0, bg, &[]);
    pass.draw(0..3, 0..1);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cameras_are_a_few_hundred_lines_at_any_size() {
        assert_eq!(Tube::cam_size([1179, 2556])[1], LINES);
        for s in [[1, 1], [0, 0], [1920, 1080], [2064, 2752], [40, 3000]] {
            let c = Tube::cam_size(s);
            assert!(
                (8..=720).contains(&c[0]) && (8..=LINES).contains(&c[1]),
                "{s:?} {c:?}"
            );
        }
    }
}
