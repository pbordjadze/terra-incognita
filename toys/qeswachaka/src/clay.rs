//! The animation stand: the set and its figures as pieces of plasticine (`Blob`s, drawn by clay.wgsl), the
//! camera that photographs them (`Cam`), and the exposure: one picture of the whole set in its colour and,
//! beside it, how far each pixel is from the lens and whether it shows a piece that moves (so the camera
//! pass can throw the moving pieces' shadows from the key lamp onto whatever stands behind them).

use crate::bridge::{add, norm, scale, sub};
use toy_kit::later::Later;
use toy_kit::Gpu;

/// What a piece is made of (the shader's materials).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mat {
    Clay = 0,
    Cord = 1,
    Stone = 2,
    Cotton = 3,
    Cellophane = 4,
    /// a painted paper cut-out on the sky board, lit by the board's own lamp
    Paper = 5,
}

/// One piece: a rounded stroke from `a` to `b` (world, m) with a radius at each end, its colour (sRGB) and
/// material, a seed for its marks, and whether it is moved between exposures.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, Debug, Default)]
pub struct Blob {
    pub a: [f32; 4],
    pub b: [f32; 4],
    pub c: [f32; 4],
    pub e: [f32; 4],
}

impl Blob {
    pub fn new(
        a: [f64; 3],
        ra: f64,
        b: [f64; 3],
        rb: f64,
        rgb: [f32; 3],
        mat: Mat,
        seed: f32,
    ) -> Blob {
        Blob {
            a: [a[0] as f32, a[1] as f32, a[2] as f32, ra as f32],
            b: [b[0] as f32, b[1] as f32, b[2] as f32, rb as f32],
            c: [rgb[0], rgb[1], rgb[2], mat as u32 as f32],
            e: [seed, 0.0, 0.0, 0.0],
        }
    }
    pub fn ball(p: [f64; 3], r: f64, rgb: [f32; 3], mat: Mat, seed: f32) -> Blob {
        Blob::new(p, r, p, r, rgb, mat, seed)
    }
    /// A piece the animator moves between exposures (it boils, and throws a shadow).
    pub fn moved(mut self) -> Blob {
        self.e[1] = 1.0;
        self
    }
}

/// The camera on the set: where it stands, what it looks at, and its lens for this screen.
#[derive(Clone, Copy, Debug)]
pub struct Cam {
    pub eye: [f64; 3],
    pub right: [f64; 3],
    pub up: [f64; 3],
    pub fwd: [f64; 3],
    /// focal length in pixels, and the picture's centre
    pub focal: f64,
    pub centre: [f64; 2],
    pub size: [f64; 2],
}

/// Depths beyond this (m) are the painted sky.
pub const FAR: f64 = 400.0;

impl Cam {
    pub fn look(eye: [f64; 3], at: [f64; 3], focal: f64, size: [f64; 2], centre: [f64; 2]) -> Cam {
        let f = sub(at, eye);
        let fwd = scale(f, 1.0 / norm(f));
        let r = cross(fwd, [0.0, 1.0, 0.0]);
        let right = scale(r, 1.0 / norm(r));
        let up = cross(right, fwd);
        Cam {
            eye,
            right,
            up,
            fwd,
            focal,
            centre,
            size,
        }
    }

    /// A world point on the film (px), and its depth (m).
    pub fn px(&self, p: [f64; 3]) -> ([f64; 2], f64) {
        let v = sub(p, self.eye);
        let z = dot(v, self.fwd).max(0.05);
        let x = self.centre[0] + dot(v, self.right) / z * self.focal;
        let y = self.centre[1] - dot(v, self.up) / z * self.focal;
        ([x, y], z)
    }

    /// The ray through a pixel, as a direction.
    pub fn ray(&self, px: [f64; 2]) -> [f64; 3] {
        let x = (px[0] - self.centre[0]) / self.focal;
        let y = -(px[1] - self.centre[1]) / self.focal;
        let d = add(add(self.fwd, scale(self.right, x)), scale(self.up, y));
        scale(d, 1.0 / norm(d))
    }
}

pub fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
pub fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// The most pieces in one exposure (the buffer is made this big once).
pub const MAX_BLOBS: usize = 9000;

/// The exposure's two pictures and the depth buffer behind them.
pub struct Film {
    pub color: wgpu::TextureView,
    pub info: wgpu::TextureView,
    depth: wgpu::TextureView,
    pub size: [u32; 2],
}

const COLOR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

impl Film {
    pub fn new(gpu: &Gpu, size: [u32; 2]) -> Film {
        let make = |format, label| {
            let t = gpu.texture(&wgpu::TextureDescriptor {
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
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            });
            t.create_view(&Default::default())
        };
        Film {
            color: make(COLOR, "qeswachaka exposure"),
            info: make(COLOR, "qeswachaka depth and moved"),
            depth: make(DEPTH, "qeswachaka depth buffer"),
            size,
        }
    }
}

pub struct Stand {
    pipeline: Later<(wgpu::RenderPipeline, wgpu::RenderPipeline)>,
    ground: Option<(wgpu::Buffer, wgpu::Buffer, u32)>,
    uniform: wgpu::Buffer,
    bind: wgpu::BindGroup,
    blobs: wgpu::Buffer,
}

/// The shader: the stand's lamps and the clay's marks shared (common.wgsl), the pieces (clay.wgsl) and the
/// ground's sheet (ground.wgsl).
fn wgsl() -> String {
    [
        include_str!("common.wgsl"),
        include_str!("clay.wgsl"),
        include_str!("ground.wgsl"),
    ]
    .concat()
}

/// What the lamps and the month do to the exposure.
#[derive(Clone, Copy, Debug, Default)]
pub struct Light {
    /// where the key lamp stands (world), and the point it is aimed at
    pub lamp: [f64; 3],
    pub aim: [f64; 3],
    /// the half-angle of its beam to where it has fallen dark (rad)
    pub beam: f64,
    /// the second lamp, on the near bank: where it stands, where it is aimed, its beam's half-angle (rad)
    pub lamp2: [f64; 3],
    pub aim2: [f64; 3],
    pub beam2: f64,
    pub warm: f64,
    /// the drawing's number (moved pieces' marks are pressed anew)
    pub drawing: f64,
    pub ppp: f64,
    pub dry: f64,
}

impl Stand {
    pub fn new(gpu: &Gpu) -> Stand {
        let uniform = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("qeswachaka stand"),
            size: 10 * 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let blobs = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("qeswachaka pieces"),
            size: (MAX_BLOBS * std::mem::size_of::<Blob>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bgl = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("qeswachaka stand"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            });
        let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("qeswachaka stand"),
            layout: &bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            }],
        });
        let pipeline = {
            let gpu = gpu.clone();
            Later::new(move || make_pipelines(&gpu, &bgl))
        };
        Stand {
            pipeline,
            ground: None,
            uniform,
            bind,
            blobs,
        }
    }

    pub fn ready(&mut self) -> bool {
        self.pipeline.ready()
    }

    /// The ground's sheet, made anew for a season.
    pub fn set_ground(&mut self, gpu: &Gpu, verts: &[crate::ground::GV], idx: &[u32]) {
        if verts.is_empty() || idx.is_empty() {
            self.ground = None;
            return;
        }
        let v = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("qeswachaka ground"),
            size: std::mem::size_of_val(verts) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let i = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("qeswachaka ground"),
            size: std::mem::size_of_val(idx) as u64,
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        gpu.queue.write_buffer(&v, 0, bytemuck::cast_slice(verts));
        gpu.queue.write_buffer(&i, 0, bytemuck::cast_slice(idx));
        self.ground = Some((v, i, idx.len() as u32));
    }

    /// Photographs `blobs` with `cam` into `film`.
    pub fn expose(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        film: &Film,
        cam: &Cam,
        light: &Light,
        blobs: &[Blob],
    ) {
        let n = blobs.len().min(MAX_BLOBS);
        let k = light.lamp;
        let to = sub(light.aim, light.lamp);
        let reach = norm(to).max(1.0);
        let aim = scale(to, 1.0 / reach);
        let to2 = sub(light.aim2, light.lamp2);
        let reach2 = norm(to2).max(1.0);
        let aim2 = scale(to2, 1.0 / reach2);
        let k2 = light.lamp2;
        let u: [f32; 40] = [
            cam.eye[0] as f32,
            cam.eye[1] as f32,
            cam.eye[2] as f32,
            cam.focal as f32,
            cam.right[0] as f32,
            cam.right[1] as f32,
            cam.right[2] as f32,
            cam.centre[0] as f32,
            cam.up[0] as f32,
            cam.up[1] as f32,
            cam.up[2] as f32,
            cam.centre[1] as f32,
            cam.fwd[0] as f32,
            cam.fwd[1] as f32,
            cam.fwd[2] as f32,
            FAR as f32,
            film.size[0] as f32,
            film.size[1] as f32,
            (light.drawing % 4096.0) as f32,
            light.ppp as f32,
            k[0] as f32,
            k[1] as f32,
            k[2] as f32,
            light.warm as f32,
            aim[0] as f32,
            aim[1] as f32,
            aim[2] as f32,
            light.beam.cos() as f32,
            light.dry as f32,
            reach as f32,
            0.0,
            0.0,
            k2[0] as f32,
            k2[1] as f32,
            k2[2] as f32,
            reach2 as f32,
            aim2[0] as f32,
            aim2[1] as f32,
            aim2[2] as f32,
            light.beam2.cos() as f32,
        ];
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::cast_slice(&u));
        if n > 0 {
            gpu.queue
                .write_buffer(&self.blobs, 0, bytemuck::cast_slice(&blobs[..n]));
        }
        let clear = |c: wgpu::Color| wgpu::Operations {
            load: wgpu::LoadOp::Clear(c),
            store: wgpu::StoreOp::Store,
        };
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("qeswachaka exposure"),
            color_attachments: &[
                Some(wgpu::RenderPassColorAttachment {
                    view: &film.color,
                    resolve_target: None,
                    depth_slice: None,
                    ops: clear(wgpu::Color::TRANSPARENT),
                }),
                Some(wgpu::RenderPassColorAttachment {
                    view: &film.info,
                    resolve_target: None,
                    depth_slice: None,
                    ops: clear(wgpu::Color::TRANSPARENT),
                }),
            ],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &film.depth,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        let (pieces, ground) = self.pipeline.wait();
        pass.set_bind_group(0, &self.bind, &[]);
        if let Some((v, i, count)) = self.ground.as_ref() {
            pass.set_pipeline(ground);
            pass.set_vertex_buffer(0, v.slice(..));
            pass.set_index_buffer(i.slice(..), wgpu::IndexFormat::Uint32);
            pass.draw_indexed(0..*count, 0, 0..1);
        }
        if n > 0 {
            pass.set_pipeline(pieces);
            pass.set_vertex_buffer(0, self.blobs.slice(..));
            pass.draw(0..6, 0..n as u32);
        }
    }
}

fn make_pipelines(
    gpu: &Gpu,
    bgl: &wgpu::BindGroupLayout,
) -> (wgpu::RenderPipeline, wgpu::RenderPipeline) {
    let shader = gpu.shader("qeswachaka clay", &wgsl());
    let layout = gpu
        .device
        .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("qeswachaka clay"),
            bind_group_layouts: &[Some(bgl)],
            immediate_size: 0,
        });
    let attrs =
        wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4];
    let gattrs = wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4];
    let pieces = pipeline(
        gpu,
        &layout,
        &shader,
        ("vs_main", "fs_main"),
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Blob>() as u64,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &attrs,
        },
    );
    let ground = pipeline(
        gpu,
        &layout,
        &shader,
        ("vs_ground", "fs_ground"),
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<crate::ground::GV>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &gattrs,
        },
    );
    (pieces, ground)
}

fn pipeline(
    gpu: &Gpu,
    layout: &wgpu::PipelineLayout,
    shader: &wgpu::ShaderModule,
    entry: (&str, &str),
    buffer: wgpu::VertexBufferLayout,
) -> wgpu::RenderPipeline {
    let target = Some(wgpu::ColorTargetState {
        format: COLOR,
        blend: None,
        write_mask: wgpu::ColorWrites::ALL,
    });
    gpu.device
        .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("qeswachaka clay"),
            layout: Some(layout),
            vertex: wgpu::VertexState {
                module: shader,
                entry_point: Some(entry.0),
                buffers: &[Some(buffer)],
                compilation_options: Default::default(),
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: shader,
                entry_point: Some(entry.1),
                targets: &[target.clone(), target],
                compilation_options: Default::default(),
            }),
            multiview_mask: None,
            cache: None,
        })
}
