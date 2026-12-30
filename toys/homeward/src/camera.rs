//! The table and the camera above it. Each frame is set up by hand and photographed: the salt pan laid down
//! (salt.wgsl) and the objects placed on it (stage.rs, into the painter), both into `sheet`, which is the
//! frame as exposed; between frames the projector shows that frame (camera.wgsl), held in its gate, with
//! its grain, its weave and its exposure. The sheet is half the screen's size: the film is softer than the
//! glass.

use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::Gpu;

/// Frames a second: amateur film's silent speed, every frame its own setting-up.
pub const FRAMES_HZ: f64 = 18.0;
/// Frames each setting-up is photographed for: on twos, as hand animation mostly was.
pub const ON_TWOS: i64 = 2;
/// The sheet against the screen.
pub const SHEET: f64 = 0.5;

/// One frame's photography.
#[derive(Clone, Copy)]
pub struct Exposure {
    pub exposure: f32,
    pub weave: [f32; 2],
    pub seed: f32,
    pub dust: f32,
}

pub struct Camera {
    pub sheet: Layer,
    salt: Backdrop,
    pub painter: Painter,
    print: Backdrop,
    /// The sheet's size and the screen's, pixels.
    pub size: [u32; 2],
    pub screen: [u32; 2],
    /// The setup last photographed, and the projector frame last exposed.
    pub shot: Option<i64>,
    pub exposed: Option<i64>,
    pub exposure: Exposure,
}

impl Camera {
    pub fn new(gpu: &Gpu, screen: [u32; 2]) -> Camera {
        let size = [
            ((screen[0] as f64 * SHEET).round() as u32).max(1),
            ((screen[1] as f64 * SHEET).round() as u32).max(1),
        ];
        let sheet = Layer::new(gpu, size);
        let print = Backdrop::textured(
            gpu,
            "homeward-print",
            include_str!("camera.wgsl"),
            &sheet.view,
        );
        Camera {
            sheet,
            salt: Backdrop::new(gpu, "homeward-salt", include_str!("salt.wgsl")),
            painter: Painter::new(gpu),
            print,
            size,
            screen,
            shot: None,
            exposed: None,
            exposure: Exposure {
                exposure: 1.0,
                weave: [0.0, 0.0],
                seed: 0.0,
                dust: 0.0,
            },
        }
    }

    pub fn ready(&mut self) -> bool {
        self.salt.ready() & self.print.ready()
    }

    /// Photographs the frame: the salt laid under the camera at `salt` (its camera and sun), then what the
    /// painter holds over it.
    pub fn shoot(&mut self, gpu: &Gpu, salt: &BackdropParams) {
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        self.salt
            .render(gpu, &mut enc, &self.sheet.view, self.size, salt);
        self.painter
            .render(gpu, &mut enc, &self.sheet.view, self.size, None);
        gpu.queue.submit([enc.finish()]);
    }

    /// Shows the frame in the gate.
    pub fn project(&mut self, gpu: &Gpu, target: &wgpu::TextureView, ppp: f32, still: bool) {
        let f = &self.exposure;
        let params = BackdropParams {
            time: 0.0,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                f.exposure,
                f.weave[0],
                f.weave[1],
                f.seed,
                ppp,
                if still { 1.0 } else { 0.0 },
                f.dust,
                0.0,
            ],
        };
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        self.print
            .render(gpu, &mut enc, target, self.screen, &params);
        gpu.queue.submit([enc.finish()]);
    }
}
