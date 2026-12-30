//! Kinemacolor, the long way: G. A. Smith's process (Southwick, Sussex, 1906; shown by Charles Urban from 1908)
//! photographed black-and-white film through a turning wheel of a red and a green filter, 32 frames a second,
//! so each colour was a separate exposure a thirty-second of a second after the other; the projector turned
//! the same wheel before the same frames. So here: the scene is exposed 32 times a second, alternately into
//! the red record and the green (`scene.wgsl`, the birds painted over each exposure as they are at that
//! instant), and each frame the screen is the last red record through its filter plus the last green through
//! its own (`print.wgsl`), each record with its own grain, weave and flicker. What moves between the two
//! exposures (a bird's song flickering, a bird in flight) splits into red and green: the process's fringing.

use crate::sky::View;
use bytemuck::{Pod, Zeroable};
use toy_kit::gpu::textures::{decode, Pixels, Texture};
use toy_kit::gpu::Gpu;
use toy_kit::paint::Painter;
use toy_kit::Assets;

/// Exposures a second (16 colour pictures a second).
pub const EXPOSURES: f64 = 32.0;
/// The records' size against the screen's.
pub const SCALE: f32 = 0.5;
const RECORD: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct SceneU {
    disc: [f32; 4],
    e: [f32; 4],
    n: [f32; 4],
    f: [f32; 4],
    sun: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct PrintU {
    size: [f32; 4],
    wr: [f32; 4],
    wg: [f32; 4],
    out: [f32; 4],
}

/// One record: its texture, what it was exposed with.
struct Record {
    view: wgpu::TextureView,
    weave: [f32; 2],
    flicker: f32,
    seed: f32,
}

pub struct Film {
    scene: Option<wgpu::RenderPipeline>,
    print: Option<wgpu::RenderPipeline>,
    scene_layout: wgpu::BindGroupLayout,
    print_layout: wgpu::BindGroupLayout,
    scene_bind: Option<wgpu::BindGroup>,
    print_bind: wgpu::BindGroup,
    scene_buf: wgpu::Buffer,
    print_buf: wgpu::Buffer,
    sampler: wgpu::Sampler,
    records: [Record; 2],
    size: [u32; 2],
    pub painter: Painter,
    last: Option<i64>,
    /// The month's picture and the lights as read in `new` (every data file is read there, before
    /// the first frame), decoded in [`Film::warm`]'s slices.
    day_file: Vec<u8>,
    lights_file: Vec<u8>,
    day: Option<Pixels>,
    lights: Option<Pixels>,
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

fn sampler_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
        count: None,
    }
}

fn record_size(size: [u32; 2]) -> [u32; 2] {
    [
        ((size[0] as f32 * SCALE).round() as u32).clamp(1, 4096),
        ((size[1] as f32 * SCALE).round() as u32).clamp(1, 4096),
    ]
}

fn record_view(gpu: &Gpu, size: [u32; 2]) -> wgpu::TextureView {
    let s = record_size(size);
    gpu.texture(&wgpu::TextureDescriptor {
        label: Some("chorus record"),
        size: wgpu::Extent3d {
            width: s[0],
            height: s[1],
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: RECORD,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    })
    .create_view(&Default::default())
}

fn pipeline(
    gpu: &Gpu,
    label: &str,
    wgsl: &str,
    layout: &wgpu::BindGroupLayout,
    format: wgpu::TextureFormat,
) -> wgpu::RenderPipeline {
    let shader = gpu.shader(label, wgsl);
    let pl = gpu
        .device
        .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some(label),
            bind_group_layouts: &[Some(layout)],
            immediate_size: 0,
        });
    gpu.device
        .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(label),
            layout: Some(&pl),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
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

fn buffer(gpu: &Gpu, label: &str, size: usize) -> wgpu::Buffer {
    gpu.buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: size as u64,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

/// The Earth's picture's file for a month (one of the four the toy carries).
fn day_name(month: u32) -> String {
    let m = [1, 4, 7, 10][(((month + 1) % 12) / 3) as usize % 4];
    format!("chorus-earth-{m:02}.jpg")
}

/// A data file's bytes, or none (logged): a missing picture fails its decode in `warm`, which leaves
/// the Earth black rather than the toy unopened.
fn read(assets: &dyn Assets, name: &str) -> Vec<u8> {
    assets.read(name).unwrap_or_else(|e| {
        toy_kit::log(&format!("chorus: {name}: {e}"));
        Vec::new()
    })
}

/// The picture with the cities' lights in its alpha, on the GPU.
fn earth(gpu: &Gpu, mut day: Pixels, lights: &Pixels) -> Texture {
    if lights.width == day.width && lights.height == day.height {
        for (px, l) in day.data.as_chunks_mut::<4>().0.iter_mut().zip(&lights.data) {
            px[3] = *l;
        }
    }
    Texture::from_pixels(gpu, "chorus earth", &day, false)
}

impl Film {
    /// The film's targets and its data files now; its picture of the Earth decoded and its pipelines
    /// made in [`Film::warm`]'s slices.
    pub fn new(gpu: &Gpu, assets: &dyn Assets, month: u32, size: [u32; 2]) -> Film {
        let sampler = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("chorus"),
            address_mode_u: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            ..Default::default()
        });
        let scene_layout = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("chorus scene"),
                entries: &[uniform_entry(0), texture_entry(1), sampler_entry(2)],
            });
        let print_layout = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("chorus print"),
                entries: &[
                    uniform_entry(0),
                    texture_entry(1),
                    texture_entry(2),
                    sampler_entry(3),
                ],
            });
        let scene_buf = buffer(gpu, "chorus scene", std::mem::size_of::<SceneU>());
        let print_buf = buffer(gpu, "chorus print", std::mem::size_of::<PrintU>());
        let records = [0, 1].map(|i| Record {
            view: record_view(gpu, size),
            weave: [0.0; 2],
            flicker: 1.0,
            seed: i as f32,
        });
        let print_bind = Self::print_bind(gpu, &print_layout, &print_buf, &records, &sampler);
        Film {
            scene: None,
            print: None,
            scene_layout,
            print_layout,
            scene_bind: None,
            print_bind,
            scene_buf,
            print_buf,
            sampler,
            records,
            size,
            painter: Painter::with_format(gpu, RECORD),
            last: None,
            day_file: read(assets, &day_name(month)),
            lights_file: read(assets, "chorus-lights.png"),
            day: None,
            lights: None,
        }
    }

    /// One slice of the setup left from `new` (the picture decoded, then uploaded, then each pipeline);
    /// true once all is done.
    pub fn warm(&mut self, gpu: &Gpu) -> anyhow::Result<bool> {
        if self.scene_bind.is_none() {
            if self.day.is_none() {
                self.day = Some(decode(&std::mem::take(&mut self.day_file), 4)?);
            } else if self.lights.is_none() {
                self.lights = Some(decode(&std::mem::take(&mut self.lights_file), 1)?);
            } else if let (Some(d), Some(l)) = (self.day.take(), self.lights.take()) {
                let earth = earth(gpu, d, &l);
                self.scene_bind = Some(self.scene_bind(gpu, &earth));
            }
            return Ok(false);
        }
        if self.scene.is_none() {
            let wgsl = include_str!("scene.wgsl");
            self.scene = Some(pipeline(
                gpu,
                "chorus scene",
                wgsl,
                &self.scene_layout,
                RECORD,
            ));
            return Ok(false);
        }
        if self.print.is_none() {
            let wgsl = include_str!("print.wgsl");
            self.print = Some(pipeline(
                gpu,
                "chorus print",
                wgsl,
                &self.print_layout,
                gpu.format,
            ));
        }
        Ok(true)
    }

    fn scene_bind(&self, gpu: &Gpu, earth: &Texture) -> wgpu::BindGroup {
        let view = earth.texture.create_view(&Default::default());
        gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("chorus scene"),
            layout: &self.scene_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.scene_buf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        })
    }

    fn print_bind(
        gpu: &Gpu,
        layout: &wgpu::BindGroupLayout,
        buf: &wgpu::Buffer,
        records: &[Record; 2],
        sampler: &wgpu::Sampler,
    ) -> wgpu::BindGroup {
        gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("chorus print"),
            layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: buf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&records[0].view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&records[1].view),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
            ],
        })
    }

    pub fn resize(&mut self, gpu: &Gpu, size: [u32; 2]) {
        if size == self.size {
            return;
        }
        for r in &mut self.records {
            r.view = record_view(gpu, size);
        }
        self.print_bind = Self::print_bind(
            gpu,
            &self.print_layout,
            &self.print_buf,
            &self.records,
            &self.sampler,
        );
        self.size = size;
        self.last = None;
    }

    /// Whether `warm` is done.
    pub fn ready(&self) -> bool {
        self.scene.is_some() && self.scene_bind.is_some() && self.print.is_some()
    }

    /// The exposures due by `t` (their numbers: even red, odd green), at most one of each colour.
    pub fn due(&self, t: f64) -> Vec<i64> {
        let k = (t * EXPOSURES).floor() as i64;
        match self.last {
            Some(l) if l >= k => Vec::new(),
            Some(l) if l + 1 == k => vec![k],
            _ => vec![k - 1, k],
        }
    }

    /// A number 0..1 for exposure `k`'s `what`: the same for the same exposure however many frames were drawn.
    fn roll(k: i64, what: u32) -> f32 {
        let mut h = (k as u32) ^ what.wrapping_mul(0x9E37_79B9) ^ 0x2B0B_1906;
        h ^= h >> 16;
        h = h.wrapping_mul(0x7FEB_352D);
        h ^= h >> 15;
        h = h.wrapping_mul(0x846C_A68B);
        h ^= h >> 16;
        (h >> 8) as f32 / (1u32 << 24) as f32
    }

    /// Exposure `k` of the scene as it is now: the Earth (`view` in points, `ppp` pixels a point, `sun` its
    /// direction), then whatever the toy has put in `painter` (in record pixels: points times
    /// [`Film::px`]).
    pub fn expose(&mut self, gpu: &Gpu, k: i64, view: &View, sun: [f64; 3], t: f64, ppp: f32) {
        let (Some(scene), Some(bind)) = (&self.scene, &self.scene_bind) else {
            return;
        };
        let px = ppp * SCALE;
        let v = |a: [f64; 3]| [a[0] as f32, a[1] as f32, a[2] as f32, 0.0];
        let u = SceneU {
            disc: [
                view.c[0] as f32 * px,
                view.c[1] as f32 * px,
                view.r as f32 * px,
                0.0,
            ],
            e: v(view.e),
            n: v(view.n),
            f: v(view.f),
            sun: [sun[0] as f32, sun[1] as f32, sun[2] as f32, t as f32],
        };
        gpu.queue
            .write_buffer(&self.scene_buf, 0, bytemuck::bytes_of(&u));
        let i = k.rem_euclid(2) as usize;
        let (wx, wy, fl) = (Self::roll(k, 1), Self::roll(k, 2), Self::roll(k, 3));
        let r = &mut self.records[i];
        r.weave = [(wx - 0.5) * 2.0, (wy - 0.5) * 2.0];
        r.flicker = 0.965 + 0.05 * fl;
        r.seed = (k.rem_euclid(997)) as f32;
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("chorus exposure"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &r.view,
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
            pass.set_pipeline(scene);
            pass.set_bind_group(0, bind, &[]);
            pass.draw(0..3, 0..1);
        }
        let rs = record_size(self.size);
        self.painter.render(gpu, &mut enc, &r.view, rs, None);
        gpu.queue.submit([enc.finish()]);
        self.last = Some(self.last.map_or(k, |l| l.max(k)));
    }

    /// Record pixels a point.
    pub fn px(ppp: f32) -> f32 {
        ppp * SCALE
    }

    /// The screen: the two last records each through its filter, added.
    pub fn print(&mut self, gpu: &Gpu, out: &wgpu::TextureView, t: f64) {
        let Some(pipe) = &self.print else { return };
        let [r, g] = &self.records;
        let srgb = gpu.format.is_srgb() as u32 as f32;
        // the shutter's flicker, softened: the eye sees 16 colour pictures a second at a small fraction
        let shutter = 1.0 - 0.012 * (0.5 + 0.5 * (t * 16.0 * std::f64::consts::TAU).sin() as f32);
        let u = PrintU {
            size: [
                self.size[0] as f32,
                self.size[1] as f32,
                record_size(self.size)[0] as f32 / self.size[0].max(1) as f32,
                t as f32,
            ],
            wr: [r.weave[0], r.weave[1], r.flicker, r.seed],
            wg: [g.weave[0], g.weave[1], g.flicker, g.seed],
            out: [srgb, shutter, 0.0, 0.0],
        };
        gpu.queue
            .write_buffer(&self.print_buf, 0, bytemuck::bytes_of(&u));
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("chorus print"),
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
            pass.set_pipeline(pipe);
            pass.set_bind_group(0, &self.print_bind, &[]);
            pass.draw(0..3, 0..1);
        }
        gpu.queue.submit([enc.finish()]);
    }
}
