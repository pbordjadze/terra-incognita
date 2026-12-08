//! The vector monitor (`beam.wgsl` lays its face on the screen). The picture is a display list of line
//! segments, as Atari's Digital Vector Generator read one each refresh (Asteroids, 1979) and the colour XY
//! monitors drew Tempest's (1981): the beam is steered from each segment's start to its end with the
//! intensity the list gives it, nothing is scanned, the dark between lines is never visited.
//!
//! Nothing here is a raster of the scene. The tube's face is a phosphor that keeps light (`phos`, a float
//! texture): every display frame it fades by its persistence, and each segment adds the light of every pass
//! the beam made over it since the last frame. A pass takes time: the beam writes at `SPEED` points a second
//! and settles for `SETTLE` at each segment's start, so the whole list takes `period` seconds. A short list is
//! redrawn many times a frame and is steady; a long one is redrawn less often, so it is dimmer, and once a
//! pass takes longer than a frame some lines are missed one frame and caught the next: it flickers, as the
//! real ones did. Where two segments meet, the beam's round spots overlap and the joint burns brighter (the
//! dwell at a vector's ends).

use bytemuck::{Pod, Zeroable};
use toy_kit::paint::Painter;
use toy_kit::Gpu;

const WGSL: &str = include_str!("beam.wgsl");
const PHOSPHOR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

/// How fast the beam writes (points a second) and how long it settles at each segment's start (seconds).
/// Invented to suit the picture: the period's generators drew a few thousand short vectors a refresh.
pub const SPEED: f64 = 2.4e6;
pub const SETTLE: f64 = 1.0e-6;
/// The phosphor's persistence: its light falls to 1/e in this long (seconds).
pub const PERSIST: f64 = 0.07;
/// The pass a list of ordinary length takes; a list this long shows each segment at its own intensity.
const PERIOD_REF: f64 = 0.0095;
/// How strong the face's glow is beside a line's own light.
const HALO: f32 = 0.22;

/// One segment of the display list: from `a` to `b` (points), the beam's colour and intensity. A segment of
/// zero length is the beam held on a spot.
#[derive(Clone, Copy)]
pub struct Seg {
    pub a: [f32; 2],
    pub b: [f32; 2],
    pub c: [f32; 3],
    pub z: f32,
}

/// The display list of one refresh, in the order the beam draws it, and the wide glow some lines throw
/// (`halo`: the tube's face scattering light, not drawn by the beam, so it takes no time).
#[derive(Default)]
pub struct List {
    pub segs: Vec<Seg>,
    pub halo: Vec<Seg>,
    /// light scattered round a spot the beam burns hard (a flash's foot): centre, reach (points), colour,
    /// strength. It stands at its strength while it is listed, as the lines' glow does.
    pub bloom: Vec<([f32; 2], f32, [f32; 3], f32)>,
}

impl List {
    pub fn clear(&mut self) {
        self.segs.clear();
        self.halo.clear();
        self.bloom.clear();
    }

    pub fn seg(&mut self, a: [f32; 2], b: [f32; 2], c: [f32; 3], z: f32) {
        if z > 0.003 && a.iter().chain(b.iter()).all(|v| v.is_finite()) {
            self.segs.push(Seg { a, b, c, z });
        }
    }

    pub fn glow(&mut self, a: [f32; 2], b: [f32; 2], c: [f32; 3], z: f32) {
        if z > 0.003 && a.iter().chain(b.iter()).all(|v| v.is_finite()) {
            self.halo.push(Seg { a, b, c, z });
        }
    }

    pub fn bloom(&mut self, c: [f32; 2], reach: f32, col: [f32; 3], z: f32) {
        if z > 0.003 && reach > 0.0 && c.iter().all(|v| v.is_finite()) {
            self.bloom.push((c, reach, col, z));
        }
    }

    /// How long the beam takes over the list (seconds).
    pub fn period(&self) -> f64 {
        let mut t = 0.0;
        for s in &self.segs {
            t += len(s) as f64 / SPEED + SETTLE;
        }
        t.max(1e-4)
    }
}

fn len(s: &Seg) -> f32 {
    ((s.b[0] - s.a[0]).powi(2) + (s.b[1] - s.a[1]).powi(2)).sqrt()
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct U {
    /// width, height (px), px a point, the time
    screen: [f32; 4],
}

struct Face {
    size: [u32; 2],
    view: wgpu::TextureView,
    bind: wgpu::BindGroup,
}

pub struct Beam {
    painter: Painter,
    face: Option<Face>,
    bgl: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    uniform: wgpu::Buffer,
    lay: wgpu::RenderPipeline,
    /// when the face was last drawn, and where the beam was in its pass then (seconds into the pass)
    last: Option<f64>,
    cycle: f64,
    /// how long the last list took the beam (seconds)
    pub period: f64,
}

impl Beam {
    pub fn new(gpu: &Gpu) -> Beam {
        let dev = &gpu.device;
        let uniform = gpu.buffer(&wgpu::BufferDescriptor {
            label: Some("schumann u"),
            size: std::mem::size_of::<U>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("schumann face"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });
        let sampler = dev.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("schumann"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let shader = gpu.shader("schumann face", WGSL);
        let lay = gpu.fullscreen_pipeline("schumann face", &shader, &[&bgl], None);
        Beam {
            painter: Painter::with_format(gpu, PHOSPHOR),
            face: None,
            bgl,
            sampler,
            uniform,
            lay,
            last: None,
            cycle: 0.0,
            period: PERIOD_REF,
        }
    }

    fn face(&mut self, gpu: &Gpu, size: [u32; 2]) -> bool {
        if self.face.as_ref().is_some_and(|f| f.size == size) {
            return false;
        }
        let tex = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("schumann phosphor"),
            size: wgpu::Extent3d {
                width: size[0].max(1),
                height: size[1].max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: PHOSPHOR,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let view = tex.create_view(&Default::default());
        let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("schumann face"),
            layout: &self.bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: self.uniform.as_entire_binding(),
                },
            ],
        });
        self.face = Some(Face { size, view, bind });
        true
    }

    /// Forget the face's light (a restore, a jump in time): the next frame starts from a dark tube.
    pub fn reset(&mut self) {
        self.last = None;
    }

    /// The beam's passes over `list` since the last frame, onto the phosphor, and the tube's face onto `out`.
    pub fn draw(
        &mut self,
        gpu: &Gpu,
        out: &wgpu::TextureView,
        list: &List,
        t: f64,
        size: [u32; 2],
        ppp: f32,
    ) {
        let fresh = self.face(gpu, size);
        let period = list.period();
        self.period = period;
        // a first frame (or a new face) shows the tube as it stands after a while of drawing this list
        let elapsed = match self.last {
            Some(l) if !fresh => (t - l).clamp(0.0, 0.25),
            _ => 1.0,
        };
        let new = self.last.is_none() || fresh;
        self.last = Some(t);
        let fade = 1.0 - (-elapsed / PERSIST).exp();
        let k = (PERIOD_REF / PERSIST) as f32;
        let r = (-period / PERSIST).exp();
        let (w0, w1) = (self.cycle, self.cycle + elapsed);
        let p = &mut self.painter;
        // the phosphor fading since the last frame
        let (w, h) = (size[0] as f32, size[1] as f32);
        let mid = [w * 0.5, h * 0.5];
        p.disc(mid, w.hypot(h), 1.0, [0.0, 0.0, 0.0, fade as f32]);
        let mut at = 0.0f64;
        for s in &list.segs {
            let phase = at;
            at += len(s) as f64 / SPEED + SETTLE;
            // the passes over this segment in (w0, w1]: at phase + m * period
            let m_lo = ((w0 - phase) / period).floor() + 1.0;
            let m_hi = ((w1 - phase) / period).floor();
            let n = m_hi - m_lo + 1.0;
            if n < 1.0 {
                continue;
            }
            let age = w1 - (phase + m_hi * period);
            let passes =
                (-age / PERSIST).exp() * (1.0 - r.powf(n.min(4096.0))) / (1.0 - r).max(1e-9);
            let e = s.z * k * passes as f32;
            let (a, b) = (px(s.a, ppp), px(s.b, ppp));
            p.glow(a, b, 0.0, 0.8 * ppp, [s.c[0], s.c[1], s.c[2], e]);
        }
        for s in &list.halo {
            // the face's glow, fed as the lines' steady light is: it stands at `z` (dimmer for a long list)
            let e = s.z * (PERIOD_REF / period).min(1.5) as f32 * fade as f32;
            let (a, b) = (px(s.a, ppp), px(s.b, ppp));
            p.glow(a, b, 0.0, 7.0 * ppp, [s.c[0], s.c[1], s.c[2], e * HALO]);
        }
        for &(c, reach, col, z) in &list.bloom {
            let e = z * fade as f32;
            let c = px(c, ppp);
            p.glow(c, c, 0.0, reach * ppp, [col[0], col[1], col[2], e]);
        }
        self.cycle = w1.rem_euclid(period);
        let Some(face) = &self.face else { return };
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        p.render(
            gpu,
            &mut enc,
            &face.view,
            size,
            new.then_some([0.0, 0.0, 0.0, 0.0]),
        );
        gpu.queue.write_buffer(
            &self.uniform,
            0,
            bytemuck::bytes_of(&U {
                screen: [w, h, ppp, t as f32],
            }),
        );
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("schumann face"),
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
            pass.set_pipeline(&self.lay);
            pass.set_bind_group(0, &face.bind, &[]);
            pass.draw(0..3, 0..1);
        }
        gpu.queue.submit([enc.finish()]);
    }
}

fn px(p: [f32; 2], ppp: f32) -> [f32; 2] {
    [p[0] * ppp, p[1] * ppp]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_longer_list_takes_longer() {
        let mut l = List::default();
        l.seg([0.0, 0.0], [10000.0, 0.0], [1.0; 3], 1.0);
        let one = l.period();
        l.seg([0.0, 0.0], [10000.0, 0.0], [1.0; 3], 1.0);
        assert!(l.period() > one * 1.9);
        // a NaN never reaches the list
        l.seg([f32::NAN, 0.0], [1.0, 0.0], [1.0; 3], 1.0);
        assert_eq!(l.segs.len(), 2);
    }
}
