//! The animation stand on the GPU: the background drawing (its peaks a cut-out laid on
//! it), the drawn figures and the small drawn pieces photographed into one frame (`scene`, at half the
//! screen's pixels, with its depth), then printed onto the screen through the film (`film.wgsl`, the kit's
//! backdrop). A new frame is photographed only 18 times a second; the print is laid every frame the
//! screen asks for.

use crate::look::Pose;
use crate::school::Sprite;
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::later::Later;
use toy_kit::Gpu;

const COMMON: &str = include_str!("common.wgsl");
const SET: &str = include_str!("set.wgsl");
const ORCA: &str = include_str!("orca.wgsl");
const PIECES: &str = include_str!("pieces.wgsl");
const FILM: &str = include_str!("film.wgsl");

/// The most orcas in one frame: every seat's and the pod's.
pub const FIGURES: usize = 8;
const SPRITES: usize = crate::school::MOST;
const COLOUR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

/// One orca as the GPU takes it (`orca.wgsl`'s `VI`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Figure {
    pub a: [[f32; 4]; 8],
}

/// What every pass shares (`common.wgsl`'s `U`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Uni {
    pub size: [f32; 2],
    pub k: f32,
    pub yc: f32,
    pub cx: f32,
    pub cy: f32,
    pub t: f32,
    pub tilt: f32,
    pub ball: [f32; 4],
    pub misc: [f32; 4],
}

struct Pipes {
    set: wgpu::RenderPipeline,
    puppet: wgpu::RenderPipeline,
    opaque: wgpu::RenderPipeline,
    air: wgpu::RenderPipeline,
}

pub struct Stage {
    pub size: [u32; 2],
    scene: wgpu::TextureView,
    depth: wgpu::TextureView,
    uni: wgpu::Buffer,
    bind: wgpu::BindGroup,
    figures: wgpu::Buffer,
    opaque: wgpu::Buffer,
    air: wgpu::Buffer,
    pipes: Later<Pipes>,
    film: Backdrop,
}

fn target(
    gpu: &Gpu,
    size: [u32; 2],
    format: wgpu::TextureFormat,
    label: &str,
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

fn attrs(n: u32) -> Vec<wgpu::VertexAttribute> {
    (0..n)
        .map(|i| wgpu::VertexAttribute {
            format: wgpu::VertexFormat::Float32x4,
            offset: 16 * i as u64,
            shader_location: i,
        })
        .collect()
}

fn make(gpu: &Gpu, bgl: &wgpu::BindGroupLayout) -> Pipes {
    let dev = &gpu.device;
    let layout = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("carousel"),
        bind_group_layouts: &[Some(bgl)],
        immediate_size: 0,
    });
    let set = gpu.shader("carousel set", &format!("{COMMON}\n{SET}"));
    let puppet = gpu.shader("carousel orcas", &format!("{COMMON}\n{ORCA}"));
    let tin = gpu.shader("carousel pieces", &format!("{COMMON}\n{PIECES}"));
    let fig_attrs = attrs(8);
    let spr_attrs = attrs(4);
    let pipe = |label: &str,
                module: &wgpu::ShaderModule,
                fs: &str,
                buffers: &[Option<wgpu::VertexBufferLayout>],
                depth: (bool, wgpu::CompareFunction),
                blend: Option<wgpu::BlendState>| {
        dev.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(label),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module,
                entry_point: Some("vs_main"),
                buffers,
                compilation_options: Default::default(),
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH,
                depth_write_enabled: Some(depth.0),
                depth_compare: Some(depth.1),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module,
                entry_point: Some(fs),
                targets: &[Some(wgpu::ColorTargetState {
                    format: COLOUR,
                    blend,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            multiview_mask: None,
            cache: None,
        })
    };
    let fig = [Some(wgpu::VertexBufferLayout {
        array_stride: std::mem::size_of::<Figure>() as u64,
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: &fig_attrs,
    })];
    let spr = [Some(wgpu::VertexBufferLayout {
        array_stride: std::mem::size_of::<Sprite>() as u64,
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: &spr_attrs,
    })];
    use wgpu::CompareFunction as C;
    Pipes {
        set: pipe(
            "carousel set",
            &set,
            "fs_main",
            &[],
            (false, C::Always),
            None,
        ),
        // laid over, so the pen's edge is drawn across a pixel and the sea shows between lines
        puppet: pipe(
            "carousel orcas",
            &puppet,
            "fs_main",
            &fig,
            (true, C::Less),
            Some(Gpu::over()),
        ),
        opaque: pipe(
            "carousel pieces",
            &tin,
            "fs_opaque",
            &spr,
            (true, C::Less),
            None,
        ),
        air: pipe(
            "carousel air",
            &tin,
            "fs_air",
            &spr,
            (false, C::LessEqual),
            Some(Gpu::over()),
        ),
    }
}

impl Stage {
    pub fn new(gpu: &Gpu, screen: [u32; 2]) -> Stage {
        let size = [(screen[0] / 2).max(1), (screen[1] / 2).max(1)];
        let scene = target(gpu, size, COLOUR, "carousel scene");
        let depth = target(gpu, size, DEPTH, "carousel depth");
        let uni = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("carousel uniform"),
            size: std::mem::size_of::<Uni>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let buf = |label: &str, bytes: usize| {
            gpu.buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size: bytes as u64,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let figures = buf("carousel figures", FIGURES * std::mem::size_of::<Figure>());
        let opaque = buf("carousel pieces", SPRITES * std::mem::size_of::<Sprite>());
        let air = buf("carousel air", SPRITES / 2 * std::mem::size_of::<Sprite>());
        let bgl = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("carousel"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            });
        let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("carousel"),
            layout: &bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uni.as_entire_binding(),
            }],
        });
        let g = gpu.clone();
        let pipes = Later::new(move || make(&g, &bgl));
        let film = Backdrop::textured(gpu, "carousel film", FILM, &scene);
        Stage {
            size,
            scene,
            depth,
            uni,
            bind,
            figures,
            opaque,
            air,
            pipes,
            film,
        }
    }

    pub fn ready(&mut self) -> bool {
        // both, polled each time, so neither waits on the other
        let a = self.pipes.ready();
        let b = self.film.ready();
        a && b
    }

    /// Photograph one frame of the set.
    pub fn shoot(
        &mut self,
        gpu: &Gpu,
        uni: &Uni,
        figs: &[Figure],
        opaque: &[Sprite],
        air: &[Sprite],
    ) {
        let figs = &figs[..figs.len().min(FIGURES)];
        let opaque = &opaque[..opaque.len().min(SPRITES)];
        let air = &air[..air.len().min(SPRITES / 2)];
        gpu.queue
            .write_buffer(&self.uni, 0, bytemuck::bytes_of(uni));
        if !figs.is_empty() {
            gpu.queue
                .write_buffer(&self.figures, 0, bytemuck::cast_slice(figs));
        }
        if !opaque.is_empty() {
            gpu.queue
                .write_buffer(&self.opaque, 0, bytemuck::cast_slice(opaque));
        }
        if !air.is_empty() {
            gpu.queue
                .write_buffer(&self.air, 0, bytemuck::cast_slice(air));
        }
        let pipes = self.pipes.wait();
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("carousel scene"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.scene,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::WHITE),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_bind_group(0, &self.bind, &[]);
            pass.set_pipeline(&pipes.set);
            pass.draw(0..3, 0..1);
            if !figs.is_empty() {
                pass.set_pipeline(&pipes.puppet);
                pass.set_vertex_buffer(0, self.figures.slice(..));
                pass.draw(0..6, 0..figs.len() as u32);
            }
            if !opaque.is_empty() {
                pass.set_pipeline(&pipes.opaque);
                pass.set_vertex_buffer(0, self.opaque.slice(..));
                pass.draw(0..6, 0..opaque.len() as u32);
            }
            if !air.is_empty() {
                pass.set_pipeline(&pipes.air);
                pass.set_vertex_buffer(0, self.air.slice(..));
                pass.draw(0..6, 0..air.len() as u32);
            }
        }
        gpu.queue.submit([enc.finish()]);
    }

    /// Print the last frame onto the screen.
    pub fn print(&mut self, gpu: &Gpu, out: &wgpu::TextureView, screen: [u32; 2], p: [f32; 8]) {
        let params = BackdropParams {
            time: 0.0,
            scale: 1.0,
            center: [0.0, 0.0],
            p,
        };
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        self.film.render(gpu, &mut enc, out, screen, &params);
        gpu.queue.submit([enc.finish()]);
    }
}

/// A posed orca into the GPU's figure: where it is on the scene, its axes, its pose, and how its black is
/// filled (`look::fill_of`), and whether it is this phone's own (outlined with a broader nib).
pub fn figure(cam: &crate::look::Cam, p: &Pose, fill: f32, pod: bool, mine: bool) -> Figure {
    let (at, sk, _) = cam.screen(p.at);
    let v = crate::look::Cam::view_of(p.at);
    let half = 0.66 * p.len * sk;
    let (_, fin) = crate::look::build(p.slot);
    let f = |x: f64| x as f32;
    Figure {
        a: [
            [f(at[0]), f(at[1]), f(half), f(sk)],
            [f(v[0]), f(v[1]), f(v[2]), f(p.len)],
            [f(p.axes[0][0]), f(p.axes[0][1]), f(p.axes[0][2]), f(fin)],
            [f(p.axes[1][0]), f(p.axes[1][1]), f(p.axes[1][2]), f(p.beat)],
            [
                f(p.axes[2][0]),
                f(p.axes[2][1]),
                f(p.axes[2][2]),
                f(p.phase.rem_euclid(std::f64::consts::TAU)),
            ],
            [f(p.bend), f(p.fluke), f(p.flash), f(p.here)],
            [0.0; 4],
            [
                if pod { 1.0 } else { 0.0 },
                fill,
                p.slot as f32,
                if mine { 1.0 } else { 0.0 },
            ],
        ],
    }
}
