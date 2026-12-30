//! The snow remembers: a map of the set's floor seen from above (`SPAN` metres square), where each hoof and
//! paw presses the cotton wool down. The herd's ring is trodden from the start; every wolf's lope leaves a
//! line of prints round it, every charge a furrow out and back, so a round's story is written on the floor.
//! Fresh snow drifts over it all a little each round. The set's shader reads it (`set.wgsl`).

use crate::herd::{ox_at, World, N};
use crate::wolves::{shown, PACK};
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::Gpu;

/// Metres across the map, and its texels.
pub const SPAN: f64 = 24.0;
const SIDE: u32 = 512;
/// The most prints kept for the next draw.
const MOST: usize = 512;

#[derive(Clone, Copy)]
enum Mark {
    /// A print at (x, z), this wide (m), this deep (0 .. 1).
    Print([f64; 2], f64, f32),
    /// Fresh snow over everything, this much.
    Drift(f32),
}

pub struct Tracks {
    pub map: Layer,
    painter: Painter,
    pending: Vec<Mark>,
    /// Where each wolf and ox last left a print, and which foot is next.
    wolf_last: [[f64; 2]; PACK],
    ox_last: [[f64; 2]; N],
    foot: u32,
    fresh: bool,
}

impl Tracks {
    pub fn new(gpu: &Gpu) -> Tracks {
        Tracks {
            map: Layer::new(gpu, [SIDE, SIDE]),
            painter: Painter::new(gpu),
            pending: Vec::with_capacity(MOST),
            wolf_last: [[0.0; 2]; PACK],
            ox_last: [[0.0; 2]; N],
            foot: 0,
            fresh: true,
        }
    }

    fn mark(&mut self, m: Mark) {
        if self.pending.len() < MOST {
            self.pending.push(m);
        }
    }

    /// The herd's ring trodden down where it has stood all morning, and the calves' place inside.
    fn trodden(&mut self, w: &World) {
        for k in 0..N {
            let at = ox_at(k, &w.oxen[k]);
            self.mark(Mark::Print(at, 1.5, 0.85));
            self.ox_last[k] = at;
        }
        self.mark(Mark::Print([0.0, 0.0], 2.6, 0.6));
        for i in 0..PACK {
            self.wolf_last[i] = w.pack.w[i].at;
        }
    }

    /// The prints this step made (from the world as it is shown).
    pub fn step(&mut self, w: &World) {
        if self.fresh {
            self.fresh = false;
            self.trodden(w);
        }
        for i in 0..PACK {
            let f = &w.pack.w[i];
            if !shown(f) {
                self.wolf_last[i] = f.at;
                continue;
            }
            let d = crate::herd::dist(f.at, self.wolf_last[i]);
            if d > 3.0 {
                self.wolf_last[i] = f.at;
            } else if d > 0.55 {
                self.foot = self.foot.wrapping_add(1);
                let side = if self.foot.is_multiple_of(2) {
                    0.09
                } else {
                    -0.09
                };
                let n = [-(f.head.sin()), f.head.cos()];
                self.mark(Mark::Print(
                    [f.at[0] + n[0] * side, f.at[1] + n[1] * side],
                    0.16,
                    0.55,
                ));
                self.wolf_last[i] = f.at;
            }
        }
        for k in 0..N {
            let at = ox_at(k, &w.oxen[k]);
            let d = crate::herd::dist(at, self.ox_last[k]);
            if d > 0.3 {
                let deep = if w.oxen[k].home() { 0.35 } else { 0.8 };
                self.mark(Mark::Print(at, 0.55, deep));
                self.ox_last[k] = at;
            }
        }
    }

    /// A new round: fresh snow has fallen over the old tracks.
    pub fn snowfall(&mut self) {
        self.mark(Mark::Drift(0.45));
        self.fresh = true;
    }

    /// Presses the step's prints into the map.
    pub fn draw(&mut self, gpu: &Gpu, enc: &mut wgpu::CommandEncoder) {
        if self.pending.is_empty() {
            return;
        }
        let px = SIDE as f64 / SPAN;
        let to = |p: [f64; 2]| {
            [
                ((p[0] / SPAN + 0.5) * SIDE as f64) as f32,
                ((p[1] / SPAN + 0.5) * SIDE as f64) as f32,
            ]
        };
        for m in self.pending.drain(..) {
            match m {
                Mark::Print(at, wide, deep) => {
                    let r = (wide * 0.5 * px) as f32;
                    self.painter
                        .disc(to(at), r, r * 0.5 + 0.8, [deep, 0.0, 0.0, deep]);
                }
                Mark::Drift(a) => {
                    let c = SIDE as f32 * 0.5;
                    self.painter.disc([c, c], c * 1.5, 1.0, [0.0, 0.0, 0.0, a]);
                }
            }
        }
        self.painter
            .render(gpu, enc, &self.map.view, [SIDE, SIDE], None);
    }
}
