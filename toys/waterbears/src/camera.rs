//! The animator's table and the rostrum camera. Each drawing is made on a fresh sheet of paper (the pen,
//! ink.rs, into `sheet`), sixteen a second as Lye drew *Tusalava* ("sixteen drawings to a second"), and the
//! camera photographs it onto one frame; between drawings the screen shows that frame (camera.wgsl), held as
//! a projector holds a frame in its gate.

use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::Gpu;

/// Drawings a second.
pub const DRAWINGS_HZ: f64 = 16.0;
/// The cartoon paper, a warm white.
const PAPER: [f64; 4] = [0.9, 0.885, 0.84, 1.0];

/// One frame's photography: how the crank went for it (exposure), where the film sat in the gate (px),
/// the frame's own seed (its grain, its paper), the fog and the dust.
#[derive(Clone, Copy)]
pub struct Frame {
    pub exposure: f32,
    pub weave: [f32; 2],
    pub seed: f32,
    pub fog: f32,
    pub dust: f32,
}

pub struct Camera {
    pub sheet: Layer,
    pub painter: Painter,
    print: Backdrop,
    pub size: [u32; 2],
    pub drawn: Option<i64>,
    pub frame: Frame,
}

impl Camera {
    pub fn new(gpu: &Gpu, size: [u32; 2]) -> Camera {
        let sheet = Layer::new(gpu, size);
        let print = Backdrop::textured(
            gpu,
            "waterbears-camera",
            include_str!("camera.wgsl"),
            &sheet.view,
        );
        Camera {
            sheet,
            painter: Painter::new(gpu),
            print,
            size,
            drawn: None,
            frame: Frame {
                exposure: 1.0,
                weave: [0.0, 0.0],
                seed: 0.0,
                fog: 0.02,
                dust: 0.0,
            },
        }
    }

    /// Photographs what the pen drew into the painter: the sheet is laid on the table (paper, cleared) and the
    /// marks go onto it.
    pub fn shoot(&mut self, gpu: &Gpu) {
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        self.painter
            .render(gpu, &mut enc, &self.sheet.view, self.size, Some(PAPER));
        gpu.queue.submit([enc.finish()]);
    }

    /// Shows the frame in the gate.
    pub fn project(
        &mut self,
        gpu: &Gpu,
        target: &wgpu::TextureView,
        size: [u32; 2],
        ppp: f32,
        still: bool,
        t: f32,
    ) {
        let f = &self.frame;
        let params = BackdropParams {
            time: t,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                f.exposure,
                f.weave[0],
                f.weave[1],
                f.seed,
                f.fog,
                ppp,
                if still { 1.0 } else { 0.0 },
                f.dust,
            ],
        };
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        self.print.render(gpu, &mut enc, target, size, &params);
        gpu.queue.submit([enc.finish()]);
    }
}
