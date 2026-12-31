//! The camera, done as the Cantrills did their three-colour separations: the same scene photographed three
//! times on black-and-white negative, first through a red filter, then a green, then a blue, and the three
//! strips printed together onto one colour film, each in the light of its own filter. Here each exposure is
//! a drawing of the scene (`picture.rs` over `mud.wgsl`) into a negative of its own, the red one taken
//! `LAG` drawings before the green and the green `LAG` before the blue; `print.wgsl` reads only its own
//! filter's record from each and prints them together, with each strip's own weave, flicker, grain and dust.
//! What stood still through the three exposures comes out in its own colours; a claw that rose between them
//! is on one strip and not the others, and prints as a flare of colour. The camera runs at 24 drawings a
//! second, sound film's speed. What tells the table whose is whose (the hush's rings, a touch's ring and the
//! visits pressed in at the edges) is printed from the latest drawing into all three strips, so it is only
//! ever its seat's colour; the closed ring's edge is fringed by its records sitting a hair apart.

use crate::picture::{framed, Picture};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::later::Later;
use toy_kit::paint::Painter;
use toy_kit::Gpu;

/// Drawings a second.
pub const HZ: f64 = 24.0;
/// Drawings between one filter's exposure and the next.
pub const LAG: usize = 4;
const RING: usize = 2 * LAG + 1;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct P {
    size: [f32; 2],
    drawing: f32,
    ppp: f32,
    weave_rg: [f32; 4],
    weave_b: [f32; 4],
    expose: [f32; 4],
    dust: [f32; 4],
}

struct Print {
    pipe: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
}

pub struct Camera {
    /// The three negatives, red, green, blue.
    negs: [wgpu::TextureView; 3],
    /// The mud, drawn into each negative in turn (one pipeline: its uniform written and the exposure
    /// submitted before the next, so each keeps its own moment).
    mud: Backdrop,
    painter: Painter,
    print: Later<Print>,
    bind: Option<wgpu::BindGroup>,
    sampler: wgpu::Sampler,
    ubuf: wgpu::Buffer,
    ring: Vec<Picture>,
    /// How many pictures the ring holds since it was last emptied, and the next slot.
    held: usize,
    next: usize,
    pub size: [u32; 2],
    ppp: f32,
    drawn: Option<i64>,
    taken: Option<i64>,
    /// Reduce Motion: no weave or flicker.
    pub steady: bool,
}

fn neg(gpu: &Gpu, size: [u32; 2], label: &str) -> wgpu::TextureView {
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
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    })
    .create_view(&Default::default())
}

fn negs(gpu: &Gpu, size: [u32; 2]) -> [wgpu::TextureView; 3] {
    [
        neg(gpu, size, "fiddlers red negative"),
        neg(gpu, size, "fiddlers green negative"),
        neg(gpu, size, "fiddlers blue negative"),
    ]
}

fn print_layout(gpu: &Gpu) -> wgpu::BindGroupLayout {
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
    gpu.device
        .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("fiddlers print"),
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
                tex(3),
                wgpu::BindGroupLayoutEntry {
                    binding: 4,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        })
}

fn hash(x: f64) -> f32 {
    ((x * 12.9898).sin() * 43_758.547).fract().abs() as f32
}

impl Camera {
    pub fn new(gpu: &Gpu, size: [u32; 2], ppp: f32) -> Camera {
        let mud = Backdrop::new(gpu, "fiddlers mud", include_str!("mud.wgsl"));
        let print = {
            let gpu = gpu.clone();
            Later::new(move || {
                let layout = print_layout(&gpu);
                let shader = gpu.shader("fiddlers print", include_str!("print.wgsl"));
                let pipe = gpu.fullscreen_pipeline("fiddlers print", &shader, &[&layout], None);
                Print { pipe, layout }
            })
        };
        let ubuf = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("fiddlers print u"),
            size: std::mem::size_of::<P>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let sampler = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("fiddlers print"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        Camera {
            negs: negs(gpu, size),
            mud,
            painter: Painter::new(gpu),
            print,
            bind: None,
            sampler,
            ubuf,
            ring: (0..RING).map(|_| Picture::default()).collect(),
            held: 0,
            next: 0,
            size,
            ppp,
            drawn: None,
            taken: None,
            steady: false,
        }
    }

    pub fn ready(&mut self) -> bool {
        // (one at a time: each poll of one still being made gives its thread the core)
        self.mud.ready() && self.print.ready()
    }

    pub fn resize(&mut self, gpu: &Gpu, size: [u32; 2], ppp: f32) {
        if size != self.size {
            self.negs = negs(gpu, size);
            self.bind = None;
        }
        self.size = size;
        self.ppp = ppp;
        // pictures drawn for the old screen would print in the wrong places
        self.held = 0;
        self.drawn = None;
        self.taken = None;
    }

    /// The drawing due at `t`, if it is a new one.
    pub fn due(&self, t: f64) -> Option<i64> {
        let d = (t.max(0.0) * HZ).floor() as i64;
        (self.taken != Some(d)).then_some(d)
    }

    /// The ring's slot for drawing `d`'s picture (`Picture::take`), taken as the scene runs, every
    /// drawing, whether or not a frame is drawn (the exposures are moments of the scene, not of the screen).
    pub fn slot(&mut self, d: i64) -> &mut Picture {
        self.next = (self.next + 1) % RING;
        self.held = (self.held + 1).min(RING);
        self.taken = Some(d);
        &mut self.ring[self.next]
    }

    /// The latest picture is the blue exposure of its drawing; the green and red are the pictures taken
    /// `LAG` and `2 LAG` drawings before (or the oldest the ring holds). Nothing new taken: nothing to do.
    pub fn expose(&mut self, gpu: &Gpu) {
        let Some(d) = self.taken else {
            return;
        };
        if self.drawn == Some(d) || self.held == 0 {
            return;
        }
        let now = self.next;
        let back = |k: usize| (now + RING - k.min(self.held - 1)) % RING;
        let which = [back(2 * LAG), back(LAG), now];
        // the printer's view is the latest drawing's, for all three
        let view = self.ring[now].view;
        let size_px = [self.size[0] as f32, self.size[1] as f32];
        for (c, &i) in which.iter().enumerate() {
            let mut enc = gpu.device.create_command_encoder(&Default::default());
            let pic = &self.ring[i];
            let params = BackdropParams {
                time: pic.time,
                scale: self.ppp * view.z,
                center: view.c,
                p: [
                    pic.tide, pic.unit, pic.seed, pic.time, c as f32, 0.0, 0.0, 0.0,
                ],
            };
            self.mud
                .render(gpu, &mut enc, &self.negs[c], self.size, &params);
            let scene = pic.scene.min(pic.over.len());
            let ground = pic.ground.min(scene);
            let last = &self.ring[now];
            let out = &mut self.painter.shapes_over;
            // the mud's marks as this strip saw them, the hush's rings from the latest drawing (the same in
            // all three, so they print in their own colour), then the crabs as this strip saw them
            framed(&pic.over[..ground], view, size_px, self.ppp, out);
            framed(&last.steady, view, size_px, self.ppp, out);
            framed(&pic.over[ground..scene], view, size_px, self.ppp, out);
            // the visits pressed in at the edges, from the latest drawing too: a token gathering round the
            // winner keeps its seat's colour as it moves
            let tally = last.scene.min(last.over.len());
            out.extend_from_slice(&last.over[tally..]);
            framed(
                &last.glow,
                view,
                size_px,
                self.ppp,
                &mut self.painter.shapes_add,
            );
            self.painter.shapes_add.extend_from_slice(&pic.add);
            self.painter
                .render(gpu, &mut enc, &self.negs[c], self.size, None);
            gpu.queue.submit([enc.finish()]);
        }
        self.drawn = Some(d);
    }

    /// Prints drawing `d` onto `out` (every frame; the strips' weave, flicker and grain belong to the
    /// drawing, so a drawing prints the same each time).
    pub fn print(&mut self, gpu: &Gpu, out: &wgpu::TextureView, d: i64) {
        let print = self.print.wait();
        if self.bind.is_none() {
            let entries = [
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.ubuf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&self.negs[0]),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&self.negs[1]),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::TextureView(&self.negs[2]),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ];
            self.bind = Some(gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("fiddlers print"),
                layout: &print.layout,
                entries: &entries,
            }));
        }
        let f = d as f64;
        let k = if self.steady { 0.0 } else { 1.0 };
        // each strip sits a little differently in the printer's gate, a fraction of a pixel to a pixel
        let wv = |s: f64| (hash(f * 1.3 + s) - 0.5) * 1.2 * self.ppp / 3.0 * k;
        let ex = |s: f64| 1.0 + (hash(f * 0.71 + s) - 0.5) * 0.05 * k;
        // dust: now and then, one speck on one strip for one drawing
        let speck = hash(f * 0.173 + 9.0);
        let strip = if speck > 0.93 && !self.steady {
            ((speck - 0.93) / 0.07 * 3.0).floor().min(2.0)
        } else {
            -1.0
        };
        let u = P {
            size: [self.size[0] as f32, self.size[1] as f32],
            drawing: (d.rem_euclid(10_000)) as f32,
            ppp: self.ppp,
            weave_rg: [wv(1.0), wv(2.0), wv(3.0), wv(4.0)],
            weave_b: [wv(5.0), wv(6.0), 0.11, strip],
            expose: [ex(1.0), ex(2.0), ex(3.0), 1.0],
            dust: [
                hash(f * 0.29 + 1.0),
                hash(f * 0.37 + 2.0),
                1.5 + 3.0 * hash(f * 0.11),
                0.0,
            ],
        };
        gpu.queue
            .write_buffer(&self.ubuf, 0, bytemuck::bytes_of(&u));
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        {
            let mut rp = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("fiddlers print"),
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
            rp.set_pipeline(&print.pipe);
            if let Some(b) = &self.bind {
                rp.set_bind_group(0, b, &[]);
            }
            rp.draw(0..3, 0..1);
        }
        gpu.queue.submit([enc.finish()]);
    }

    /// The drawing last exposed, to print.
    pub fn drawing(&self) -> i64 {
        self.drawn.unwrap_or(0)
    }
}
