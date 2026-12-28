//! A drawing: the storyboard worked out for the river as it is now (`board`), the flecks' pellets
//! pinched along, and the hand moving the sand toward the board (`glass`).

use super::{smooth01, COURSE_LIFE, LAKE_LIFE, SIDE};
use crate::board;
use crate::glass::Glass;
use crate::sim::{dist, W};
use toy_kit::Ctx;

impl super::Meander {
    /// Makes a new drawing if one is due (twelve a second): the board one frame, the hand's work at
    /// the sand shared over the next few (each a millisecond or two; together they would make one frame
    /// slow).
    pub(super) fn drawing_due(&mut self, ctx: &Ctx) {
        let d = (self.t * crate::sand::FRAMES_HZ).floor() as i64;
        let due = self.drawn != Some(d) && self.pixels.is_some();
        // the hand's work for the last drawing, a share a frame; two shares when the next drawing is
        // already due (slow frames, under 60 a second), which then starts the frame after
        if let Some(g) = self.glass.as_mut().filter(|g| g.busy()) {
            let done = g.work() || (due && g.work());
            if done {
                self.sent = false;
            }
            return;
        }
        if !due {
            return;
        }
        self.drawn = Some(d);
        self.make_drawing(ctx);
    }

    /// The board for now: the ground, then where the river has been, its lakes, the river itself and
    /// what happens on it. `river` false leaves the river out (the sand before the hand digs it).
    pub(super) fn storyboard(&mut self, view: &board::View, river: bool) {
        let mut t = std::mem::take(&mut self.board);
        t.clear();
        t.extend_from_slice(&self.ground);
        let now = (self.river.year - self.epoch) as f32;
        for (y, &i) in self.years.iter_mut().zip(&self.dep_cell) {
            *y = if i == u32::MAX {
                board::NEVER_YEAR * 2.0
            } else {
                self.dep[i as usize]
            };
        }
        board::deposits(&mut t, now, &self.years, &self.noise);
        let wc = (W / view.cell_m) as f32; // the channel's width in cells
        let year = self.river.year;
        // the lakes: the loop's water clears over a few decades, its ends silt shut, then it narrows to
        // a marsh and the forest closes over it
        for o in &self.river.oxbows {
            let age = year - o.born;
            let life = if o.course { COURSE_LIFE } else { LAKE_LIFE };
            let n = o.line.len();
            if n < 5 {
                continue;
            }
            let silt = (0.08 + 0.37 * smooth01(0.0, life, age) as f64).min(0.45);
            let cut = ((n as f64) * silt) as usize;
            let (a, b) = (cut.min(n / 2 - 1), (n - cut).max(n / 2 + 1));
            let clear = smooth01(0.0, if o.course { 6.0 } else { 1.5 }, age);
            let marsh = if o.course {
                smooth01(4.0, 18.0, age)
            } else {
                smooth01(life * 0.45, life * 0.9, age)
            };
            let fade = 1.0
                - if o.course {
                    smooth01(8.0, life, age)
                } else {
                    smooth01(life * 0.55, life, age)
                };
            let thin = if o.course {
                (smooth01(0.0, 14.0, age) * 1.6).min(0.92)
            } else {
                0.15 * smooth01(0.0, 30.0, age) + 0.3 * smooth01(life * 0.3, life, age)
            };
            board::lake(
                &mut t,
                view,
                &o.line[a..b],
                wc * (1.0 - thin),
                1.0 - clear,
                marsh,
                fade,
            );
        }
        if river {
            self.river_on(&mut t, view, wc);
        }
        // rings: where a finger touched, drawn round with a fingertip, widening
        for rp in &self.ripples {
            let a = ((self.t - rp.t) / 2.0).clamp(0.0, 1.0) as f32;
            let (r0, r1, i) = if rp.strong {
                (0.5, 7.0, 0.9)
            } else {
                (0.3, 2.5, 0.7)
            };
            let rad = wc * (r0 + (r1 - r0) * (1.0 - (1.0 - a) * (1.0 - a)));
            board::ring(&mut t, view, rp.at, rad, i * (1.0 - a));
        }
        self.board = t;
    }

    /// The river cleared to a film of grains, a new course swelling from a thread; a cut's channel
    /// opened wider, the opening running out along the river both ways from the break; the flecks.
    fn river_on(&mut self, t: &mut [f32], view: &board::View, wc: f32) {
        let swell = smooth01(0.0, 0.7, self.t - self.laid) * 0.75 + 0.25;
        let line = &self.river.line;
        let r = wc * 0.5 * swell;
        for w in line.windows(2) {
            let mut rr = r;
            let mut depth = board::FILM;
            for &(t0, at) in &self.flashes {
                let k = (1.0 - (self.t - t0) / 0.9).clamp(0.0, 1.0) as f32;
                let front = (self.t - t0) * 2600.0;
                let d = dist(w[0], at);
                let f = (1.0 - ((d - front) / 500.0).powi(2)).max(0.0) as f32
                    + if d < 300.0 { 0.6 } else { 0.0 };
                let f = f.min(1.0) * k;
                rr = rr.max(r * (1.0 + 0.35 * f));
                depth = depth.min(board::FILM * (1.0 - f));
            }
            // a shoulder of thin sand along each bank, then the channel itself
            board::stroke(t, view, w[0], w[1], rr + 1.6, 1.0, board::SHOULDER, 1.0);
            board::stroke(t, view, w[0], w[1], rr, 1.0, depth, 1.0);
        }
        // the current: pellets of sand pinched along the water, a cell or two a drawing
        let len = self.river.length();
        if len <= 0.0 || line.len() < 2 {
            return;
        }
        let mut acc = vec![0.0; line.len()];
        for i in 1..line.len() {
            acc[i] = acc[i - 1] + dist(line[i], line[i - 1]);
        }
        let mut glass = self.glass.as_mut();
        for (j, &(f, k)) in self.flecks.iter().enumerate() {
            let at = f * len;
            let i = acc.partition_point(|&a| a < at).clamp(1, line.len() - 1);
            let t0 = ((at - acc[i - 1]) / (acc[i] - acc[i - 1]).max(1e-6)).clamp(0.0, 1.0);
            let q = [
                line[i - 1][0] + (line[i][0] - line[i - 1][0]) * t0,
                line[i - 1][1] + (line[i][1] - line[i - 1][1]) * t0,
            ];
            let d = [line[i][0] - line[i - 1][0], line[i][1] - line[i - 1][1]];
            let dl = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-6);
            let off = (k - 0.5) * W * 0.5;
            let q = [q[0] - d[1] / dl * off, q[1] + d[0] / dl * off];
            let cell = view.index(q);
            if let (Some(g), Some(from), Some(to)) = (glass.as_deref_mut(), self.pellets[j], cell) {
                if from != to {
                    g.carry(from, to, board::PELLET as u16);
                    self.sent = false;
                }
            }
            self.pellets[j] = cell;
            board::pellet(t, view, q);
        }
    }

    /// The glass for this screen (poured afresh if the screen changed), the board, the hand's work.
    fn make_drawing(&mut self, ctx: &Ctx) {
        let view = self.glass_view(ctx);
        if self.view != Some(view) {
            let first = self.view.is_none();
            if let Some(px) = &self.pixels {
                self.ground = board::ground(&view, px, SIDE);
            }
            self.dep_cell = (0..view.w * view.h)
                .map(|c| {
                    let p = view.world((c % view.w) as f64 + 0.5, (c / view.w) as f64 + 0.5);
                    self.dep_index(p).map_or(u32::MAX, |i| i as u32)
                })
                .collect();
            self.years = vec![0.0; view.w * view.h];
            self.noise = board::noise(&view);
            self.view = Some(view);
            self.pellets.fill(None);
            self.glass = None;
            // the sand poured and spread to the board, the river not yet dug (the hand digs it in the
            // first drawings); a screen turned is poured again with the river in it
            self.storyboard(&view, !first);
            self.glass = Some(Glass::poured(view.w, view.h, &self.board, 0x5a17));
            self.sent = false;
        }
        self.storyboard(&view, true);
        if let Some(g) = &mut self.glass {
            g.begin(&self.board);
        }
    }
}
