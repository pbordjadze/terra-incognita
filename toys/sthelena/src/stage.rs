//! The stage: where the cloth hangs on the screen, the painting of the cloth (once, into a texture, as
//! the painters painted it before the tour), and each frame's show: the cloth cranked past the opening,
//! the cut-out figures run along their tracks over it, the footlights below and the proscenium round it (`stage.wgsl`).

use crate::sea::{metres_per_x, Sea, CLOTH, PATCHES, SHARKS, Z_NEAR};
use toy_kit::later::Later;
use toy_kit::Gpu;

/// The horizon's height on the cloth (from its top), the eye's height above the sea (m), and the scale
/// the most texels the cloth's painting may span either way (it is painted a texel to a pixel, so its
/// brushwork is never stretched, and on a screen too big for that, smaller the same both ways).
pub const V_HORIZON: f32 = 0.42;
pub const EYE: f32 = 11.0;
const MOST: f32 = 4096.0;
/// vec4s in the show's uniform: a header, four a shark, two a patch (the shader's array is 64 long).
const HEAD: usize = 4;
const SLOTS: usize = 64;
const _: () = assert!(HEAD + SHARKS * 4 + PATCHES * 2 <= SLOTS);

/// Where things are on the screen, in pixels.
#[derive(Clone, Copy, Debug)]
pub struct Layout {
    pub w: f32,
    pub h: f32,
    pub ppp: f32,
    /// the cloth's top (under the valance) and bottom (behind the footlights), its height, the horizon
    pub yv: f32,
    pub yf: f32,
    pub hc: f32,
    pub yh: f32,
    /// the eye's focal length in pixels (a metre at `z` metres out is `f / z` pixels)
    pub f: f32,
}

impl Layout {
    pub fn new(w: u32, h: u32, ppp: f64) -> Layout {
        let (w, h) = (w.max(1) as f32, h.max(1) as f32);
        let yv = h * 0.058;
        let yf = h * 0.925;
        let hc = (yf - yv).max(1.0);
        let yh = yv + V_HORIZON * hc;
        Layout {
            w,
            h,
            ppp: ppp.max(0.1) as f32,
            yv,
            yf,
            hc,
            yh,
            f: (yf - yh) * Z_NEAR / EYE,
        }
    }
    /// A place on the sea to the screen, given the cloth's scroll.
    pub fn screen(&self, x: f32, z: f32, scroll: f32) -> [f32; 2] {
        [
            (x - scroll) * self.hc + self.w * 0.5,
            self.yh + self.f * EYE / z.max(1.0),
        ]
    }
    /// A point on the screen to the sea (x along the cloth, z metres out); above the horizon, far out.
    pub fn sea(&self, p: [f32; 2], scroll: f32) -> (f32, f32) {
        let below = (p[1] - self.yh).max(self.hc * 0.02);
        let z = (self.f * EYE / below).clamp(Z_NEAR + 2.0, 400.0);
        ((p[0] - self.w * 0.5) / self.hc + scroll, z)
    }
    /// The cloth's scroll at its two ends (the screen's middle on the cloth).
    pub fn ends(&self) -> (f32, f32) {
        let half = self.w * 0.5 / self.hc;
        if half * 2.0 >= CLOTH {
            (CLOTH * 0.5, CLOTH * 0.5)
        } else {
            (half, CLOTH - half)
        }
    }
    fn bake_size(&self) -> [u32; 2] {
        let k = (MOST / (CLOTH * self.hc)).min(1.0);
        [
            ((CLOTH * self.hc * k) as u32).clamp(16, MOST as u32),
            ((self.hc * k) as u32).clamp(8, MOST as u32),
        ]
    }
}

/// A full-screen pass of our own: a uniform of `bytes` and, for the show, the painted cloth.
struct Pass {
    pipeline: Later<wgpu::RenderPipeline>,
    bind: wgpu::BindGroup,
    uniform: wgpu::Buffer,
}

impl Pass {
    fn new(
        gpu: &Gpu,
        label: &str,
        src: String,
        bytes: u64,
        tex: Option<&wgpu::TextureView>,
    ) -> Pass {
        let uniform = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some(label),
            size: bytes,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut layout = vec![wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        }];
        let sampler = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some(label),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        if tex.is_some() {
            layout.push(wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            });
            layout.push(wgpu::BindGroupLayoutEntry {
                binding: 2,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                count: None,
            });
        }
        let bgl = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some(label),
                entries: &layout,
            });
        let mut entries = vec![wgpu::BindGroupEntry {
            binding: 0,
            resource: uniform.as_entire_binding(),
        }];
        if let Some(view) = tex {
            entries.push(wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(view),
            });
            entries.push(wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::Sampler(&sampler),
            });
        }
        let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some(label),
            layout: &bgl,
            entries: &entries,
        });
        let pipeline = {
            let (gpu, label) = (gpu.clone(), label.to_string());
            Later::new(move || {
                let shader = gpu.shader(&label, &src);
                gpu.fullscreen_pipeline(&label, &shader, &[&bgl], None)
            })
        };
        Pass {
            pipeline,
            bind,
            uniform,
        }
    }

    fn render(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        data: &[[f32; 4]],
    ) {
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::cast_slice(data));
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("sthelena"),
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
        pass.set_pipeline(self.pipeline.wait());
        pass.set_bind_group(0, &self.bind, &[]);
        pass.draw(0..3, 0..1);
    }
}

const PRELUDE: &str = include_str!("prelude.wgsl");

/// A shader's source: as built in, or (`STHELENA_WGSL=<dir>`, off the web) read from that directory, to
/// iterate on the painting without a rebuild.
fn wgsl(name: &str, built: &'static str) -> String {
    #[cfg(not(target_arch = "wasm32"))]
    if let Ok(dir) = std::env::var("STHELENA_WGSL") {
        if let Ok(s) = std::fs::read_to_string(std::path::Path::new(&dir).join(name)) {
            return s;
        }
    }
    let _ = name;
    built.to_string()
}

/// The painted cloth and the show over it.
pub struct Stage {
    bake: Pass,
    show: Pass,
    cloth: wgpu::TextureView,
    pub baked: bool,
    size: [u32; 2],
}

/// What the show needs besides the sea.
#[derive(Clone, Copy, Default)]
pub struct Show {
    pub t: f32,
    pub scroll: f32,
    pub crank: f32,
    pub flicker: f32,
    pub motion: f32,
}

impl Stage {
    pub fn new(gpu: &Gpu, l: &Layout) -> Stage {
        let size = l.bake_size();
        let cloth = gpu
            .texture(&wgpu::TextureDescriptor {
                label: Some("sthelena-cloth"),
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
            .create_view(&Default::default());
        let prelude = wgsl("prelude.wgsl", PRELUDE);
        let bake_src = format!(
            "{prelude}\n{}\n{}",
            wgsl("land.wgsl", include_str!("land.wgsl")),
            wgsl("cloth.wgsl", include_str!("cloth.wgsl"))
        );
        let show_src = format!(
            "{prelude}\n{}\n{}",
            wgsl("pieces.wgsl", include_str!("pieces.wgsl")),
            wgsl("stage.wgsl", include_str!("stage.wgsl"))
        );
        Stage {
            bake: Pass::new(gpu, "sthelena-paint", bake_src, 64, None),
            show: Pass::new(
                gpu,
                "sthelena-show",
                show_src,
                (SLOTS * 16) as u64,
                Some(&cloth),
            ),
            cloth,
            baked: false,
            size,
        }
    }

    /// Whether both pipelines are made, polling one at a time (in a browser each compiles at its poll,
    /// a slice of its own).
    pub fn ready(&mut self) -> bool {
        self.bake.pipeline.ready() && self.show.pipeline.ready()
    }

    pub fn draw(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        l: &Layout,
        sea: &Sea,
        s: &Show,
    ) {
        if !self.baked {
            let head = [
                [self.size[0] as f32, self.size[1] as f32, CLOTH, V_HORIZON],
                [0.0; 4],
                [0.0; 4],
                [0.0; 4],
            ];
            self.bake.render(gpu, enc, &self.cloth, &head);
            self.baked = true;
        }
        let data = pack(l, sea, s);
        self.show.render(gpu, enc, target, &data);
    }
}

/// The show's uniform: the header, then the sharks far to near, the patches.
fn pack(l: &Layout, sea: &Sea, s: &Show) -> Vec<[f32; 4]> {
    let mut d = vec![[0.0f32; 4]; SLOTS];
    d[0] = [l.w, l.h, s.t, s.scroll];
    d[1] = [l.yv, l.yf, l.yh, l.hc];
    d[2] = [l.f, s.flicker, s.crank, CLOTH];
    d[3] = [l.ppp, s.motion, EYE, 0.0];
    let mut order: Vec<usize> = (0..SHARKS).collect();
    order.sort_by(|a, b| sea.sharks[*b].z.total_cmp(&sea.sharks[*a].z));
    for (k, &i) in order.iter().enumerate() {
        let sh = &sea.sharks[i];
        let [sx, sy] = l.screen(sh.x, sh.z, s.scroll);
        let len = sh.length * l.f / sh.z;
        let at = HEAD + k * 4;
        let off = sx < -len || sx > l.w + len || sh.z > 600.0;
        if off || !len.is_finite() {
            continue;
        }
        // side-on to us, as a figure on its track: turned to the way it swims along the cloth, and
        // narrowing to its edge as it turns about
        let face = (sh.heading.cos() * 2.5).clamp(-1.0, 1.0);
        let depth = sh.depth * len / sh.length;
        d[at] = [sx, sy, len, face];
        d[at + 1] = [depth, sh.tail, sh.mouth, sh.tilt];
        d[at + 2] = [(sh.depth / 3.0).min(1.0), sh.seed, sh.speed, 0.0];
        d[at + 3] = [
            sx - len * 0.7 - 12.0,
            sy - len * 0.32,
            sx + len * 0.7 + 12.0,
            sy + depth + len * (0.38 + 0.8 * sh.tilt) + 12.0,
        ];
    }
    let base = HEAD + SHARKS * 4;
    for (k, p) in sea.patches.iter().enumerate().filter(|(_, p)| p.alive) {
        let [sx, sy] = l.screen(p.x, p.z, s.scroll);
        let r = p.radius * l.f / p.z;
        d[base + k * 2] = [sx, sy, r, EYE / p.z];
        d[base + k * 2 + 1] = [p.density.max(0.0), p.boil, p.age, p.seed];
    }
    // (a metre across at the near water, for the shader's brush sizes)
    d[3][3] = l.hc / metres_per_x(l, Z_NEAR);
    d
}
