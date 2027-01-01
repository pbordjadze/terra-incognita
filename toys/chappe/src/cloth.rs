//! The cloth on the GPU: its two faces painted once for this phone's view (`paint.wgsl`, again only when
//! the view changes), and the hall's lights and the moving pieces shown each frame (`show.wgsl`).

use crate::scene::{Layout, HORIZON};
use toy_kit::later::Later;
use toy_kit::Gpu;

/// The cloth is painted at this fraction of the screen's pixels (the weave is shown at full size).
const CLOTH: f32 = 0.5;
const PAINT_BYTES: u64 = 4 * 4 * 2 + 4 * 4 * 5 + 16;
pub const SHOW_FLOATS: usize = 4 * 8 + 16 * 6;

/// One station as the show pass draws it.
#[derive(Clone, Copy, Default)]
pub struct Piece {
    pub at: [f32; 4],
    pub ang: [f32; 4],
    pub was: [f32; 4],
    pub col: [f32; 4],
}

/// The hall's lights and what moves, one frame.
#[derive(Clone, Copy, Default)]
pub struct Hall {
    pub time: f32,
    pub ppp: f32,
    pub lf: [f32; 4],
    pub lb: [f32; 4],
    pub lr: [f32; 4],
    pub sun: [f32; 4],
    pub mist: [f32; 4],
    pub tally: [f32; 4],
    /// The stations seen (slots 0 to 4) and the manipulator (5).
    pub tw: [Piece; 6],
}

struct Pipes {
    front: wgpu::RenderPipeline,
    back: wgpu::RenderPipeline,
    show: wgpu::RenderPipeline,
}

pub struct Cloth {
    pipes: Later<Pipes>,
    paint_bgl: wgpu::BindGroupLayout,
    show_bgl: wgpu::BindGroupLayout,
    paint_u: wgpu::Buffer,
    show_u: wgpu::Buffer,
    sampler: wgpu::Sampler,
    faces: Option<(
        wgpu::TextureView,
        wgpu::TextureView,
        wgpu::BindGroup,
        [u32; 2],
    )>,
    /// The view the faces were painted for (the layout and which stations stand in each slot).
    painted: Option<(Layout, [bool; 5], u32)>,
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

fn texture_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: true },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        },
        count: None,
    }
}

impl Cloth {
    pub fn new(gpu: &Gpu) -> Cloth {
        let paint_bgl = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("chappe-paint"),
                entries: &[uniform_entry(0)],
            });
        let show_bgl = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("chappe-show"),
                entries: &[
                    uniform_entry(0),
                    texture_entry(1),
                    texture_entry(2),
                    wgpu::BindGroupLayoutEntry {
                        binding: 3,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                        count: None,
                    },
                ],
            });
        let paint_u = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("chappe-paint"),
            size: PAINT_BYTES,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let show_u = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("chappe-show"),
            size: (SHOW_FLOATS * 4) as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let sampler = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("chappe-cloth"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let pipes = {
            let (g, pb, sb) = (gpu.clone(), paint_bgl.clone(), show_bgl.clone());
            Later::new(move || {
                let paint = include_str!("paint.wgsl");
                let f = g.shader(
                    "chappe-front",
                    &format!("const BACK: bool = false;\n{paint}"),
                );
                let b = g.shader("chappe-back", &format!("const BACK: bool = true;\n{paint}"));
                let s = g.shader("chappe-show", include_str!("show.wgsl"));
                Pipes {
                    front: g.fullscreen_pipeline("chappe-front", &f, &[&pb], None),
                    back: g.fullscreen_pipeline("chappe-back", &b, &[&pb], None),
                    show: g.fullscreen_pipeline("chappe-show", &s, &[&sb], None),
                }
            })
        };
        Cloth {
            pipes,
            paint_bgl,
            show_bgl,
            paint_u,
            show_u,
            sampler,
            faces: None,
            painted: None,
        }
    }

    pub fn ready(&mut self) -> bool {
        self.pipes.ready()
    }

    fn faces(&mut self, gpu: &Gpu, size: [u32; 2]) {
        if self.faces.as_ref().is_some_and(|f| f.3 == size) {
            return;
        }
        let make = |label| {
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
                format: gpu.format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
            .create_view(&Default::default())
        };
        let front = make("chappe-front");
        let back = make("chappe-back");
        let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("chappe-show"),
            layout: &self.show_bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.show_u.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&front),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&back),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        });
        self.faces = Some((front, back, bind, size));
        self.painted = None;
    }

    /// Paints both faces for this view, if they were painted for another.
    pub fn paint(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        at: &Layout,
        slots: &[([f32; 2], f32, bool); 5],
        seed: u32,
    ) {
        let size = [
            ((at.w * CLOTH).round() as u32).clamp(1, 4096),
            ((at.h * CLOTH).round() as u32).clamp(1, 4096),
        ];
        self.faces(gpu, size);
        let stands = slots.map(|s| s.2);
        if self.painted == Some((*at, stands, seed)) {
            return;
        }
        self.pipes.wait();
        let Some(pipes) = self.pipes.get() else {
            return;
        };
        let Some((front, back, _, _)) = self.faces.as_ref() else {
            return;
        };
        let mut data = vec![
            size[0] as f32,
            size[1] as f32,
            at.w,
            at.h,
            at.x0,
            at.fw,
            (seed % 97) as f32 * 0.731,
            at.h * HORIZON,
        ];
        for (p, k, on) in slots {
            data.extend([p[0], p[1], *k, *on as u8 as f32]);
        }
        data.resize((PAINT_BYTES / 4) as usize, 0.0);
        gpu.queue
            .write_buffer(&self.paint_u, 0, bytemuck::cast_slice(&data));
        let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("chappe-paint"),
            layout: &self.paint_bgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: self.paint_u.as_entire_binding(),
            }],
        });
        for (view, pipe) in [(front, &pipes.front), (back, &pipes.back)] {
            draw_into(enc, view, pipe, &bind);
        }
        self.painted = Some((*at, stands, seed));
    }

    /// The hall as it is now, onto the target.
    pub fn show(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        at: &Layout,
        hall: &Hall,
    ) {
        let mut d: Vec<f32> = Vec::with_capacity(SHOW_FLOATS);
        d.extend([at.w, at.h, hall.time, hall.ppp]);
        for v in [hall.lf, hall.lb, hall.lr, hall.sun, hall.mist, hall.tally] {
            d.extend(v);
        }
        for t in &hall.tw {
            for v in [t.at, t.ang, t.was, t.col] {
                d.extend(v);
            }
        }
        d.resize(SHOW_FLOATS, 0.0);
        gpu.queue
            .write_buffer(&self.show_u, 0, bytemuck::cast_slice(&d));
        let pipe = &self.pipes.wait().show;
        let Some((_, _, bind, _)) = self.faces.as_ref() else {
            return;
        };
        draw_into(enc, target, pipe, bind);
    }
}

fn draw_into(
    enc: &mut wgpu::CommandEncoder,
    view: &wgpu::TextureView,
    pipe: &wgpu::RenderPipeline,
    bind: &wgpu::BindGroup,
) {
    let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("chappe"),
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
    pass.set_bind_group(0, bind, &[]);
    pass.draw(0..3, 0..1);
}
