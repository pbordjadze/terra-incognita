//! The planet and the particles on the GPU (`look.wgsl`), and the camera they share: an eye some radii out,
//! looking at a place on the globe, with a pinhole's perspective.

use crate::sparks::unit3;
use bytemuck::{Pod, Zeroable};
use toy_kit::Gpu;

const WGSL: &str = include_str!("look.wgsl");
/// The most particles drawn in a frame: the spill, the sparks, the people's toys and their lights.
/// The eye's distance at home (globe radii).
pub const HOME: f32 = 3.4;
pub const MOST: usize = crate::drift::COUNT + crate::sparks::MOST + 600;

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn norm(v: [f32; 3]) -> [f32; 3] {
    let n = dot(v, v).sqrt().max(1e-9);
    v.map(|x| x / n)
}

/// Where the eye is: over (lon, lat), `dist` globe radii from the centre, on a screen of `size` points.
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub lon: f32,
    pub lat: f32,
    pub dist: f32,
    pub size: [f32; 2],
}

/// The camera worked out: the eye, its axes and the focal length, in points.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub eye: [f32; 3],
    pub right: [f32; 3],
    pub up: [f32; 3],
    pub fwd: [f32; 3],
    pub focal: f32,
    pub centre: [f32; 2],
}

impl Camera {
    pub fn view(&self) -> View {
        let c = unit3(self.lon, self.lat.clamp(-80.0, 80.0));
        let eye = c.map(|x| x * self.dist);
        let fwd = c.map(|x| -x);
        let right = norm(cross(fwd, [0.0, 0.0, 1.0]));
        let up = cross(right, fwd);
        let (w, h) = (self.size[0].max(1.0), self.size[1].max(1.0));
        // the whole globe, at this distance, as wide as about nine tenths of the screen's narrower side
        let reach = 0.6 * w.min(h * 0.5);
        // (the focal length stays the home view's, so coming closer makes the globe bigger)
        let ang = (1.0 / HOME).asin();
        View {
            eye,
            right,
            up,
            fwd,
            focal: reach / ang.tan(),
            centre: [w * 0.5, h * 0.46],
        }
    }
}

impl View {
    /// A place on (or above) the globe on the screen (points), and whether it faces the eye.
    pub fn project(&self, p: [f32; 3]) -> Option<[f32; 2]> {
        let v = [p[0] - self.eye[0], p[1] - self.eye[1], p[2] - self.eye[2]];
        let z = dot(v, self.fwd);
        if z <= 1e-3 {
            return None;
        }
        let n = norm(p);
        let toward = norm(v.map(|x| -x));
        if dot(n, toward) < 0.0 {
            return None;
        }
        let f = self.focal / z;
        Some([
            self.centre[0] + dot(v, self.right) * f,
            self.centre[1] - dot(v, self.up) * f,
        ])
    }

    pub fn point(&self, lon: f32, lat: f32) -> Option<[f32; 2]> {
        self.project(unit3(lon, lat))
    }

    /// The place on the globe under a screen point (points), if there is one: (lon, lat).
    pub fn unproject(&self, s: [f32; 2]) -> Option<(f32, f32)> {
        let (dx, dy) = (
            (s[0] - self.centre[0]) / self.focal,
            (s[1] - self.centre[1]) / self.focal,
        );
        let d = norm([0, 1, 2].map(|k| self.fwd[k] + dx * self.right[k] - dy * self.up[k]));
        let b = dot(self.eye, d);
        let disc = b * b - (dot(self.eye, self.eye) - 1.0);
        if disc < 0.0 || !disc.is_finite() {
            return None;
        }
        let t = -b - disc.sqrt();
        let p = [0, 1, 2].map(|k| self.eye[k] + d[k] * t);
        Some((
            p[1].atan2(p[0]).to_degrees(),
            p[2].clamp(-1.0, 1.0).asin().to_degrees(),
        ))
    }

    /// The globe's apparent radius on the screen (points), roughly.
    pub fn radius(&self) -> f32 {
        let d = dot(self.eye, self.eye).sqrt();
        self.focal * (1.0 / d).asin().tan()
    }
}

/// One particle as the GPU draws it: where it was at the frame's start and halfway through, its size and light.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default)]
pub struct Part {
    pub a: [f32; 4],
    pub b: [f32; 4],
    pub c: [f32; 4],
}

impl Part {
    pub fn new(a: [f32; 3], b: [f32; 3], size: f32, c: [f32; 3]) -> Part {
        Part {
            a: [a[0], a[1], a[2], size],
            b: [b[0], b[1], b[2], 1.0],
            c: [c[0], c[1], c[2], 0.0],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct U {
    eye: [f32; 4],
    right: [f32; 4],
    up: [f32; 4],
    fwd: [f32; 4],
    screen: [f32; 4],
    key: [f32; 4],
    lights: [[f32; 4]; 16],
    tints: [[f32; 4]; 16],
}

/// A local light over a place: where (unit sphere), how strong, its colour.
pub type Light = ([f32; 3], f32, [f32; 3]);

pub struct Look {
    tex: wgpu::Texture,
    uniform: wgpu::Buffer,
    bind: wgpu::BindGroup,
    planet: wgpu::RenderPipeline,
    parts: wgpu::RenderPipeline,
    buf: wgpu::Buffer,
}

impl Look {
    /// The pipelines and an empty sheet for the sea (RGBA8, `w` x `h`), filled by `fill`.
    pub fn new(gpu: &Gpu, w: u32, h: u32) -> Look {
        let dev = &gpu.device;
        let tex = gpu.texture(&wgpu::TextureDescriptor {
            label: Some("floatees sea"),
            size: wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let view = tex.create_view(&Default::default());
        let sampler = dev.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("floatees sea"),
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let uniform = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("floatees u"),
            size: std::mem::size_of::<U>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let entry = |binding, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty,
            count: None,
        };
        let bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("floatees"),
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
        let bind = dev.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("floatees"),
            layout: &bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniform.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ],
        });
        let shader = gpu.shader("floatees", WGSL);
        let planet = gpu.fullscreen_pipeline("floatees planet", &shader, &[&bgl], None);
        let parts = parts_pipeline(gpu, &shader, &bgl);
        let buf = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("floatees parts"),
            size: (MOST * std::mem::size_of::<Part>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Look {
            tex,
            uniform,
            bind,
            planet,
            parts,
            buf,
        }
    }

    /// The sea's sheet (RGBA8, the size it was made).
    pub fn fill(&self, gpu: &Gpu, sea: &[u8]) {
        let (w, h) = (self.tex.width(), self.tex.height());
        gpu.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.tex,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &sea[..(w * h * 4) as usize],
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(w * 4),
                rows_per_image: Some(h),
            },
            wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
        );
    }

    /// The frame: the planet under `view` (points; `ppp` pixels a point), then `parts`, lit by `lights`.
    #[allow(clippy::too_many_arguments)] // the frame's parts, each used once
    pub fn draw(
        &self,
        gpu: &Gpu,
        out: &wgpu::TextureView,
        view: &View,
        ppp: f32,
        px: [u32; 2],
        t: f32,
        parts: &[Part],
        lights: &[Light],
    ) {
        let s = ppp;
        let mut u = U {
            eye: [view.eye[0], view.eye[1], view.eye[2], view.focal * s],
            right: [
                view.right[0],
                view.right[1],
                view.right[2],
                view.centre[0] * s,
            ],
            up: [view.up[0], view.up[1], view.up[2], view.centre[1] * s],
            fwd: [view.fwd[0], view.fwd[1], view.fwd[2], t],
            screen: [px[0] as f32, px[1] as f32, s, lights.len().min(16) as f32],
            key: [0.0, 0.0, 1.0, 1.0],
            lights: [[0.0; 4]; 16],
            tints: [[0.0; 4]; 16],
        };
        for (i, l) in lights.iter().take(16).enumerate() {
            u.lights[i] = [l.0[0], l.0[1], l.0[2], l.1];
            u.tints[i] = [l.2[0], l.2[1], l.2[2], 0.0];
        }
        // the key light from the upper left, as a studio lights a model planet
        let k = norm([
            view.eye[0] - 1.2 * view.right[0] + 1.3 * view.up[0],
            view.eye[1] - 1.2 * view.right[1] + 1.3 * view.up[1],
            view.eye[2] - 1.2 * view.right[2] + 1.3 * view.up[2],
        ]);
        u.key = [k[0], k[1], k[2], 1.0];
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::bytes_of(&u));
        let n = parts.len().min(MOST);
        if n > 0 {
            gpu.queue
                .write_buffer(&self.buf, 0, bytemuck::cast_slice(&parts[..n]));
        }
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        {
            let mut rp = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("floatees"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: out,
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
            rp.set_bind_group(0, &self.bind, &[]);
            rp.set_pipeline(&self.planet);
            rp.draw(0..3, 0..1);
            if n > 0 {
                rp.set_pipeline(&self.parts);
                rp.set_vertex_buffer(0, self.buf.slice(..));
                rp.draw(0..6, 0..n as u32);
            }
        }
        gpu.queue.submit([enc.finish()]);
    }
}

fn parts_pipeline(
    gpu: &Gpu,
    shader: &wgpu::ShaderModule,
    bgl: &wgpu::BindGroupLayout,
) -> wgpu::RenderPipeline {
    let layout = gpu
        .device
        .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("floatees parts"),
            bind_group_layouts: &[Some(bgl)],
            immediate_size: 0,
        });
    // added, never matted: each particle's light onto what is there, the frame buffer clamping each channel
    let add = wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::One,
        dst_factor: wgpu::BlendFactor::One,
        operation: wgpu::BlendOperation::Add,
    };
    gpu.device
        .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("floatees parts"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: shader,
                entry_point: Some("vs_part"),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Part>() as u64,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4],
                })],
                compilation_options: Default::default(),
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: shader,
                entry_point: Some("fs_part"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: gpu.format,
                    blend: Some(wgpu::BlendState { color: add, alpha: add }),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            multiview_mask: None,
            cache: None,
        })
}
