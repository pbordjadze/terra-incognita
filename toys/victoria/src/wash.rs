//! The painted backgrounds (wash.wgsl): one for each light, painted once at half the screen's size (washes
//! are soft; the paper's tooth is added at full size in the composite), and laid under the cels each frame.
//! The time of day changes by the camera's dissolve from one painting to the next, as a cartoon's did: the
//! scene faded out on one background, the film wound back, and faded in on the next.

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
    pads: [[f32; 4]; MAX_PADS],
}

pub struct Paintings {
    wash: wgpu::RenderPipeline,
    wash_bind: wgpu::BindGroup,
    wash_u: wgpu::Buffer,
    comp: wgpu::RenderPipeline,
    comp_bgl: wgpu::BindGroupLayout,
    comp_bind: wgpu::BindGroup,
    comp_u: wgpu::Buffer,
    sampler: wgpu::Sampler,
    views: Vec<wgpu::TextureView>,
    size: [u32; 2],
    /// Which of the three are painted for this size.
    pub painted: [bool; 3],
}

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

fn canvases(gpu: &Gpu, size: [u32; 2]) -> Vec<wgpu::TextureView> {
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
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
            .create_view(&Default::default())
        })
        .collect()
}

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
        let wash = gpu.fullscreen_pipeline(
            "victoria wash",
            &gpu.shader("victoria wash", include_str!("wash.wgsl")),
            &[&wbgl],
            None,
        );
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
        let comp = gpu.fullscreen_pipeline(
            "victoria composite",
            &gpu.shader("victoria composite", COMPOSITE),
            &[&comp_bgl],
            None,
        );
        let sampler = dev.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("victoria"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let size = half(w, h);
        let views = canvases(gpu, size);
        let comp_bind = Self::bind(gpu, &comp_bgl, &comp_u, &views, &sampler);
        Paintings {
            wash,
            wash_bind,
            wash_u,
            comp,
            comp_bgl,
            comp_bind,
            comp_u,
            sampler,
            views,
            size,
            painted: [false; 3],
        }
    }

    fn bind(
        gpu: &Gpu,
        bgl: &wgpu::BindGroupLayout,
        u: &wgpu::Buffer,
        views: &[wgpu::TextureView],
        sampler: &wgpu::Sampler,
    ) -> wgpu::BindGroup {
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

    /// The screen changed size: new canvases, to be painted again.
    pub fn resize(&mut self, gpu: &Gpu, w: u32, h: u32) {
        let size = half(w, h);
        if size == self.size {
            return;
        }
        self.size = size;
        self.views = canvases(gpu, size);
        self.comp_bind = Self::bind(
            gpu,
            &self.comp_bgl,
            &self.comp_u,
            &self.views,
            &self.sampler,
        );
        self.painted = [false; 3];
    }

    /// Paints the next background not yet painted; true once all three are.
    pub fn paint_one(&mut self, gpu: &Gpu, cam: &Cam, pads: &[Pad]) -> bool {
        let Some(m) = self.painted.iter().position(|p| !p) else {
            return true;
        };
        let k = self.size[0] as f32 / cam.w.max(1.0);
        let mut u = WashU {
            size: [self.size[0] as f32, self.size[1] as f32],
            model: m as f32,
            npads: pads.len().min(MAX_PADS) as f32,
            cam: [cam.f * k, cam.cx * k, cam.horizon * k, crate::scene::EYE],
            pads: [[0.0; 4]; MAX_PADS],
        };
        for (d, p) in u.pads.iter_mut().zip(pads) {
            *d = [p.x, p.z, p.r, p.seed];
        }
        gpu.queue
            .write_buffer(&self.wash_u, 0, bytemuck::bytes_of(&u));
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("wash"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.views[m],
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
            pass.set_pipeline(&self.wash);
            pass.set_bind_group(0, &self.wash_bind, &[]);
            pass.draw(0..3, 0..1);
        }
        gpu.queue.submit([enc.finish()]);
        self.painted[m] = true;
        self.painted.iter().all(|p| *p)
    }

    /// Lays the backgrounds, dissolved by `w` (dusk, night, dawn), over the whole target.
    pub fn render(
        &self,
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
        pass.set_pipeline(&self.comp);
        pass.set_bind_group(0, &self.comp_bind, &[]);
        pass.draw(0..3, 0..1);
    }
}
