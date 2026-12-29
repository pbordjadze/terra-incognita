//! The glass the picture is painted on, as Aleksandr Petrov painted *The Old Man and the Sea* (1999):
//! slow-drying oil on a sheet of glass lit from below, moved with the fingertips between one exposure and
//! the next, so that each frame is the last one reworked, never painted afresh (SOURCES.md, "The look").
//! The paint is kept on the glass as how much of the lamp's light it stops, channel by channel (`PAINT`,
//! two sheets taken in turn); a new frame is worked a dozen times a second (`Glass::work`): the picture
//! wanted (`wish`: the stream laid out by `glass.wgsl`, the painter's shapes over it) is compared with the
//! paint, and only where they differ is the paint moved, a fingertip's breadth at a time, the old paint
//! smeared along the way the change runs. Every frame the glass is lit (`show`).

use bytemuck::{Pod, Zeroable};
use toy_kit::paint::Painter;
use toy_kit::Gpu;

const WGSL: &str = include_str!("glass.wgsl");
pub const PAINT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
/// Frames worked a second (Petrov's were shot one by one for 24; a dozen moves on twos).
pub const WORKED_HZ: f64 = 12.0;
/// The glass's longest side at most (paint px): the paint is soft and needs no more.
const MOST: f64 = 1000.0;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct U {
    screen: [f32; 4],
    view: [f32; 4],
    more: [f32; 4],
    depth: [f32; 4],
    eve: [f32; 4],
}

struct Pipes {
    wish: wgpu::RenderPipeline,
    work: wgpu::RenderPipeline,
    show: wgpu::RenderPipeline,
}

struct Sheets {
    size: [u32; 2],
    wish: wgpu::TextureView,
    /// What doesn't move (`ground.rs`), laid once for this size.
    ground: wgpu::TextureView,
    laid: bool,
    paint: [wgpu::TextureView; 2],
    /// Bindings: (a, b) = (paint i, wish) for working from sheet i and showing it; and the wish pass's
    /// (the ground).
    from: [wgpu::BindGroup; 2],
    grounded: wgpu::BindGroup,
}

pub struct Glass {
    pub painter: Painter,
    /// The ground's own painter: its dabs are laid once and never mixed with a frame's shapes.
    ground: Painter,
    pipes: toy_kit::later::Later<Pipes>,
    bgl: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    uniform: wgpu::Buffer,
    sheets: Option<Sheets>,
    /// The sheet that holds the paint now, the frame last worked, and whether the glass is bare.
    cur: usize,
    pub worked: Option<i64>,
    bare: bool,
}

/// What the stream's picture needs: the view on the glass (`river::View`'s, in points),
/// the time, the hatch's light, the main current on.
#[derive(Clone, Copy, Debug)]
pub struct Scene {
    pub cx: f64,
    pub y0: f64,
    pub s: f64,
    pub horizon: f64,
    pub t: f64,
    pub light: f64,
    pub thread: bool,
    /// How far dusk has fallen (0..1).
    pub dusk: f64,
}

impl Glass {
    pub fn new(gpu: &Gpu) -> Glass {
        let dev = &gpu.device;
        let entry = |binding, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty,
            count: None,
        };
        let tex = wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: true },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        };
        let bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("flycast glass"),
            entries: &[
                entry(
                    0,
                    wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                ),
                entry(1, tex),
                entry(2, tex),
                entry(
                    3,
                    wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                ),
            ],
        });
        let sampler = dev.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("flycast glass"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            ..Default::default()
        });
        let uniform = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("flycast glass u"),
            size: std::mem::size_of::<U>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let pipes = {
            let (gpu, bgl) = (gpu.clone(), bgl.clone());
            toy_kit::later::Later::new(move || {
                let shader = gpu.shader("flycast glass", WGSL);
                Pipes {
                    wish: pipeline(&gpu, &shader, &bgl, "fs_wish", PAINT),
                    work: pipeline(&gpu, &shader, &bgl, "fs_work", PAINT),
                    show: pipeline(&gpu, &shader, &bgl, "fs_show", gpu.format),
                }
            })
        };
        Glass {
            painter: Painter::with_format(gpu, PAINT),
            ground: Painter::with_format(gpu, PAINT),
            pipes,
            bgl,
            sampler,
            uniform,
            sheets: None,
            cur: 0,
            worked: None,
            bare: true,
        }
    }

    pub fn ready(&mut self) -> bool {
        self.pipes.ready()
    }

    /// Whether frame `frame` is still to be worked (its shapes are wanted).
    pub fn due(&self, frame: i64) -> bool {
        self.worked != Some(frame)
    }

    /// Paint px a point, for a screen of `pts` points.
    pub fn scale(pts: [f64; 2]) -> f64 {
        let long = pts[0].max(pts[1]).max(1.0);
        (MOST / long).min(1.0)
    }

    fn sheets(&mut self, gpu: &Gpu, size: [u32; 2]) {
        if self.sheets.as_ref().is_some_and(|s| s.size == size) {
            return;
        }
        let make = |label| {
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
                format: PAINT,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
            .create_view(&Default::default())
        };
        let wish = make("flycast wish");
        let ground = make("flycast ground");
        let paint = [make("flycast paint a"), make("flycast paint b")];
        let bind = |a: &wgpu::TextureView, b: &wgpu::TextureView| {
            gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("flycast glass"),
                layout: &self.bgl,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: self.uniform.as_entire_binding(),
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
        let from = [bind(&paint[0], &wish), bind(&paint[1], &wish)];
        let grounded = bind(&ground, &ground);
        self.sheets = Some(Sheets {
            size,
            wish,
            ground,
            laid: false,
            paint,
            from,
            grounded,
        });
        self.bare = true;
        self.worked = None;
    }

    /// The glass's size for a screen of `px` pixels and `pts` points.
    pub fn size_for(pts: [f64; 2]) -> [u32; 2] {
        let k = Glass::scale(pts);
        [
            ((pts[0] * k).ceil() as u32).max(1),
            ((pts[1] * k).ceil() as u32).max(1),
        ]
    }

    /// Works a new frame onto the glass from the scene and what the painter holds (in paint px), if one is
    /// due at `t` (`frame`), then lights the glass onto `out`.
    pub fn draw(
        &mut self,
        gpu: &Gpu,
        out: &wgpu::TextureView,
        screen: [u32; 2],
        pts: [f64; 2],
        frame: i64,
        scene: &Scene,
    ) {
        let size = Glass::size_for(pts);
        self.sheets(gpu, size);
        let k = Glass::scale(pts);
        let due = self.worked != Some(frame);
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        let u = U {
            screen: [
                screen[0] as f32,
                screen[1] as f32,
                size[0] as f32,
                size[1] as f32,
            ],
            view: [
                (scene.cx * k) as f32,
                (scene.y0 * k) as f32,
                (scene.s * k) as f32,
                (scene.t % 10_000.0) as f32,
            ],
            more: [
                scene.light as f32,
                if scene.thread { 1.0 } else { 0.0 },
                (frame % 9973) as f32,
                if self.bare { 1.0 } else { 0.0 },
            ],
            depth: [
                (scene.horizon * k) as f32,
                crate::river::DEPTH as f32,
                crate::river::MID as f32,
                k as f32,
            ],
            eve: [scene.dusk.clamp(0.0, 1.0) as f32, 0.0, 0.0, 0.0],
        };
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::bytes_of(&u));
        let pipes = self.pipes.wait();
        let Some(sh) = &mut self.sheets else { return };
        if !sh.laid {
            crate::ground::dabs(&mut self.ground, &crate::river::View::new(pts), k, size);
            self.ground
                .render(gpu, &mut enc, &sh.ground, size, Some([0.0, 0.0, 0.0, 1.0]));
            sh.laid = true;
        }
        let sh = &*sh;
        if due {
            {
                let mut rp = pass(&mut enc, &sh.wish, "flycast wish");
                rp.set_pipeline(&pipes.wish);
                rp.set_bind_group(0, &sh.grounded, &[]);
                rp.draw(0..3, 0..1);
            }
            self.painter.render(gpu, &mut enc, &sh.wish, size, None);
            let to = 1 - self.cur;
            {
                let mut rp = pass(&mut enc, &sh.paint[to], "flycast work");
                rp.set_pipeline(&pipes.work);
                rp.set_bind_group(0, &sh.from[self.cur], &[]);
                rp.draw(0..3, 0..1);
            }
            self.cur = to;
            self.worked = Some(frame);
            self.bare = false;
        }
        {
            let mut rp = pass(&mut enc, out, "flycast show");
            rp.set_pipeline(&pipes.show);
            rp.set_bind_group(0, &sh.from[self.cur], &[]);
            rp.draw(0..3, 0..1);
        }
        gpu.queue.submit([enc.finish()]);
    }
}

fn pipeline(
    gpu: &Gpu,
    shader: &wgpu::ShaderModule,
    bgl: &wgpu::BindGroupLayout,
    entry: &str,
    format: wgpu::TextureFormat,
) -> wgpu::RenderPipeline {
    let layout = gpu
        .device
        .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("flycast glass"),
            bind_group_layouts: &[Some(bgl)],
            immediate_size: 0,
        });
    gpu.device
        .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(entry),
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
                entry_point: Some(entry),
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
                load: wgpu::LoadOp::Load,
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    })
}
