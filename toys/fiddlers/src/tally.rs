//! Each seat's score, in the mud at its edge: a rosette for every visit a female paid its male this low tide,
//! her eight feet pressed round the patch she smoothed going in, painted in the seat's colour, in rows of five
//! the eye can count from across the table. When the tide comes, the winner's rosettes leave their edge and
//! gather round him in the middle as the camera closes in; the others' are drowned.

use super::{rgba, seat_colour, Picture, Tally, MUD_DARK};
use std::f32::consts::TAU;

/// A rosette's width (carapace widths) and how many make a row.
const ROSETTE: f32 = 1.45;
const ROW: usize = 5;

fn ease(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

impl Picture {
    /// A visit's rosette at `c` (pixels), `d` across, in `colour`.
    fn rosette(&mut self, c: [f32; 2], d: f32, colour: [f32; 3], a: f32) {
        if a <= 0.01 {
            return;
        }
        let r = d * 0.5;
        // the smoothed patch, the paint on it, and the rim of mud she pushed up
        self.disc(c, r * 1.02, r * 0.12, rgba(MUD_DARK, 0.55 * a));
        self.disc(c, r * 0.9, r * 0.1, rgba(colour, 0.92 * a));
        self.ring(
            c,
            r * 0.62,
            r * 0.1,
            r * 0.08,
            rgba([colour[0] * 0.6, colour[1] * 0.6, colour[2] * 0.6], 0.5 * a),
        );
        // her eight feet round it, and the burrow's mouth she went down
        for k in 0..8 {
            let ang = (k as f32 + 0.5) / 8.0 * TAU;
            let p = [c[0] + ang.cos() * r * 0.72, c[1] + ang.sin() * r * 0.62];
            self.disc(p, r * 0.11, r * 0.05, rgba(MUD_DARK, 0.85 * a));
        }
        self.disc(c, r * 0.24, r * 0.08, rgba([0.08, 0.06, 0.05], 0.9 * a));
    }

    /// Every seat's rosettes, at its edge or (the winner's, at the end) gathering in the middle.
    pub(super) fn tally(&mut self, t: &Tally, u_pt: f32, ppp: f32, size: [f32; 2]) {
        if t.shown <= 0.01 {
            return;
        }
        let e = t.since_end.unwrap_or(0.0);
        let ended = t.since_end.is_some();
        let gather = if ended { ease((e - 1.8) / 1.8) } else { 0.0 };
        let leave = if ended {
            1.0 - ease((e - 10.8) / 1.4)
        } else {
            1.0
        };
        let mid = [size[0] * 0.5 * ppp, size[1] * 0.5 * ppp];
        for (s, &n) in t.visits.iter().enumerate().take(t.seats.len()) {
            if n == 0 {
                continue;
            }
            let seat = t.seats.seat(s);
            let [across, _] = seat.size();
            let rows = (n as usize).div_ceil(ROW);
            // past two rows they draw smaller, so they never reach the crab
            let d = ROSETTE * u_pt * (2.0 / rows.max(2) as f32);
            let d = d.min(across as f32 / (ROW as f32 * 1.12));
            // and never up to the crab
            let reach = t.reach.get(s).copied().unwrap_or(f32::INFINITY);
            let d = d.min(reach / (0.14 + 1.06 * rows as f32));
            let colour = seat_colour(s);
            let won = t.winner == Some(s);
            let alpha = if won {
                t.shown * leave
            } else if ended {
                t.shown * (1.0 - ease(e / 2.5))
            } else {
                t.shown
            };
            for k in 0..n as usize {
                let (row, col) = (k / ROW, k % ROW);
                // each row centred on the seat, so a short one sits in front of its player
                let in_row = (n as usize - row * ROW).min(ROW);
                let x = across as f32 * 0.5 + (col as f32 - (in_row as f32 - 1.0) * 0.5) * d * 1.1;
                let y = d * (0.62 + row as f32 * 1.06);
                let p = seat.to_screen([x as f64, y as f64]);
                let mut c = [p[0] as f32 * ppp, p[1] as f32 * ppp];
                let mut dd = d * ppp;
                if won && gather > 0.0 {
                    // round him, turning slowly, each set off a moment after the one before
                    let g = ease((gather * 1.6 - k as f32 * 0.6 / n as f32).clamp(0.0, 1.0));
                    let ang = k as f32 / n as f32 * TAU + e * 0.35;
                    // an oval the screen's shape, clear of him and his raised claw
                    let rad = [0.4 * size[0], (0.3 * size[1]).min(0.6 * size[0])];
                    let q = [
                        mid[0] + ang.cos() * rad[0] * ppp,
                        mid[1] + ang.sin() * rad[1] * ppp,
                    ];
                    c = [c[0] + (q[0] - c[0]) * g, c[1] + (q[1] - c[1]) * g];
                    dd *= 1.0 + 0.35 * g;
                }
                self.rosette(c, dd, colour, alpha);
            }
        }
    }
}
