//! The rostrum camera's colour film. The 1982 *Noggin* was shot in colour (SOURCES.md), and the
//! kit's film (`toy_kit::film`) keeps one grey a cell, so the toy has its own: the table is drawn into
//! `scene` when an exposure is due (24 a second), printed once into `shown` through `print.wgsl` (the
//! lens, the rostrum's two lamps, the colour stock's curve and grain, the gate's weave, dust), and
//! `shown` is put on the screen every frame.

use toy_kit::later::Later;
use toy_kit::Gpu;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct P {
    size: [f32; 2],
    drawing: f32,
    _pad: f32,
    a: [f32; 4],
    b: [f32; 4],
    c: [f32; 4],
}

const PRELUDE: &str = r#"
struct P {
  size: vec2<f32>,
  drawing: f32,
  _pad: f32,
  a: vec4<f32>,
  b: vec4<f32>,
  c: vec4<f32>,
};
@group(0) @binding(0) var<uniform> p: P;
@group(0) @binding(1) var src: texture_2d<f32>;
@group(0) @binding(2) var lin: sampler;

@vertex fn vs_main(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
  let x = f32((i << 1u) & 2u);
  let y = f32(i & 2u);
  return vec4<f32>(x * 2.0 - 1.0, 1.0 - y * 2.0, 0.0, 1.0);
}

fn hash(q: vec2<f32>) -> f32 { return fract(sin(dot(q, vec2<f32>(127.1, 311.7))) * 43758.5453); }

@fragment fn fs_blit(@builtin(position) fc: vec4<f32>) -> @location(0) vec4<f32> {
  return textureLoad(src, vec2<i32>(fc.xy), 0);
}
"#;

/// What the print is told each exposure: the gate (`a`: weave x, y px, flicker, still), the lamps
/// (`b`: White's lamp, Black's, the board's middle x, y px), and (`c`: the way from Black's edge to
/// White's on the screen, x, y; the board's half side px; unused).
#[derive(Clone, Copy, Default)]
pub struct Exposure {
    pub gate: [f32; 4],
    pub lamps: [f32; 4],
    pub way: [f32; 4],
}

struct Pipes {
    print: wgpu::RenderPipeline,
    blit: wgpu::RenderPipeline,
}

pub struct Cine {
    /// the table as laid this exposure
    pub scene: wgpu::TextureView,
    scene_tex: wgpu::Texture,
    shown: wgpu::TextureView,
    pipes: Later<Pipes>,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    ubuf: wgpu::Buffer,
    to_print: wgpu::BindGroup,
    to_show: wgpu::BindGroup,
    size: [u32; 2],
    hz: f64,
    /// the exposure last printed (None: print one)
    pub drawn: Option<i64>,
}

fn target(gpu: &Gpu, label: &str, size: [u32; 2]) -> wgpu::Texture {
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
        format: gpu.format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT
            | wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    })
}

impl Cine {
    /// `wgsl` holds the print's `fs_main` (the prelude above goes before it); a new exposure `hz` times
    /// a second.
    pub fn new(gpu: &Gpu, label: &str, wgsl: &str, hz: f64, size: [u32; 2]) -> Cine {
        let entry = |binding, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty,
            count: None,
        };
        let layout = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some(label),
                entries: &[
                    entry(
                        0,
                        wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                    ),
                    entry(
                        1,
                        wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: true },
                            view_dimension: wgpu::TextureViewDimension::D2,
                            multisampled: false,
                        },
                    ),
                    entry(
                        2,
                        wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    ),
                ],
            });
        let pipes = {
            let (gpu, layout, label) = (gpu.clone(), layout.clone(), label.to_string());
            let src = format!("{PRELUDE}\n{wgsl}");
            Later::new(move || {
                let shader = gpu.shader(&label, &src);
                Pipes {
                    print: gpu.fullscreen_pipeline(&label, &shader, &[&layout], None),
                    blit: blit_pipeline(&gpu, &shader, &layout),
                }
            })
        };
        let sampler = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let ubuf = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some(label),
            size: std::mem::size_of::<P>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let (scene_tex, shown, to_print, to_show) = targets(gpu, &layout, &ubuf, &sampler, size);
        Cine {
            scene: scene_tex.create_view(&Default::default()),
            scene_tex,
            shown,
            pipes,
            layout,
            sampler,
            ubuf,
            to_print,
            to_show,
            size,
            hz,
            drawn: None,
        }
    }

    /// The scene's texture, to lay a picture into.
    pub fn scene_texture(&self) -> &wgpu::Texture {
        &self.scene_tex
    }

    /// Whether its pipelines are made (for the toy's `warm`).
    pub fn ready(&mut self) -> bool {
        self.pipes.ready()
    }

    pub fn resize(&mut self, gpu: &Gpu, size: [u32; 2]) {
        if size == self.size {
            return;
        }
        let (scene, shown, a, b) = targets(gpu, &self.layout, &self.ubuf, &self.sampler, size);
        self.scene = scene.create_view(&Default::default());
        (self.scene_tex, self.shown, self.to_print, self.to_show) = (scene, shown, a, b);
        self.size = size;
        self.drawn = None;
    }

    /// The exposure due at `t`; if none is (the last still shows), shows it on `out` now and says None.
    pub fn next(&mut self, gpu: &Gpu, out: &wgpu::TextureView, t: f64) -> Option<i64> {
        let d = (t * self.hz).floor() as i64;
        if self.drawn == Some(d) {
            let mut enc = gpu.device.create_command_encoder(&Default::default());
            self.show(&mut enc, out);
            gpu.queue.submit([enc.finish()]);
            return None;
        }
        Some(d)
    }

    /// Prints the scene (laid this frame) as exposure `d`.
    pub fn print(&mut self, gpu: &Gpu, enc: &mut wgpu::CommandEncoder, d: i64, e: &Exposure) {
        let u = P {
            size: [self.size[0] as f32, self.size[1] as f32],
            drawing: (d % 10_000) as f32,
            _pad: 0.0,
            a: e.gate,
            b: e.lamps,
            c: e.way,
        };
        gpu.queue
            .write_buffer(&self.ubuf, 0, bytemuck::bytes_of(&u));
        let pipes = self.pipes.wait();
        let mut rp = pass(enc, &self.shown, "chess print");
        rp.set_pipeline(&pipes.print);
        rp.set_bind_group(0, &self.to_print, &[]);
        rp.draw(0..3, 0..1);
        drop(rp);
        self.drawn = Some(d);
    }

    /// Shows the last print on `out`.
    pub fn show(&mut self, enc: &mut wgpu::CommandEncoder, out: &wgpu::TextureView) {
        let mut rp = pass(enc, out, "chess show");
        rp.set_pipeline(&self.pipes.wait().blit);
        rp.set_bind_group(0, &self.to_show, &[]);
        rp.draw(0..3, 0..1);
    }
}

fn targets(
    gpu: &Gpu,
    layout: &wgpu::BindGroupLayout,
    ubuf: &wgpu::Buffer,
    sampler: &wgpu::Sampler,
    size: [u32; 2],
) -> (
    wgpu::Texture,
    wgpu::TextureView,
    wgpu::BindGroup,
    wgpu::BindGroup,
) {
    let scene = target(gpu, "chess scene", size);
    let shown = target(gpu, "chess shown", size).create_view(&Default::default());
    let bind = |view: &wgpu::TextureView| {
        gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("chess cine"),
            layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: ubuf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
            ],
        })
    };
    let (a, b) = (bind(&scene.create_view(&Default::default())), bind(&shown));
    (scene, shown, a, b)
}

fn pass<'a>(
    enc: &'a mut wgpu::CommandEncoder,
    view: &wgpu::TextureView,
    label: &str,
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

fn blit_pipeline(
    gpu: &Gpu,
    shader: &wgpu::ShaderModule,
    layout: &wgpu::BindGroupLayout,
) -> wgpu::RenderPipeline {
    let pl = gpu
        .device
        .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("chess show"),
            bind_group_layouts: &[Some(layout)],
            immediate_size: 0,
        });
    gpu.device
        .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("chess show"),
            layout: Some(&pl),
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
                entry_point: Some("fs_blit"),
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
