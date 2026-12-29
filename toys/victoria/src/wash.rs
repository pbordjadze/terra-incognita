//! The painted backgrounds (wash.wgsl): one for each light, painted once at the screen's size in strips (washes
//! are soft; the paper's tooth is added at full size in the composite), and laid under the cels each frame.
//! The time of day changes by the camera's dissolve from one painting to the next, as a cartoon's did: the
//! scene faded out on one background, the film wound back, and faded in on the next.

use crate::later::Later;
use crate::scene::{Cam, Pad, MAX_PADS};
use toy_kit::Gpu;

const COMPOSITE: &str = r#"
struct U { w: vec4<f32>, size: vec2<f32>, tint: f32, still: f32 };
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var a: texture_2d<f32>;
@group(0) @binding(2) var b: texture_2d<f32>;
@group(0) @binding(3) var c: texture_2d<f32>;
@group(0) @binding(4) var s: sampler;
struct VO { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> };
@vertex fn vs_main(@builtin(vertex_index) i: u32) -> VO {
  let x = f32((i << 1u) & 2u);
  let y = f32(i & 2u);
  var o: VO;
  o.pos = vec4<f32>(x * 2.0 - 1.0, 1.0 - y * 2.0, 0.0, 1.0);
  o.uv = vec2<f32>(x, y);
  return o;
}
fn hash(p: vec2<f32>) -> f32 { return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn noise(p: vec2<f32>) -> f32 {
  let i = floor(p); let f = fract(p); let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), w.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), w.x), w.y);
}
@fragment fn fs_main(i: VO) -> @location(0) vec4<f32> {
  let col = textureSample(a, s, i.uv).rgb * u.w.x + textureSample(b, s, i.uv).rgb * u.w.y + textureSample(c, s, i.uv).rgb * u.w.z;
  // the paper's tooth: a cold-pressed sheet, the washes settled darker in its hollows
  let k = u.size.x / 1179.0;
  let px = i.uv * u.size / max(k, 0.3);
  let tooth = noise(px / 3.1) * 0.6 + noise(px / 7.3 + 11.0) * 0.4;
  let grain = 1.0 - 0.07 * (tooth - 0.5) - 0.025 * smoothstep(0.55, 0.9, noise(px / 1.6 + 3.0));
  // three cels lie over it, each a little grey (the nitrate's density), and the lens is a little dim at its corners
  let d = i.uv - 0.5;
  let vig = 1.0 - 0.16 * dot(d, d) * 2.0;
  return vec4<f32>(col * grain * u.tint * vig, 1.0);
}
"#;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct WashU {
    size: [f32; 2],
    model: f32,
    npads: f32,
    cam: [f32; 4],
    strip: [f32; 4],
    pads: [[f32; 4]; MAX_PADS],
}

/// The wash's pipeline and the composite's, compiled off the toy's making.
struct Pipes {
    wash: wgpu::RenderPipeline,
    comp: wgpu::RenderPipeline,
}

pub struct Paintings {
    pipes: Later<Pipes>,
    wash_bind: wgpu::BindGroup,
    wash_u: wgpu::Buffer,
    comp_bgl: wgpu::BindGroupLayout,
    comp_bind: wgpu::BindGroup,
    comp_u: wgpu::Buffer,
    sampler: wgpu::Sampler,
    /// The three paintings laid under the cels.
    canvases: Vec<wgpu::Texture>,
    /// After a resize, the canvas the next painting is made on, laid in its place once done (the old
    /// one shown meanwhile, stretched): one spare canvas at a time, not three.
    easel: Option<wgpu::Texture>,
    /// The screen changed size since the paintings were made.
    fresh: bool,
    strip: wgpu::Texture,
    strip_view: wgpu::TextureView,
    size: [u32; 2],
    /// The strip being painted next: which painting, and its first row.
    at: (usize, u32),
    /// Rows to a strip, set by how long the last strip took.
    rows: u32,
    /// A strip is on the GPU still, and when it was sent: the next waits for it, without blocking.
    busy: std::sync::Arc<std::sync::atomic::AtomicBool>,
    sent: f64,
}

/// How long one strip of painting may take, in milliseconds: in the warming, and in a frame while a
/// resized screen's paintings are made again.
pub const WARM_MS: f64 = 6.0;
pub const FRAME_MS: f64 = 3.0;

fn uniform_entry(binding: u32, vis: wgpu::ShaderStages) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: vis,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}

fn tex_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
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

fn canvases(gpu: &Gpu, size: [u32; 2]) -> Vec<wgpu::Texture> {
    (0..3)
        .map(|_| {
            gpu.texture(&wgpu::TextureDescriptor {
                label: Some("victoria background"),
                size: wgpu::Extent3d {
                    width: size[0].max(1),
                    height: size[1].max(1),
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: gpu.format,
                usage: wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
        })
        .collect()
}

/// The strip a painting is made in, a few rows at a time, then copied into its place: painting straight
/// into the whole canvas would load and store all of it for every strip.
fn strip_canvas(gpu: &Gpu, width: u32) -> wgpu::Texture {
    gpu.texture(&wgpu::TextureDescriptor {
        label: Some("victoria strip"),
        size: wgpu::Extent3d {
            width: width.max(1),
            height: STRIP,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: gpu.format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    })
}

/// One pixel drawn with a pipeline, waited for.
fn trial(gpu: &Gpu, pipe: &wgpu::RenderPipeline, bind: &wgpu::BindGroup) {
    let t = strip_canvas(gpu, 1);
    let view = t.create_view(&Default::default());
    let mut enc = gpu.device.create_command_encoder(&Default::default());
    {
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("trial"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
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
        pass.set_scissor_rect(0, 0, 1, 1);
        pass.draw(0..3, 0..1);
    }
    gpu.queue.submit([enc.finish()]);
    let _ = gpu.device.poll(wgpu::PollType::wait_indefinitely());
}

/// The most rows a strip holds.
const STRIP: u32 = 64;

/// The paintings are made at the screen's own size: the cels' ink lies on them at full size, and a
/// softened background would read as out of focus behind them.
fn half(w: u32, h: u32) -> [u32; 2] {
    [w.max(1), h.max(1)]
}

impl Paintings {
    pub fn new(gpu: &Gpu, w: u32, h: u32) -> Paintings {
        let dev = &gpu.device;
        let wash_u = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("wash u"),
            size: std::mem::size_of::<WashU>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let wbgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("wash"),
            entries: &[uniform_entry(0, wgpu::ShaderStages::FRAGMENT)],
        });
        let wash_bind = dev.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("wash"),
            layout: &wbgl,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wash_u.as_entire_binding(),
            }],
        });
        let comp_u = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("composite u"),
            size: 32,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let comp_bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("composite"),
            entries: &[
                uniform_entry(0, wgpu::ShaderStages::FRAGMENT),
                tex_entry(1),
                tex_entry(2),
                tex_entry(3),
                wgpu::BindGroupLayoutEntry {
                    binding: 4,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let sampler = dev.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("victoria"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let size = half(w, h);
        let canvases = canvases(gpu, size);
        let comp_bind = Self::bind(gpu, &comp_bgl, &comp_u, &canvases, &sampler);
        let pipes = {
            let (gpu, wbgl, cbgl) = (gpu.clone(), wbgl.clone(), comp_bgl.clone());
            let wash_bind = wash_bind.clone();
            Later::new(move || {
                let pipes = Pipes {
                    wash: gpu.fullscreen_pipeline(
                        "victoria wash",
                        &gpu.shader("victoria wash", include_str!("wash.wgsl")),
                        &[&wbgl],
                        None,
                    ),
                    comp: gpu.fullscreen_pipeline(
                        "victoria composite",
                        &gpu.shader("victoria composite", COMPOSITE),
                        &[&cbgl],
                        None,
                    ),
                };
                // a first draw here too: some drivers finish a shader's compile only when it is first used
                trial(&gpu, &pipes.wash, &wash_bind);
                pipes
            })
        };
        let strip = strip_canvas(gpu, size[0]);
        Paintings {
            pipes,
            wash_bind,
            wash_u,
            comp_bgl,
            comp_bind,
            comp_u,
            sampler,
            canvases,
            easel: None,
            fresh: false,
            strip_view: strip.create_view(&Default::default()),
            strip,
            size,
            at: (0, 0),
            rows: 4,
            busy: Default::default(),
            sent: 0.0,
        }
    }

    fn bind(
        gpu: &Gpu,
        bgl: &wgpu::BindGroupLayout,
        u: &wgpu::Buffer,
        canvases: &[wgpu::Texture],
        sampler: &wgpu::Sampler,
    ) -> wgpu::BindGroup {
        let views: Vec<wgpu::TextureView> = canvases
            .iter()
            .map(|t| t.create_view(&Default::default()))
            .collect();
        gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("composite"),
            layout: bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: u.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&views[0]),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&views[1]),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::TextureView(&views[2]),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
            ],
        })
    }

    /// The screen changed size: the paintings made again, one at a time, the old ones shown meanwhile.
    pub fn resize(&mut self, gpu: &Gpu, w: u32, h: u32) {
        let size = half(w, h);
        if size == self.size {
            return;
        }
        self.size = size;
        self.fresh = true;
        self.easel = None;
        self.strip = strip_canvas(gpu, size[0]);
        self.strip_view = self.strip.create_view(&Default::default());
        self.at = (0, 0);
    }

    /// Whether all three paintings are made for this size (and the last strip is off the GPU).
    pub fn done(&self) -> bool {
        self.at.0 >= 3 && !self.busy.load(std::sync::atomic::Ordering::Acquire)
    }

    /// Whether a strip is still on the GPU.
    pub fn busy(&self) -> bool {
        self.busy.load(std::sync::atomic::Ordering::Acquire)
    }

    /// Whether the pipelines are compiled (without waiting).
    pub fn ready(&mut self) -> bool {
        self.pipes.ready()
    }

    /// The next strip of a painting sent to the GPU, if the last is done; never waits for the GPU (a
    /// driver's wait can stall far past the strip's own cost). Strips are sized so each takes the GPU
    /// about `ms`. True once all three paintings are made.
    pub fn step(&mut self, gpu: &Gpu, cam: &Cam, pads: &[Pad], ms: f64) -> bool {
        let _ = gpu.device.poll(wgpu::PollType::Poll);
        if !self.size_next(ms) {
            return false;
        }
        if self.at.0 >= 3 {
            return true;
        }
        self.paint_strip(gpu, cam, pads);
        false
    }

    /// The last strip's time sets the next one's rows, once it is done; false while it is still on the GPU.
    #[cfg(not(target_arch = "wasm32"))]
    fn size_next(&mut self, ms: f64) -> bool {
        if self.busy.load(std::sync::atomic::Ordering::Acquire) {
            return false;
        }
        if self.sent > 0.0 {
            // its time on the GPU, as seen from here
            let took = (toy_kit::wall_clock() - self.sent) * 1000.0;
            let scale = (ms / took.max(0.05)).clamp(0.5, 1.5);
            self.rows = ((self.rows as f64 * scale) as u32).clamp(1, STRIP);
            self.sent = 0.0;
        }
        true
    }

    /// On the web the GPU's answer comes only between frames, after the frame's own drawing, and the wall
    /// clock is the frame's, so a strip's time can't be seen from here: timed on it every strip took a frame
    /// or more and they shrank to one row, and a phone's three paintings took minutes (the toy never opened).
    /// There, a full strip each frame, sent without waiting for the last (the queue keeps them in order).
    #[cfg(target_arch = "wasm32")]
    fn size_next(&mut self, _ms: f64) -> bool {
        self.rows = STRIP;
        self.sent != toy_kit::wall_clock()
    }

    /// Paints the next strip of rows and copies it into its painting.
    fn paint_strip(&mut self, gpu: &Gpu, cam: &Cam, pads: &[Pad]) {
        let (m, row) = self.at;
        let rows = self.rows.min(self.size[1].saturating_sub(row)).max(1);
        if self.fresh && self.easel.is_none() {
            self.easel = Some(canvases(gpu, self.size).swap_remove(0));
        }
        let k = self.size[0] as f32 / cam.w.max(1.0);
        let mut u = WashU {
            size: [self.size[0] as f32, self.size[1] as f32],
            model: m as f32,
            npads: pads.len().min(MAX_PADS) as f32,
            cam: [cam.f * k, cam.cx * k, cam.horizon * k, crate::scene::EYE],
            strip: [row as f32, 0.0, 0.0, 0.0],
            pads: [[0.0; 4]; MAX_PADS],
        };
        for (d, p) in u.pads.iter_mut().zip(pads) {
            *d = [p.x, p.z, p.r, p.seed];
        }
        gpu.queue
            .write_buffer(&self.wash_u, 0, bytemuck::bytes_of(&u));
        let wash = &self.pipes.wait().wash;
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("wash"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.strip_view,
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
            pass.set_pipeline(wash);
            pass.set_bind_group(0, &self.wash_bind, &[]);
            pass.set_scissor_rect(0, 0, self.size[0], rows);
            pass.draw(0..3, 0..1);
        }
        let dest = self.easel.as_ref().unwrap_or(&self.canvases[m]);
        enc.copy_texture_to_texture(
            self.strip.as_image_copy(),
            wgpu::TexelCopyTextureInfo {
                texture: dest,
                mip_level: 0,
                origin: wgpu::Origin3d { x: 0, y: row, z: 0 },
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::Extent3d {
                width: self.size[0],
                height: rows,
                depth_or_array_layers: 1,
            },
        );
        gpu.queue.submit([enc.finish()]);
        self.busy.store(true, std::sync::atomic::Ordering::Release);
        let busy = self.busy.clone();
        gpu.queue.on_submitted_work_done(move || {
            busy.store(false, std::sync::atomic::Ordering::Release);
        });
        self.sent = toy_kit::wall_clock();
        if row + rows < self.size[1] {
            self.at = (m, row + rows);
            return;
        }
        // a painting done: after a resize it takes the old one's place
        if let Some(t) = self.easel.take() {
            self.canvases[m] = t;
            self.comp_bind = Self::bind(
                gpu,
                &self.comp_bgl,
                &self.comp_u,
                &self.canvases,
                &self.sampler,
            );
        }
        self.at = (m + 1, 0);
        if self.at.0 >= 3 {
            self.fresh = false;
        }
    }

    /// Lays the backgrounds, dissolved by `w` (dusk, night, dawn), over the whole target.
    pub fn render(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        size: [u32; 2],
        w: [f32; 3],
    ) {
        let u = [
            w[0],
            w[1],
            w[2],
            0.0,
            size[0] as f32,
            size[1] as f32,
            0.955,
            0.0,
        ];
        gpu.queue
            .write_buffer(&self.comp_u, 0, bytemuck::cast_slice(&u));
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("backgrounds"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target,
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
        pass.set_pipeline(&self.pipes.wait().comp);
        pass.set_bind_group(0, &self.comp_bind, &[]);
        pass.draw(0..3, 0..1);
    }
}
