//! The camera and the projector. A drawing is inked onto a sheet (`Layer`: the pen's lines, white on
//! black as ink density) only when a new drawing is made; the projector shows the film sixteen frames a
//! second, each drawing on two of them ("on twos"), through `film.wgsl`'s negative print, grain, weave and
//! flicker. Between film frames the screen holds the frame, as a projector's gate does.

use crate::evening::{hash, Rng};
use crate::trace::Tracer;
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::Gpu;

/// Film frames a second, and frames a drawing (SOURCES.md: 700 drawings, each shot twice, about 1 min 20 s).
pub const FPS: f64 = 16.0;
pub const TWOS: u64 = 2;
/// The pen's half-width (points): one weight for everything, near or far.
const PEN: f32 = 0.62;

pub struct Film {
    sheet: Layer,
    print: Backdrop,
    painter: Painter,
    size: [u32; 2],
    /// The gate's weave: where the frame sits (px), drifting frame to frame.
    weave: [f64; 2],
    frame: u64,
    rng: Rng,
    scratch: Option<(f64, u64, f64)>,
}

impl Film {
    pub fn new(gpu: &Gpu, size: [u32; 2]) -> Film {
        let sheet = Layer::new(gpu, size);
        let print = Backdrop::textured(
            gpu,
            "mayflies print",
            include_str!("film.wgsl"),
            &sheet.view,
        );
        Film {
            sheet,
            print,
            painter: Painter::new(gpu),
            size,
            weave: [0.0; 2],
            frame: u64::MAX,
            rng: Rng::new(16),
            scratch: None,
        }
    }

    pub fn resize(&mut self, gpu: &Gpu, size: [u32; 2]) {
        if size != self.size {
            *self = Film::new(gpu, size);
        }
    }

    /// Inks a drawing onto a fresh sheet.
    pub fn ink(&mut self, gpu: &Gpu, enc: &mut wgpu::CommandEncoder, t: &Tracer, ppp: f64) {
        let ppp = ppp as f32;
        let r = PEN * ppp;
        let mut from = 0usize;
        for &end in &t.ends {
            let end = end as usize;
            for k in from + 1..end {
                let a = t.pts[k - 1];
                let b = t.pts[k];
                self.painter.line(
                    [a[0] * ppp, a[1] * ppp],
                    [b[0] * ppp, b[1] * ppp],
                    r,
                    0.9,
                    [1.0, 1.0, 1.0, 1.0],
                );
            }
            from = end;
        }
        self.painter.render(
            gpu,
            enc,
            &self.sheet.view,
            self.size,
            Some([0.0, 0.0, 0.0, 1.0]),
        );
    }

    /// The film frame at time t: the weave, the flicker, the dust and scratches move on once a frame.
    fn advance(&mut self, t: f64, still: bool) {
        let frame = (t.max(0.0) * FPS) as u64;
        if frame == self.frame {
            return;
        }
        self.frame = frame;
        let w = if still { 0.0 } else { 1.0 };
        // the weave wanders and is pulled back (the gate's pressure plate), more up and down than across
        self.weave[0] = (self.weave[0] * 0.6 + self.rng.gauss() * 0.7) * w;
        self.weave[1] = (self.weave[1] * 0.75 + self.rng.gauss() * 1.4) * w;
        match self.scratch {
            Some((_, until, _)) if frame > until => self.scratch = None,
            None if self.rng.f() < 0.012 && !still => {
                let len = 8 + (self.rng.f() * 30.0) as u64;
                self.scratch = Some((
                    self.rng.range(0.15, 0.85),
                    frame + len,
                    self.rng.range(0.12, 0.35),
                ));
            }
            _ => {}
        }
    }

    pub fn project(
        &mut self,
        gpu: &Gpu,
        enc: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        (t, sheet): (f64, u64),
        ppp: f64,
        still: bool,
    ) {
        self.advance(t, still);
        let f = self.frame;
        // the lamp and the exposure differ frame to frame
        let flicker = if still {
            1.0
        } else {
            0.93 + 0.1 * hash(f, 1) - 0.04 * hash(f / 3, 2)
        };
        let (sx, ss) = match self.scratch {
            // the scratch wanders across the gate a little frame to frame, as the film rides in it
            Some((x, _, s)) => (
                x as f32 + (hash(f, 3) as f32 - 0.5) * 0.006 + 0.01 * (f as f32 * 0.21).sin(),
                s as f32 * 0.7,
            ),
            None => (-1.0, 0.0),
        };
        let p = BackdropParams {
            time: t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                (self.weave[0] * ppp / 3.0) as f32,
                (self.weave[1] * ppp / 3.0) as f32,
                flicker as f32,
                (f % 997) as f32,
                (sheet % 991) as f32,
                sx,
                ss,
                ppp as f32,
            ],
        };
        self.print.render(gpu, enc, target, self.size, &p);
    }
}
