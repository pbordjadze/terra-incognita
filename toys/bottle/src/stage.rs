//! The animation stand: the background painted once (`paint.wgsl`), the waves' sixteen drawings made once
//! (`waves.wgsl`, four to a picture), the cel inked each drawing (toy_kit's painter, black and white ink on a clear
//! sheet), and the camera that shoots them together every frame (`camera.wgsl`).

use crate::pass::{self, Pass, FLOATS};
use crate::view::View;
use toy_kit::paint::Painter;
use toy_kit::Gpu;

/// The film's speed (frames a second), and frames a drawing: shot on twos.
pub const FPS: f64 = 16.0;
pub const TWOS: i64 = 2;
/// Drawings in the waves' cycle.
pub const CYCLE: i64 = 16;

/// The bands each picture painted once is painted in, one a slice of the warm-up.
const BANDS: usize = 64;

const STILL: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

pub struct Stage {
    paint: Pass,
    waves: Pass,
    camera: Pass,
    coast: Option<wgpu::TextureView>,
    bg: wgpu::TextureView,
    cycle: [wgpu::TextureView; 4],
    pub cel: wgpu::TextureView,
    /// the note's cel, laid over the card (which lies over the sea's cel)
    pub note: wgpu::TextureView,
    pub painter: Painter,
    /// what is painted, in bands: the background's, then each of the waves' four sheets'
    painted: usize,
    size: [u32; 2],
}

/// The uniform for a view, with the film's numbers, the card, the iris, the close view and the camera's truck.
#[allow(clippy::too_many_arguments)] // each argument is one named vec4 of the uniform
pub fn uniform(
    view: &View,
    coast: [f32; 4],
    film: [f32; 4],
    card: [f32; 4],
    card2: [f32; 4],
    iris: [f32; 4],
    close: [f32; 4],
    lens: [f32; 4],
) -> [f32; FLOATS] {
    let mut u = [0.0f32; FLOATS];
    u[..20].copy_from_slice(&view.uniform());
    u[20..24].copy_from_slice(&coast);
    u[24..28].copy_from_slice(&film);
    u[28..32].copy_from_slice(&card);
    u[32..36].copy_from_slice(&card2);
    u[36..40].copy_from_slice(&iris);
    u[40..44].copy_from_slice(&close);
    u[44..48].copy_from_slice(&lens);
    u
}

impl Stage {
    pub fn new(gpu: &Gpu, size: [u32; 2]) -> Stage {
        let camera = Pass::new(
            gpu,
            "bottle-camera",
            include_str!("camera.wgsl"),
            7,
            gpu.format,
        );
        let mut s = Stage {
            paint: Pass::new(gpu, "bottle-paint", include_str!("paint.wgsl"), 1, STILL),
            waves: Pass::new(gpu, "bottle-waves", include_str!("waves.wgsl"), 1, STILL),
            camera,
            coast: None,
            bg: pass::target(gpu, "bottle-bg", size, STILL),
            cycle: std::array::from_fn(|_| pass::target(gpu, "bottle-waves", size, STILL)),
            cel: pass::target(gpu, "bottle-cel", size, gpu.format),
            note: pass::target(gpu, "bottle-note", size, gpu.format),
            painter: Painter::new(gpu),
            painted: 0,
            size,
        };
        s.bind(gpu);
        s
    }

    pub fn resize(&mut self, gpu: &Gpu, size: [u32; 2]) {
        self.size = size;
        self.bg = pass::target(gpu, "bottle-bg", size, STILL);
        self.cycle = std::array::from_fn(|_| pass::target(gpu, "bottle-waves", size, STILL));
        self.cel = pass::target(gpu, "bottle-cel", size, gpu.format);
        self.note = pass::target(gpu, "bottle-note", size, gpu.format);
        self.painted = 0;
        self.bind(gpu);
    }

    /// The coast's cut as a picture (R the fine distance, G the coarse, as geo.png has them).
    /// The coast for the shaders, from `coast_pixels` (worked out off the frame, with the sea).
    pub fn set_coast(&mut self, gpu: &Gpu, px: &[u8], size: [usize; 2]) {
        let ext = wgpu::Extent3d {
            width: size[0] as u32,
            height: size[1] as u32,
            depth_or_array_layers: 1,
        };
        let tex = gpu.texture(&wgpu::TextureDescriptor {
            label: Some("bottle-coast"),
            size: ext,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: STILL,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        gpu.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &tex,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            px,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(size[0] as u32 * 4),
                rows_per_image: Some(size[1] as u32),
            },
            ext,
        );
        self.coast = Some(tex.create_view(&Default::default()));
        self.painted = 0;
        self.bind(gpu);
    }

    fn bind(&mut self, gpu: &Gpu) {
        if let Some(c) = self.coast.as_ref() {
            self.paint.bind(gpu, &[c]);
            self.waves.bind(gpu, &[c]);
        }
        let views = [
            &self.bg,
            &self.cycle[0],
            &self.cycle[1],
            &self.cycle[2],
            &self.cycle[3],
            &self.cel,
            &self.note,
        ];
        self.camera.bind(gpu, &views);
    }

    /// Whether the shaders are made (polls all three).
    pub fn ready(&mut self) -> bool {
        self.paint.ready() & self.waves.ready() & self.camera.ready()
    }

    pub fn painted(&self) -> bool {
        self.painted >= 5 * BANDS
    }

    /// Paints one more of the held pictures (the background, then the waves' sheets): true once all are.
    pub fn paint_one(&mut self, gpu: &Gpu, u: &[f32; FLOATS]) -> bool {
        if self.painted() {
            return true;
        }
        if self.coast.is_none() || !self.ready() {
            return false;
        }
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        let mut u = *u;
        let (picture, k) = (self.painted / BANDS, (self.painted % BANDS) as u32);
        let rows = self.size[1].div_ceil(BANDS as u32);
        let band = Some((self.size, [k * rows, rows]));
        if picture == 0 {
            self.paint.render_band(gpu, &mut enc, &self.bg, &u, band);
        } else {
            let sheet = picture - 1;
            u[26] = sheet as f32;
            self.waves
                .render_band(gpu, &mut enc, &self.cycle[sheet], &u, band);
        }
        gpu.queue.submit([enc.finish()]);
        self.painted += 1;
        self.painted()
    }

    /// Inks the sea's cel (`note` false) or the note's with what the painter holds (cleared first).
    pub fn ink(&mut self, gpu: &Gpu, enc: &mut wgpu::CommandEncoder, note: bool) {
        let cel = if note { &self.note } else { &self.cel };
        self.painter
            .render(gpu, enc, cel, self.size, Some([0.0, 0.0, 0.0, 0.0]));
    }

    /// Shoots a frame into `target`.
    pub fn shoot(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        u: &[f32; FLOATS],
    ) {
        self.camera.render(gpu, enc, target, u);
    }
}

/// The coast's distances (eighths of a geo.png pixel, land positive) as geo.png's own encoding, RGBA: fine in red,
/// coarse in green.
pub fn coast_pixels(d: &[i16]) -> Vec<u8> {
    let mut px = Vec::with_capacity(d.len() * 4);
    for &v in d {
        let d = v as f32 / 8.0;
        px.push((128.0 + d * 8.0).round().clamp(0.0, 255.0) as u8);
        px.push((128.0 + d * 0.5).round().clamp(0.0, 255.0) as u8);
        px.push(0);
        px.push(255);
    }
    px
}
