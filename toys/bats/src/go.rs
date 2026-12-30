//! The challenge as Bats draws and hears it: a tally post on the near hill, its notches the bats taken (pale
//! while a go is on, dim the best while it rests), three pale pins over it for the count-in, and the go's time
//! as the afterglow along the horizon closing in to nothing. All drawn into the dusk before the pins are
//! pushed, so it is the pinscreen's like everything else.

use crate::{Bats, Stage, GO_S, HORIZON, POST, POST_H, POST_REACH};
use toy_kit::challenge::Now;
use toy_kit::rounds::Event;
use toy_kit::{Ctx, Haptic};

/// Notches a group (four and a stroke across), and their spacing (points).
const GROUP: u32 = 5;
const NOTCH: f64 = 5.0;

impl Bats {
    /// The post's foot (points).
    pub(crate) fn post(&self) -> [f64; 2] {
        [self.size_pt[0] * POST[0], self.size_pt[1] * POST[1]]
    }

    pub(crate) fn on_post(&self, q: [f64; 2]) -> bool {
        let p = self.post();
        (q[0] - p[0]).abs() < POST_REACH
            && q[1] > p[1] - POST_H - POST_REACH * 0.6
            && q[1] < p[1] + POST_REACH * 0.6
    }

    /// The go's clock, its sounds and feel, and the lone bat the plans aim at.
    pub(crate) fn challenge_step(&mut self, ctx: &mut Ctx, t: f64) {
        for ev in self.go.take_events() {
            match ev {
                Event::Beat(_) => {
                    self.ears.beat.add(1.0);
                    ctx.feel(Haptic::Tick);
                }
                Event::Go => ctx.feel(Haptic::Soft),
                Event::Won(_) => {
                    let best = matches!(self.go.now(), Now::Over { new_best: true, .. });
                    toy_kit::log(&format!(
                        "bats: the go is over, {} taken (best {})",
                        self.go.score(),
                        self.go.best()
                    ));
                    self.ears.dark.add(if best { 2.0 } else { 1.0 });
                    ctx.feel(if best { Haptic::Firm } else { Haptic::Soft });
                }
                _ => {}
            }
        }
        if !self.go.playing() {
            self.lone = None;
        } else if t - self.lone_t > 0.5 {
            self.lone_t = t;
            self.lone = self.find_lone();
        }
    }

    /// The loneliest of a sample of the near bats on screen (points), if any.
    fn find_lone(&mut self) -> Option<[f64; 2]> {
        let mut best: Option<(usize, [f64; 2])> = None;
        for i in (0..self.colony.bats.len()).step_by(37) {
            let b = self.colony.bats[i];
            if b.stage == Stage::Roost {
                continue;
            }
            let Some((s, z)) = self.project(b.p) else {
                continue;
            };
            let on = s[0] > 20.0
                && s[0] < self.size_pt[0] as f32 - 20.0
                && s[1] > 60.0
                && s[1] < self.size_pt[1] as f32 * HORIZON;
            if !on || z > 700.0 {
                continue;
            }
            let n = self.colony.crowd(i);
            if best.is_none_or(|(m, _)| n < m) {
                best = Some((n, [s[0] as f64, s[1] as f64]));
            }
        }
        best.map(|b| b.1)
    }

    /// The post, its notches, the count-in and the afterglow, into the dusk (`k`: pixels a point).
    pub(crate) fn paint_challenge(&mut self, k: f32) {
        let foot = self.post();
        let px = |p: [f64; 2]| [p[0] as f32 * k, p[1] as f32 * k];
        let dark = [0.03, 0.022, 0.02, 0.9];
        let pale = |a: f32| [0.86, 0.84, 0.8, a];
        let now = self.go.now();
        // the post: dark, drawn pale inside, as the hawk is
        let top = [foot[0], foot[1] - POST_H];
        for (col, w) in [(dark, 3.2), (pale(0.8), 1.4)] {
            self.painter.line(px(foot), px(top), w * k, 1.0, col);
            // its top a little thicker, worn round
            self.painter.disc(px(top), w * 1.5 * k, 1.0, col);
        }
        // the notches: this go's, or the best at rest
        let (n, a) = match now {
            Now::Off | Now::Counting { .. } => (self.go.best() as u32, 0.5),
            Now::On { .. } => (self.go.score() as u32, 0.95),
            Now::Over {
                new_best, for_s, ..
            } => {
                let blink = new_best && (for_s * 5.0).sin() < 0.0 && for_s < 3.0;
                (self.go.score() as u32, if blink { 0.3 } else { 0.95 })
            }
        };
        self.notches(n, a, k);
        if let Now::Counting { left } = now {
            for i in 0..left.ceil().clamp(0.0, 3.0) as u32 {
                let at = [top[0] - 9.0 + 9.0 * i as f64, top[1] - 12.0];
                self.painter.disc(px(at), 2.6 * k, 1.0, pale(0.95));
            }
        }
        if let Now::On {
            left: Some(left), ..
        } = now
        {
            // the afterglow along the horizon, closing in from both ends to the middle
            let half = self.size_pt[0] * 0.46 * (left / GO_S).clamp(0.0, 1.0);
            let y = self.size_pt[1] * HORIZON as f64 - 1.5;
            let mid = self.size_pt[0] * 0.5;
            self.painter.line(
                px([mid - half, y]),
                px([mid + half, y]),
                1.1 * k,
                1.0,
                [0.95, 0.78, 0.5, 0.9],
            );
        }
    }

    /// `n` notches cut beside the post in fives, rows climbing from its foot.
    fn notches(&mut self, n: u32, a: f32, k: f32) {
        let foot = self.post();
        let col = [0.86, 0.84, 0.8, a];
        let px = |p: [f64; 2]| [p[0] as f32 * k, p[1] as f32 * k];
        let per_row = 3;
        for g in 0..n.div_ceil(GROUP) {
            let row = g / per_row;
            let x0 = foot[0] + 13.0 + (g % per_row) as f64 * (NOTCH * 4.0 + 8.0);
            let y1 = foot[1] - row as f64 * 20.0;
            let y0 = y1 - 15.0;
            let in_group = (n - g * GROUP).min(GROUP);
            for j in 0..in_group.min(4) {
                let x = x0 + j as f64 * NOTCH;
                self.painter
                    .line(px([x, y0]), px([x, y1]), 1.2 * k, 1.0, col);
            }
            if in_group == GROUP {
                self.painter.line(
                    px([x0 - 2.5, y1 - 3.0]),
                    px([x0 + NOTCH * 3.0 + 2.5, y0 + 3.0]),
                    1.2 * k,
                    1.0,
                    col,
                );
            }
        }
    }
}
