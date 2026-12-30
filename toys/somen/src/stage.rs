//! The rostrum: the background painted once (`bg.wgsl`) and set behind the cels' plane, out of the lens's
//! focus as Masaoka's grounds are, the farther the softer (`soften.wgsl`), each drawing's cels laid over a copy of it, the
//! whole photographed (`camera.wgsl`) at the drawing's rate, and the last frame shown every frame. Worked at
//! a phone's half resolution or less (a 1940s 35 mm print is soft), so the photography stays cheap.

use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::paint::Painter;
use toy_kit::Gpu;

/// Pixels a point the cels and the photography are worked at, at most.
pub const WORK_PPP: f64 = 1.5;

const BLIT: &str = "fn backdrop(px: vec2<f32>, world: vec2<f32>) -> vec4<f32> { return textureSample(tex, samp, px / u.size); }";

pub struct Stage {
    pub size: [u32; 2],
    /// Pixels a point here.
    pub k: f64,
    bg: wgpu::Texture,
    bg_view: wgpu::TextureView,
    raw_view: wgpu::TextureView,
    soften: Backdrop,
    scene: wgpu::Texture,
    shot_view: wgpu::TextureView,
    scene_view: wgpu::TextureView,
    paint_bg: Backdrop,
    camera: Backdrop,
    blit: Backdrop,
    pub painter: Painter,
    painted: bool,
}

fn texture(gpu: &Gpu, label: &str, size: [u32; 2]) -> wgpu::Texture {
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
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT
            | wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_SRC
            | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    })
}

impl Stage {
    /// For a target of `px` pixels at `ppp` pixels a point.
    pub fn new(gpu: &Gpu, px: [u32; 2], ppp: f64) -> Stage {
        let ppp = if ppp.is_finite() && ppp > 0.0 {
            ppp
        } else {
            1.0
        };
        let k = ppp.min(WORK_PPP);
        let f = k / ppp;
        let size = [
            ((px[0].max(1) as f64 * f).round() as u32).clamp(1, 4096),
            ((px[1].max(1) as f64 * f).round() as u32).clamp(1, 4096),
        ];
        let raw = texture(gpu, "somen-bg-raw", size);
        let raw_view = raw.create_view(&Default::default());
        let bg = texture(gpu, "somen-bg", size);
        let scene = texture(gpu, "somen-scene", size);
        let shot = texture(gpu, "somen-shot", size);
        let bg_view = bg.create_view(&Default::default());
        let scene_view = scene.create_view(&Default::default());
        let shot_view = shot.create_view(&Default::default());
        Stage {
            size,
            k,
            paint_bg: Backdrop::new(gpu, "somen-paint", include_str!("bg.wgsl")),
            soften: Backdrop::textured(gpu, "somen-soften", include_str!("soften.wgsl"), &raw_view),
            camera: Backdrop::textured(
                gpu,
                "somen-camera",
                include_str!("camera.wgsl"),
                &scene_view,
            ),
            blit: Backdrop::textured(gpu, "somen-blit", BLIT, &shot_view),
            painter: Painter::with_format(gpu, gpu.format),
            bg,
            bg_view,
            raw_view,
            scene,
            scene_view,
            shot_view,
            painted: false,
        }
    }

    pub fn ready(&mut self) -> bool {
        self.paint_bg.ready() && self.soften.ready() && self.camera.ready() && self.blit.ready()
    }

    /// Lays a new drawing: the background (painted the first time), the cels the painter holds, then
    /// photographs it. `stage` is the stage's left and width in points; `film` the drawing's number, the
    /// gate's weave (px) and the exposure.
    pub fn shoot(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        stage: (f64, f64),
        film: [f32; 4],
    ) {
        if !self.painted {
            let p = BackdropParams {
                time: 0.0,
                scale: 1.0,
                center: [0.0, 0.0],
                p: [
                    (stage.0 * self.k) as f32,
                    (stage.1 * self.k) as f32,
                    self.size[1] as f32,
                    0.0,
                    0.0,
                    0.0,
                    0.0,
                    0.0,
                ],
            };
            self.paint_bg
                .render(gpu, enc, &self.raw_view, self.size, &p);
            self.soften.render(gpu, enc, &self.bg_view, self.size, &p);
            self.painted = true;
        }
        let extent = wgpu::Extent3d {
            width: self.size[0],
            height: self.size[1],
            depth_or_array_layers: 1,
        };
        enc.copy_texture_to_texture(self.bg.as_image_copy(), self.scene.as_image_copy(), extent);
        self.painter
            .render(gpu, enc, &self.scene_view, self.size, None);
        let p = BackdropParams {
            time: 0.0,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [film[0], film[1], film[2], film[3], 0.07, 0.012, 0.0, 0.0],
        };
        self.camera.render(gpu, enc, &self.shot_view, self.size, &p);
    }

    /// Shows the last photographed frame into the target.
    pub fn show(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        size: [u32; 2],
    ) {
        self.blit
            .render(gpu, enc, target, size, &BackdropParams::default());
    }
}
