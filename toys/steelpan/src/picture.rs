//! The picture's marks for each drawing: the paint, a struck dent's shimmer, the round's drops and the rim's
//! score, the toy's own player's sticks, the iron's glint (lib.rs lays the steel under them and photographs it).

use crate::{pan, Steelpan, Stick};
use toy_kit::Ctx;

impl Steelpan {
    /// Every mark of this drawing into the sheet: the steel, the paint, the drops, the rim's score, the sticks.
    pub(crate) fn draw_sheet(&mut self, ctx: &mut Ctx, d: i64) {
        let pl = self.place();
        let px = |f: [f64; 2]| -> [f32; 2] {
            [
                (pl.centre[0] + f[0] * pl.r) as f32,
                (pl.centre[1] + f[1] * pl.r) as f32,
            ]
        };
        let t = self.t;
        let seed = if self.still { 3 } else { d as u64 };
        self.coat
            .draw(&mut self.painter, t, seed, &px, pl.r, &self.notes);
        // a dent just struck shimmers: its steel catching the bulb as it moves
        for (i, n) in self.notes.iter().enumerate() {
            let age = t - self.rang[i];
            if (0.0..0.35).contains(&age) {
                let k = (1.0 - age / 0.35) as f32;
                self.painter.glow_ring(
                    px(n.at),
                    (n.wide * pl.r * 0.7) as f32,
                    (n.wide * pl.r * 0.25) as f32,
                    (n.wide * pl.r * 0.2) as f32,
                    [1.0, 0.95, 0.85, 0.35 * k],
                );
            }
        }
        self.draw_round(&px, pl.r);
        self.draw_sticks(&px, pl.r);
        // the iron's ring, seen as a glint
        let ia = t - self.iron_struck;
        if (0.0..0.3).contains(&ia) {
            let k = (1.0 - ia / 0.3) as f32;
            self.painter.glow_ring(
                [pl.iron[0] as f32, pl.iron[1] as f32],
                (pl.iron_r * 0.9) as f32,
                (pl.iron_r * 0.08) as f32,
                4.0,
                [1.0, 0.85, 0.6, 0.5 * k],
            );
        }
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.steel.composite(&mut enc, &self.sheet.view);
        self.painter
            .render(&ctx.gpu, &mut enc, &self.sheet.view, self.sheet.size, None);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    /// The round: each note's drop falling onto its dent, and the rim's stripes, one for each note struck.
    fn draw_round(&mut self, px: &dyn Fn([f64; 2]) -> [f32; 2], scale: f64) {
        let t = self.t;
        let total = self.band.cues.len().max(1) as f64;
        for c in &self.band.cues {
            let Some(d) = self.pitches.iter().position(|&m| m == c.midi) else {
                continue;
            };
            let n = self.notes[d];
            let col = pan::colour(c.midi);
            let ahead = c.t - t;
            if !c.hit && !c.missed && (-0.05..1.1).contains(&ahead) {
                // falling: seen from above, a drop's shadow closing on the dent as it comes down
                let u = (ahead / 1.1).clamp(0.0, 1.0);
                let r = n.wide * (0.35 + 1.5 * u) * scale;
                let a = (0.25 + 0.7 * (1.0 - u)) as f32;
                self.painter.ring(
                    px(n.at),
                    r as f32,
                    (2.0 + 3.0 * (1.0 - u)) as f32 * (scale / 400.0) as f32 * 2.0,
                    1.5,
                    [col[0], col[1], col[2], a],
                );
                let drop = n.wide * (0.12 + 0.12 * (1.0 - u)) * scale;
                self.painter
                    .disc(px(n.at), drop as f32, 2.0, [col[0], col[1], col[2], a]);
            }
            if c.hit {
                // its stripe round the rim
                let a0 =
                    -std::f64::consts::FRAC_PI_2 + std::f64::consts::TAU * (c.rim - 0.5 / total);
                let a1 = a0 + std::f64::consts::TAU / total * 0.92;
                for k in 0..3 {
                    let b0 = a0 + (a1 - a0) * k as f64 / 3.0;
                    let b1 = a0 + (a1 - a0) * (k + 1) as f64 / 3.0;
                    let p0 = px([1.03 * b0.cos(), 1.03 * b0.sin()]);
                    let p1 = px([1.03 * b1.cos(), 1.03 * b1.sin()]);
                    self.painter.line(
                        p0,
                        p1,
                        (0.022 * scale) as f32,
                        1.2,
                        [col[0], col[1], col[2], 0.95],
                    );
                }
            }
        }
    }

    /// The toy's own player's two sticks, while it plays.
    fn draw_sticks(&mut self, px: &dyn Fn([f64; 2]) -> [f32; 2], scale: f64) {
        let t = self.t;
        let shown = if self.band.auto_playing(t) {
            1.0
        } else {
            (1.0 - (t - self.band.touched) / 0.4).clamp(0.0, 1.0) * 0.0
        };
        if shown <= 0.0 {
            return;
        }
        for (h, s) in self.sticks.iter().enumerate() {
            let tip = stick_at(s, t);
            let lift = stick_lift(s, t);
            let side = if h == 0 { -1.0 } else { 1.0 };
            // the handle toward the player, a little to its hand's side; higher, nearer the lens and bigger
            let grow = 1.0 + 0.18 * lift;
            let handle = [tip[0] + side * 0.32, tip[1] + 0.5];
            let off = [0.06 * lift + 0.01, 0.08 * lift + 0.012];
            let sh = |p: [f64; 2]| [p[0] + off[0], p[1] + off[1]];
            let a = shown as f32;
            self.painter.line(
                px(sh(tip)),
                px(sh(handle)),
                (0.014 * scale) as f32,
                4.0,
                [0.0, 0.0, 0.0, 0.35 * a],
            );
            self.painter.disc(
                px(sh(tip)),
                (0.045 * scale) as f32,
                5.0,
                [0.0, 0.0, 0.0, 0.3 * a],
            );
            self.painter.line(
                px(tip),
                px(handle),
                (0.014 * scale * grow) as f32,
                1.2,
                [0.72, 0.55, 0.34, a],
            );
            self.painter.disc(
                px(tip),
                (0.043 * scale * grow) as f32,
                1.4,
                [0.55, 0.08, 0.06, a],
            );
            self.painter.disc(
                px([tip[0] - 0.012, tip[1] - 0.014]),
                (0.015 * scale * grow) as f32,
                2.0,
                [0.9, 0.5, 0.45, 0.6 * a],
            );
        }
    }
}

/// Where a stick's tip is at `t` (face).
pub(crate) fn stick_at(s: &Stick, t: f64) -> [f64; 2] {
    let span = (s.to_t - s.from_t).max(1e-3);
    let u = ((t - s.from_t) / span).clamp(0.0, 1.0);
    let u = u * u * (3.0 - 2.0 * u);
    [
        s.from[0] + (s.to[0] - s.from[0]) * u,
        s.from[1] + (s.to[1] - s.from[1]) * u,
    ]
}

/// How high a stick is (0 on the steel .. 1 raised).
pub(crate) fn stick_lift(s: &Stick, t: f64) -> f64 {
    let before = s.to_t - t;
    if before >= 0.0 {
        (before / 0.14).clamp(0.0, 1.0)
    } else {
        ((-before) / 0.18).clamp(0.0, 1.0)
    }
}
