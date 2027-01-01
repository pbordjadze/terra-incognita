//! The GPU's part, in the order the picture was made in 1870:
//!
//! 1. **The exposure** (`expose`, at each new plate): the land (`land.wgsl`) and the shapes the plate took
//!    (`sheet.rs`), drawn into a picture at half the screen's pixels, four samples a pixel: red is the
//!    exposure, green and blue the colourist's dye, laid by hand after.
//! 2. **The projection** (`project`, every frame): the plate as a thin glass positive in the wheel, shown by
//!    the lantern through its shutter (`plate.wgsl`): its tones, its pouring marks and flaws, the dye, the
//!    lens's softness at the edges, the light's fall-off, the jerk of the ratchet as each plate comes in.

use crate::sheet::{Sheet, Vert};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::later::Later;
use toy_kit::Gpu;

const LAND: &str = include_str!("land.wgsl");
const PLATE: &str = include_str!("plate.wgsl");
const SHAPES: &str = r#"
struct U { size: vec2<f32>, _p: vec2<f32> };
@group(0) @binding(0) var<uniform> u: U;
struct VO { @builtin(position) pos: vec4<f32>, @location(0) c: vec4<f32> };
@vertex fn vs_main(@location(0) p: vec2<f32>, @location(1) c: vec4<f32>) -> VO {
  var o: VO;
  o.pos = vec4<f32>(p.x / u.size.x * 2.0 - 1.0, 1.0 - p.y / u.size.y * 2.0, 0.0, 1.0);
  o.c = c;
  return o;
}
@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> { return vec4<f32>(i.c.rgb * i.c.a, i.c.a); }
"#;

/// The exposure's format: plain numbers, no colour space (it holds exposures and dyes, not colours).
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const SAMPLES: u32 = 4;
/// The longest side the exposure is made at.
const MOST_SIDE: f32 = 1400.0;

struct Pipes {
    land: wgpu::RenderPipeline,
    solid: wgpu::RenderPipeline,
    dye: wgpu::RenderPipeline,
}

pub struct Lantern {
    pub size: [u32; 2],
    msaa: wgpu::TextureView,
    exposure: wgpu::TextureView,
    pipes: Later<Pipes>,
    shapes_u: wgpu::Buffer,
    land_u: wgpu::Buffer,
    shapes_bind: wgpu::BindGroup,
    land_bind: wgpu::BindGroup,
    verts: wgpu::Buffer,
    cap: u64,
    plate: Backdrop,
}

/// The exposure's size for a screen this big.
pub fn exposure_size(w: u32, h: u32) -> [u32; 2] {
    let k = (0.5f32).min(MOST_SIDE / (w.max(h).max(1) as f32));
    [
        ((w as f32 * k) as u32).max(8),
        ((h as f32 * k) as u32).max(8),
    ]
}

fn target(gpu: &Gpu, size: [u32; 2], samples: u32, label: &str) -> wgpu::TextureView {
    let usage = if samples > 1 {
        wgpu::TextureUsages::RENDER_ATTACHMENT
    } else {
        wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING
    };
    gpu.texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: size[0],
            height: size[1],
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: samples,
        dimension: wgpu::TextureDimension::D2,
        format: FORMAT,
        usage,
        view_formats: &[],
    })
    .create_view(&Default::default())
}

fn uniform_layout(gpu: &Gpu, label: &str, stages: wgpu::ShaderStages) -> wgpu::BindGroupLayout {
    gpu.device
        .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some(label),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: stages,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        })
}

fn pipeline(
    gpu: &Gpu,
    label: &str,
    module: &wgpu::ShaderModule,
    bgl: &wgpu::BindGroupLayout,
    shapes: bool,
    writes: wgpu::ColorWrites,
) -> wgpu::RenderPipeline {
    let layout = gpu
        .device
        .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some(label),
            bind_group_layouts: &[Some(bgl)],
            immediate_size: 0,
        });
    let attrs = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x4];
    let buffers = [Some(wgpu::VertexBufferLayout {
        array_stride: std::mem::size_of::<Vert>() as u64,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes: &attrs,
    })];
    gpu.device
        .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(label),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module,
                entry_point: Some("vs_main"),
                buffers: if shapes { &buffers } else { &[] },
                compilation_options: Default::default(),
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState {
                count: SAMPLES,
                ..Default::default()
            },
            fragment: Some(wgpu::FragmentState {
                module,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: FORMAT,
                    blend: shapes.then(Gpu::over),
                    write_mask: writes,
                })],
                compilation_options: Default::default(),
            }),
            multiview_mask: None,
            cache: None,
        })
}

impl Lantern {
    pub fn new(gpu: &Gpu, screen: [u32; 2]) -> Lantern {
        let size = exposure_size(screen[0], screen[1]);
        let msaa = target(gpu, size, SAMPLES, "barnraising plate (samples)");
        let exposure = target(gpu, size, 1, "barnraising plate");
        let stages = wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT;
        let shapes_l = uniform_layout(gpu, "barnraising shapes", stages);
        let land_l = uniform_layout(gpu, "barnraising land", stages);
        let ubuf = |label: &str, size: u64| {
            gpu.buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let shapes_u = ubuf("barnraising shapes", 16);
        let land_u = ubuf("barnraising land", 64);
        let bind = |l: &wgpu::BindGroupLayout, b: &wgpu::Buffer| {
            gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: None,
                layout: l,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: b.as_entire_binding(),
                }],
            })
        };
        let shapes_bind = bind(&shapes_l, &shapes_u);
        let land_bind = bind(&land_l, &land_u);
        let cap = 1 << 20;
        let verts = Lantern::vbuf(gpu, cap);
        let pipes = {
            let gpu = gpu.clone();
            Later::new(move || {
                let land_m = gpu.shader("barnraising land", LAND);
                let shapes_m = gpu.shader("barnraising shapes", SHAPES);
                Pipes {
                    land: pipeline(
                        &gpu,
                        "barnraising land",
                        &land_m,
                        &land_l,
                        false,
                        wgpu::ColorWrites::ALL,
                    ),
                    solid: pipeline(
                        &gpu,
                        "barnraising shapes",
                        &shapes_m,
                        &shapes_l,
                        true,
                        wgpu::ColorWrites::ALL,
                    ),
                    dye: pipeline(
                        &gpu,
                        "barnraising dye",
                        &shapes_m,
                        &shapes_l,
                        true,
                        wgpu::ColorWrites::GREEN | wgpu::ColorWrites::BLUE,
                    ),
                }
            })
        };
        let plate = Backdrop::textured(gpu, "barnraising lantern", PLATE, &exposure);
        Lantern {
            size,
            msaa,
            exposure,
            pipes,
            shapes_u,
            land_u,
            shapes_bind,
            land_bind,
            verts,
            cap,
            plate,
        }
    }

    fn vbuf(gpu: &Gpu, bytes: u64) -> wgpu::Buffer {
        gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("barnraising shapes"),
            size: bytes,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    pub fn ready(&mut self) -> bool {
        self.pipes.ready() && self.plate.ready()
    }

    /// A new plate: the land and the sheet's shapes exposed. `land`: the hour, the day's seed, the dusk.
    pub fn expose(&mut self, gpu: &Gpu, sheet: &Sheet, land: [f32; 4]) {
        let cam = sheet.cam.uniform();
        let mut u = [0.0f32; 16];
        u[0] = self.size[0] as f32;
        u[1] = self.size[1] as f32;
        u[2..6].copy_from_slice(&land);
        u[8..16].copy_from_slice(&cam);
        gpu.queue
            .write_buffer(&self.land_u, 0, bytemuck::cast_slice(&u));
        gpu.queue.write_buffer(
            &self.shapes_u,
            0,
            bytemuck::cast_slice(&[self.size[0] as f32, self.size[1] as f32, 0.0, 0.0]),
        );
        let solid = sheet.sorted.len();
        let dyes = sheet.dyes.len();
        let bytes = ((solid + dyes) * std::mem::size_of::<Vert>()) as u64;
        if bytes > self.cap {
            self.cap = bytes.next_power_of_two();
            self.verts = Lantern::vbuf(gpu, self.cap);
        }
        if solid > 0 {
            gpu.queue
                .write_buffer(&self.verts, 0, bytemuck::cast_slice(&sheet.sorted));
        }
        if dyes > 0 {
            let at = (solid * std::mem::size_of::<Vert>()) as u64;
            gpu.queue
                .write_buffer(&self.verts, at, bytemuck::cast_slice(&sheet.dyes));
        }
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        {
            let pipes = self.pipes.wait();
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("barnraising exposure"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.msaa,
                    resolve_target: Some(&self.exposure),
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::WHITE),
                        store: wgpu::StoreOp::Discard,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&pipes.land);
            pass.set_bind_group(0, &self.land_bind, &[]);
            pass.draw(0..3, 0..1);
            pass.set_bind_group(0, &self.shapes_bind, &[]);
            pass.set_vertex_buffer(0, self.verts.slice(..));
            if solid > 0 {
                pass.set_pipeline(&pipes.solid);
                pass.draw(0..solid as u32, 0..1);
            }
            if dyes > 0 {
                pass.set_pipeline(&pipes.dye);
                pass.draw(solid as u32..(solid + dyes) as u32, 0..1);
            }
        }
        gpu.queue.submit([enc.finish()]);
    }

    /// The lantern shows the plate on the screen.
    pub fn project(
        &mut self,
        gpu: &Gpu,
        target: &wgpu::TextureView,
        screen: [u32; 2],
        t: f32,
        p: [f32; 8],
    ) {
        let params = BackdropParams {
            time: t,
            scale: 1.0,
            center: [0.0, 0.0],
            p,
        };
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        self.plate.render(gpu, &mut enc, target, screen, &params);
        gpu.queue.submit([enc.finish()]);
    }
}
