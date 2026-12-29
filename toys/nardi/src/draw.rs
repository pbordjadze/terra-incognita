//! Painting a frame: the box from its sheet (painted once), then everything that moves painted over it
//! stroke by stroke, then the oilcloth and the lamp (`cloth.wgsl`). A frame where nothing moved is not
//! painted again.

use crate::art::{self, Canvas};
use crate::feast;
use crate::game::{index, OFF};
use crate::{Nardi, Show};
use toy_kit::backdrop::BackdropParams;
use toy_kit::Ctx;

impl Nardi {
    pub(crate) fn paint(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let px = self.ppp as f32;
        let gpu = ctx.gpu.clone();
        if self.boxed_dirty {
            let mut cv = Canvas {
                out: &mut self.brush.strokes,
                t: self.table,
                ppp: self.ppp,
                fold: 0.0,
            };
            art::paint_box(&mut cv);
            feast::paint_feast(&mut cv);
            let mut enc = gpu.device.create_command_encoder(&Default::default());
            self.brush
                .render(&gpu, &mut enc, &self.boxed.view, size, px, true);
            gpu.queue.submit([enc.finish()]);
            self.boxed_dirty = false;
            self.dirty = true;
        }
        if self.dirty || self.fold > 0.0 {
            let mut enc = gpu.device.create_command_encoder(&Default::default());
            self.frame.clear(&mut enc);
            if self.fold <= 0.0 {
                self.boxed.composite(&mut enc, &self.frame.view);
            } else {
                let mut cv = Canvas {
                    out: &mut self.brush.strokes,
                    t: self.table,
                    ppp: self.ppp,
                    fold: self.fold,
                };
                art::paint_box(&mut cv);
                feast::paint_feast(&mut cv);
            }
            self.paint_moving();
            self.brush
                .render(&gpu, &mut enc, &self.frame.view, size, px, false);
            gpu.queue.submit([enc.finish()]);
            self.dirty = false;
        }
        let lamp = self.lamp_uv();
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                self.ppp as f32,
                (self.t % 1000.0) as f32,
                1.0,
                if self.still { 1.0 } else { 0.0 },
                lamp[0] as f32,
                lamp[1] as f32,
                1.0,
                (self.glow[0] - self.glow[1]).abs() as f32,
            ],
        };
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        self.cloth.render(&gpu, &mut enc, target, size, &params);
        gpu.queue.submit([enc.finish()]);
    }

    /// Everything that moves, over the box.
    fn paint_moving(&mut self) {
        let t = self.table;
        let v = self.game.rules.variant;
        // where the flights are now
        let flying: Vec<([f64; 2], u8, f64)> = (0..self.flights.len())
            .map(|k| {
                let f = self.flights[k];
                let to = self.landing(k);
                let u = ((self.t - f.t0) / f.dur.max(1e-3)).clamp(0.0, 1.0);
                let e = u * u * (3.0 - 2.0 * u);
                let at = [
                    f.from[0] + (to[0] - f.from[0]) * e,
                    f.from[1] + (to[1] - f.from[1]) * e,
                ];
                let lift = if f.hop {
                    (u * std::f64::consts::PI).sin()
                } else {
                    0.3
                };
                (at, f.id, lift)
            })
            .collect();
        let marks = self.marks();
        let horn_sides: Vec<u8> = self.horn_sides().collect();
        let ending = self.ending_count();
        let mut cv = Canvas {
            out: &mut self.brush.strokes,
            t,
            ppp: self.ppp,
            fold: self.fold,
        };
        for i in 0..24usize {
            let n = self.men.pts[i].len();
            for (k, &id) in self.men.pts[i].iter().enumerate() {
                art::paint_checker(&mut cv, t.on_point(i, k, n), id, 0.0);
            }
        }
        for s in 0..2u8 {
            for (k, &id) in self.men.bar[s as usize].iter().enumerate() {
                art::paint_checker(&mut cv, t.on_bar(s, k), id, 0.0);
            }
            for (k, &id) in self.men.off[s as usize].iter().enumerate() {
                art::paint_checker(&mut cv, t.on_off(s, k), id, 0.0);
            }
            art::paint_tally(&mut cv, s, self.points[s as usize]);
        }
        for side in horn_sides {
            feast::paint_horns(&mut cv, side, self.strength.index() as usize + 1);
        }

        for (k, (at, dir, slot)) in marks.iter().enumerate() {
            art::paint_mark(&mut cv, *at, *dir, 0.95, 9000 + k as u32 * 3);
            art::paint_slot(&mut cv, *slot, 9500 + k as u32 * 5);
        }
        let size = t.cw * 0.9;
        // (the dice are taken up when a game is won: its tray is the winner's tab)
        let dice: &[crate::dice::Die] = if ending.is_some() || matches!(self.show, Show::End { .. })
        {
            &[]
        } else {
            &self.dice
        };
        for (k, d) in dice.iter().enumerate() {
            art::paint_die(&mut cv, d, size, 6000 + k as u32 * 37 + d.face as u32 * 3);
        }
        // the count is chalked over everything in the winner's tray, its dice too
        if let Some((winner, points, u)) = ending {
            art::paint_count(&mut cv, winner, points, u);
        }
        if let Some(c) = self.chosen {
            art::paint_checker(&mut cv, c.at, c.id, 0.6);
        }
        for (at, id, lift) in flying {
            art::paint_checker(&mut cv, at, id, lift);
        }
        if let Some(h) = self.held {
            art::paint_checker(&mut cv, h.at, h.id, 1.0);
        }
        if self.fold > 0.5 {
            art::paint_lid(&mut cv);
        }
        let _ = v;
    }

    /// Where the lamp hangs, on the screen (0 to 1): over the field and end of the side whose turn it is
    /// (or who has won), as `glow` leans; between them while it swings.
    fn lamp_uv(&self) -> [f64; 2] {
        let t = &self.table;
        let c = t.centre();
        let reach = (t.frame[3] - t.frame[1]) * 0.3;
        let lean = self.glow[0] - self.glow[1];
        let s = t.to_screen([c[0], c[1] + lean * reach]);
        [s[0] / t.screen[0].max(1.0), s[1] / t.screen[1].max(1.0)]
    }

    /// The game just won, while its count is being chalked: the winner, its points and how far along.
    fn ending_count(&self) -> Option<(u8, u8, f64)> {
        let Show::End { at, shut: false } = self.show else {
            return None;
        };
        let crate::game::Phase::Over { winner, points } = self.game.phase else {
            return None;
        };
        Some((winner, points, ((self.t - at) / 0.9).clamp(0.0, 1.0)))
    }

    /// The marks where the lifted checker may go: each point's foot and its direction into the box.
    fn marks(&self) -> Vec<([f64; 2], f64, [f64; 2])> {
        if !matches!(self.show, Show::Play { .. }) {
            return Vec::new();
        }
        let from = match (self.held, self.chosen) {
            (Some(h), _) => h.from,
            (_, Some(c)) => c.from,
            _ => return Vec::new(),
        };
        let v = self.game.rules.variant;
        let side = self.game.side;
        let mut out = Vec::new();
        for s in self.game.legal().into_iter().filter(|s| s.from == from) {
            let slot = self.slot(side, s.to, 0);
            let m = if s.to == OFF {
                let (c, _) = self.table.off_area(side);
                (c, if side == 0 { -1.0 } else { 1.0 }, slot)
            } else {
                let i = index(v, side, s.to);
                let (b, dir) = self.table.base(i);
                (b, dir, slot)
            };
            if !out.contains(&m) {
                out.push(m);
            }
        }
        out
    }
}
