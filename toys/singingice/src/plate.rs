//! The plate: one glass dry plate in the camera's back, kept for a whole take. Every exposure's light is
//! added to what it has already had (a float texture that nothing clears until the plate is changed),
//! and what the reader sees is that sum developed and printed: the gelatine's characteristic curve (a
//! toe, then density rising with the log of the light over a wide latitude, then a shoulder where the silver is used up), the
//! emulsion's grain (its own for each plate), the fog that every exposure adds from the dark field ("the
//! ultimate sum of these insignificant effects will finally become appreciable", Marey), the lens's fall
//! off to the corners, dust on the negative printed as white specks, and the print's warm black and cream.
//! Changing the plate draws the dark slide down across the picture, and the new plate is black.

use crate::shot::Mark;
use toy_kit::paint::Painter;
use toy_kit::Gpu;

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

const WGSL: &str = r#"
struct U { size: vec2<f32>, n: f32, seed: f32, slide: f32, horizon: f32, ppp: f32, gain: f32 };
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var acc: texture_2d<f32>;

@vertex fn vs_main(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
  let x = f32((i << 1u) & 2u);
  let y = f32(i & 2u);
  return vec4<f32>(x * 2.0 - 1.0, 1.0 - y * 2.0, 0.0, 1.0);
}

fn hash(q: vec2<f32>) -> f32 { return fract(sin(dot(q, vec2<f32>(127.1, 311.7))) * 43758.5453); }
fn vnoise(p: vec2<f32>) -> f32 {
  let i = floor(p); let f = fract(p); let w = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), w.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), w.x), w.y);
}

@fragment fn fs_main(@builtin(position) fc: vec4<f32>) -> @location(0) vec4<f32> {
  let px = fc.xy;
  let uv = px / u.size;
  let s = vec2<f32>(u.seed * 17.13, u.seed * 5.71);
  var e = textureLoad(acc, vec2<i32>(px), 0).r * u.gain;
  // the dark field's own light, a little every exposure: most from the sky over the far shore, some from
  // the ice's sheen toward the horizon, a trace everywhere
  let below = (px.y - u.horizon) / u.size.y;
  let sky = smoothstep(0.004, -0.03, below);
  let sheen = exp(-max(below, 0.0) / 0.06) * (1.0 - sky);
  e = e + u.n * (0.00025 + 0.0011 * sky * (0.6 + 0.4 * uv.y / max(u.horizon / u.size.y, 0.01)) + 0.0011 * sheen);
  // the lens: less light to the corners (cos^4 of the angle off the axis, a long focus)
  let r = (uv - vec2<f32>(0.5, 0.5)) * vec2<f32>(u.size.x / u.size.y, 1.0);
  e = e * (1.0 - 0.55 * dot(r, r));
  // uneven development: the developer flowed over the plate unevenly
  e = e * (0.93 + 0.14 * vnoise(uv * vec2<f32>(3.0, 6.0) + s));
  // the characteristic curve: toe, straight line, shoulder
  // (a dry plate's long straight line: density rises with the log of the light over a wide range)
  let le = max(e, 0.0);
  var d = clamp(log2(1.0 + 3.0 * le) / log2(1.0 + 3.0 * 7.0), 0.0, 1.0);
  d = d * d * (2.2 - 1.2 * d) * smoothstep(0.0, 0.25, le + 0.02);
  // grain: clumps of silver, finer where the plate saw much light; each plate its own
  let gp = px / max(u.ppp * 0.9, 1.0);
  let g = (hash(floor(gp) + s) - 0.5) * 0.7 + (vnoise(gp * 0.35 + s) - 0.5) * 0.6;
  d = clamp(d + g * (0.05 * d * (1.0 - d) * 4.0 + 0.012), 0.0, 1.0);
  // dust on the negative: it held back the printing light, so it prints white
  let cell = floor(px / (46.0 * u.ppp));
  let hc = hash(cell + s * 3.0);
  if (hc > 0.965) {
    let c = (cell + vec2<f32>(hash(cell + s + 1.0), hash(cell + s + 2.0))) * 46.0 * u.ppp;
    let rr = (0.5 + 1.6 * hash(cell + s + 3.0)) * u.ppp;
    d = max(d, 0.85 * smoothstep(rr, rr * 0.4, length(px - c)));
  }
  // the print: an albumen paper's warm black and its cream
  let black = vec3<f32>(0.035, 0.028, 0.024);
  let white = vec3<f32>(0.93, 0.89, 0.80);
  var col = mix(black, white, d);
  col = mix(col, col * vec3<f32>(1.02, 0.98, 0.92), d * (1.0 - d) * 1.5);
  // the dark slide coming down over the plate as it is changed
  let edge = u.slide * u.size.y;
  if (u.slide > 0.0 && px.y < edge) {
    col = black * (0.9 + 0.2 * hash(floor(px / 3.0)));
  }
  if (u.slide > 0.0 && abs(px.y - edge) < 2.0 * u.ppp) {
    col = vec3<f32>(0.12, 0.10, 0.08);
  }
  return vec4<f32>(col, 1.0);
}
"#;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Uniform {
    size: [f32; 2],
    n: f32,
    seed: f32,
    slide: f32,
    horizon: f32,
    ppp: f32,
    gain: f32,
}

pub struct Plate {
    size: [u32; 2],
    view: wgpu::TextureView,
    painter: Painter,
    pipeline: wgpu::RenderPipeline,
    bind: wgpu::BindGroup,
    uniform: wgpu::Buffer,
    layout: wgpu::BindGroupLayout,
    /// the plate must be emptied before the next marks
    pub fresh: bool,
}

impl Plate {
    pub fn new(gpu: &Gpu, size: [u32; 2]) -> Plate {
        let layout = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("plate"),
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
                    wgpu::BindGroupLayoutEntry {
                        binding: 1,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: false },
                            view_dimension: wgpu::TextureViewDimension::D2,
                            multisampled: false,
                        },
                        count: None,
                    },
                ],
            });
        let shader = gpu.shader("singingice-plate", WGSL);
        let pipeline = gpu.fullscreen_pipeline("singingice-plate", &shader, &[&layout], None);
        let uniform = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("plate"),
            size: std::mem::size_of::<Uniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let (view, bind) = Plate::target(gpu, size, &layout, &uniform);
        Plate {
            size,
            view,
            painter: Painter::with_format(gpu, FORMAT),
            pipeline,
            bind,
            uniform,
            layout,
            fresh: true,
        }
    }

    fn target(
        gpu: &Gpu,
        size: [u32; 2],
        layout: &wgpu::BindGroupLayout,
        uniform: &wgpu::Buffer,
    ) -> (wgpu::TextureView, wgpu::BindGroup) {
        let tex = gpu.texture(&wgpu::TextureDescriptor {
            label: Some("plate"),
            size: wgpu::Extent3d {
                width: size[0].max(1),
                height: size[1].max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let view = tex.create_view(&Default::default());
        let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("plate"),
            layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniform.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
            ],
        });
        (view, bind)
    }

    pub fn resize(&mut self, gpu: &Gpu, size: [u32; 2]) {
        if size != self.size {
            self.size = size;
            let (view, bind) = Plate::target(gpu, size, &self.layout, &self.uniform);
            self.view = view;
            self.bind = bind;
            self.fresh = true;
        }
    }

    /// Lays the waiting marks onto the plate (emptying it first if it is new), then develops and prints it
    /// into `out`, after dimming what it holds by `dim` (0..1). `n` is how many exposures the plate has had, `slide` the dark slide's edge (0..1, or 0).
    #[allow(clippy::too_many_arguments)] // the print's few settings, each a plain number
    pub fn draw(
        &mut self,
        gpu: &Gpu,
        out: &wgpu::TextureView,
        marks: &mut Vec<Mark>,
        dim: f32,
        n: u32,
        seed: u32,
        slide: f32,
        horizon: f32,
        ppp: f32,
    ) {
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        if self.fresh || !marks.is_empty() || dim > 0.0 {
            if dim > 0.0 {
                // what the plate holds dimmed (a black sheet laid over, premultiplied), before this
                // frame's marks
                let [w, h] = [self.size[0] as f32, self.size[1] as f32];
                self.painter.line(
                    [0.5 * w, -w],
                    [0.5 * w, h + w],
                    w,
                    0.6,
                    [0.0, 0.0, 0.0, dim],
                );
            }
            for m in marks.drain(..) {
                let c = [m.lum, m.lum, m.lum, 1.0];
                if m.ring > 0.0 {
                    self.painter.glow_ring(m.a, m.r, m.ring, m.soft, c);
                } else {
                    self.painter.glow(m.a, m.b, m.r, m.soft, c);
                }
            }
            let clear = self.fresh.then_some([0.0, 0.0, 0.0, 0.0]);
            self.painter
                .render(gpu, &mut enc, &self.view, self.size, clear);
            self.fresh = false;
        }
        let u = Uniform {
            size: [self.size[0] as f32, self.size[1] as f32],
            n: n as f32,
            seed: (seed % 997) as f32,
            slide,
            horizon,
            ppp,
            gain: 1.0,
        };
        gpu.queue
            .write_buffer(&self.uniform, 0, bytemuck::bytes_of(&u));
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("plate print"),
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
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.bind, &[]);
            pass.draw(0..3, 0..1);
        }
        gpu.queue.submit([enc.finish()]);
    }
}
