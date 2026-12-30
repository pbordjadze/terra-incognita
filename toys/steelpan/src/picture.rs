//! The picture's marks for each drawing: the paint, a struck dent's shimmer, the round's drops and the rim's
//! score, the toy's own player's sticks, the iron's glint (lib.rs lays the steel under them and photographs it).

use crate::music::Mode;
use crate::{pan, Steelpan, Stick};
use toy_kit::Ctx;

/// How long a round's drop is seen falling before it lands (s).
const FALL: f64 = 1.2;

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
        // a dent just struck shimmers: its steel, moving, throws the bulb's highlight across it (toward the
        // bulb, up and left), a soft bloom of light on the paint, never a ring
        for (i, n) in self.notes.iter().enumerate() {
            let age = t - self.rang[i];
            let hue = crate::pan::colour(self.pitches[i]);
            if (0.0..0.35).contains(&age) {
                let k = (1.0 - age / 0.35) as f32;
                let sway = (age * 40.0).sin() * 0.12;
                let at = [
                    n.at[0] - n.wide * (0.3 + sway),
                    n.at[1] - n.long * (0.35 - sway),
                ];
                self.painter.disc(
                    px(at),
                    (n.wide * pl.r * 0.28) as f32,
                    (n.wide * pl.r * 0.3) as f32,
                    [
                        0.55 + 0.45 * hue[0],
                        0.55 + 0.45 * hue[1],
                        0.55 + 0.45 * hue[2],
                        0.35 * k,
                    ],
                );
            }
        }
        self.draw_round(&px, pl.r);
        self.draw_sticks(&px, pl.r);
        self.draw_iron_rod(pl.iron, pl.iron_r);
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

    /// The round: each note's drop falling onto its dent, and the rim's score, a daub for each note struck.
    fn draw_round(&mut self, px: &dyn Fn([f64; 2]) -> [f32; 2], scale: f64) {
        let t = self.t;
        // how many of each dent's notes are on the rim so far: each next one sits a little further along
        let mut placed = [0u32; pan::COUNT];
        for k in 0..self.band.cues.len() {
            let c = self.band.cues[k];
            let Some(d) = self.pitches.iter().position(|&m| m == c.midi) else {
                continue;
            };
            let n = self.notes[d];
            let col = pan::colour(c.midi);
            let ahead = c.t - t;
            if !c.hit && !c.missed && (-0.05..FALL).contains(&ahead) {
                self.draw_drop(px, scale, &n, col, ahead);
            }
            if c.hit || c.missed {
                let j = placed[d];
                placed[d] += 1;
                self.draw_score(px, scale, &n, col, c, j);
            }
        }
    }

    /// A drop of the round falling onto its dent `n`, `ahead` seconds before it lands.
    fn draw_drop(
        &mut self,
        px: &dyn Fn([f64; 2]) -> [f32; 2],
        scale: f64,
        n: &pan::Note,
        col: [f32; 3],
        ahead: f64,
    ) {
        // falling: seen from above, a fat drop of wet enamel coming down out of the light onto its
        // dent, a wet streak behind it; under it the dent darkens as its shadow gathers, and in the
        // last moment the dent takes a wet ring of the drop's colour: there, now
        let u = (ahead / FALL).clamp(0.0, 1.0);
        let near = (1.0 - u) as f32;
        let sh = (n.wide * 0.45).max(0.07) * (1.0 + 0.8 * u) * scale;
        self.painter.disc(
            px(n.at),
            sh as f32,
            (sh * 0.5) as f32,
            [0.03, 0.02, 0.02, 0.25 + 0.4 * near],
        );
        if u < 0.35 {
            let k = (1.0 - u / 0.35) as f32;
            self.painter.disc(
                px(n.at),
                ((n.wide * 0.62).max(0.08) * scale) as f32,
                ((n.wide * 0.1).max(0.014) * scale) as f32,
                [col[0], col[1], col[2], 0.55 * k],
            );
        }
        let lift = 1.8 * u * u;
        let at = [n.at[0] + 0.15 * lift, n.at[1] - lift];
        let trail = [at[0] + 0.05 * (0.15 + u), at[1] - 0.12 * (0.15 + u)];
        // one size for every dent's drop (an inner dent's is no smaller), swelling as it nears
        let drop = (0.045 + 0.012 * near as f64) * scale;
        let fa = 0.75 + 0.25 * near;
        let ink = [col[0] * 0.35, col[1] * 0.35, col[2] * 0.35, fa];
        self.painter.line(
            px(trail),
            px(at),
            (drop * 0.9) as f32,
            (drop * 0.5) as f32,
            [col[0], col[1], col[2], 0.35 * fa],
        );
        self.painter.disc(px(at), (drop * 1.15) as f32, 1.5, ink);
        self.painter
            .disc(px(at), drop as f32, 1.5, [col[0], col[1], col[2], fa]);
        // the bulb's glint on the wet drop
        let g = [at[0] - 0.015, at[1] - 0.015];
        self.painter.disc(
            px(g),
            (drop * 0.28) as f32,
            1.5,
            [1.0, 0.98, 0.92, 0.7 * fa],
        );
    }

    /// The score, painted on the rim beside the note's own dent, the `j`th of that dent: a daub of its colour
    /// for a note struck, a grey drip running down the skirt for one let go by.
    fn draw_score(
        &mut self,
        px: &dyn Fn([f64; 2]) -> [f32; 2],
        scale: f64,
        n: &pan::Note,
        col: [f32; 3],
        c: crate::music::Cue,
        j: u32,
    ) {
        let side = if j.is_multiple_of(2) { 1.0 } else { -1.0 };
        let ang = n.at[1].atan2(n.at[0]) + side * 0.075 * f64::from(j.div_ceil(2));
        let at = [1.03 * ang.cos(), 1.03 * ang.sin()];
        let mut r = crate::coat::Rng(0x0DAB ^ (c.rim * 1e6) as u64);
        r.unit();
        if c.hit {
            // one round daub, its edge lobed by hand, a fleck thrown over the rim beside it
            let q = px(at);
            let size = (0.03 + 0.006 * r.unit()) * scale;
            let paint = [col[0], col[1], col[2], 0.95];
            let edge = [col[0] * 0.6, col[1] * 0.6, col[2] * 0.6, 0.95];
            self.painter.disc(q, (size * 1.08) as f32, 1.2, edge);
            self.painter.disc(q, size as f32, 1.3, paint);
            for _ in 0..2 {
                let b = ang + 0.05 * r.signed();
                let rr = 1.03 + 0.02 * r.signed();
                let lobe = px([rr * b.cos(), rr * b.sin()]);
                self.painter.disc(lobe, (size * 0.55) as f32, 1.3, paint);
            }
            let out = 1.03 + 0.07 + 0.03 * r.unit();
            let b = ang + 0.04 * r.signed();
            self.painter.disc(
                px([out * b.cos(), out * b.sin()]),
                (size * 0.3) as f32,
                1.3,
                paint,
            );
        } else {
            let grey = [0.4, 0.4, 0.42, 0.9];
            let top = px(at);
            let len = (0.07 + 0.03 * r.unit()) * scale;
            // down the skirt, outward from the rim
            let foot = [
                top[0] + (len * ang.cos()) as f32,
                top[1] + (len * ang.sin()) as f32,
            ];
            self.painter
                .line(top, foot, (0.01 * scale) as f32, 1.2, grey);
            self.painter.disc(foot, (0.016 * scale) as f32, 1.2, grey);
        }
    }

    /// The engine room's iron man's rod on the brake drum, striking with the band's iron: down on each open
    /// stroke, its lip glinting, and lifting between, so the drum on the floor keeps visible time.
    fn draw_iron_rod(&mut self, iron: [f64; 2], ir: f64) {
        if matches!(self.band.mode, Mode::Done { .. }) {
            return;
        }
        let t = self.t;
        let since = t - self.band.iron_before(t);
        let lift = (since / 0.1).clamp(0.0, 1.0);
        // the lip it strikes, upper right, toward the pan; the hand off to the lower right
        let a = -0.55f64;
        let tip = [
            iron[0] + ir * (0.93 + 0.12 * lift) * a.cos(),
            iron[1] + ir * (0.93 + 0.12 * lift) * a.sin() - ir * 0.18 * lift,
        ];
        let hand = [iron[0] + ir * 2.3, iron[1] + ir * 1.15];
        let off = (0.04 + 0.16 * lift) * ir;
        let f = |p: [f64; 2]| [p[0] as f32, p[1] as f32];
        self.painter.line(
            f([tip[0] + off, tip[1] + off]),
            f([hand[0] + off * 0.4, hand[1] + off * 0.4]),
            (0.045 * ir) as f32,
            3.0,
            [0.0, 0.0, 0.0, 0.4],
        );
        self.painter.line(
            f(tip),
            f(hand),
            (0.04 * ir) as f32,
            1.2,
            [0.55, 0.55, 0.57, 1.0],
        );
        self.painter.line(
            f([tip[0] - 0.01 * ir, tip[1] - 0.015 * ir]),
            f([hand[0] - 0.01 * ir, hand[1] - 0.015 * ir]),
            (0.012 * ir) as f32,
            1.0,
            [0.85, 0.85, 0.82, 0.8],
        );
        if since < 0.22 {
            let k = (1.0 - since / 0.22) as f32;
            // the whole drum's face catches the bulb as it rings, a pulse that keeps the band's time
            self.painter.disc(
                f(iron),
                (0.7 * ir) as f32,
                (0.3 * ir) as f32,
                [1.0, 0.86, 0.6, 0.16 * k],
            );
            let lip = [iron[0] + ir * 0.93 * a.cos(), iron[1] + ir * 0.93 * a.sin()];
            self.painter.disc(
                f(lip),
                (0.18 * ir) as f32,
                (0.14 * ir) as f32,
                [1.0, 0.88, 0.65, 0.6 * k],
            );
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
