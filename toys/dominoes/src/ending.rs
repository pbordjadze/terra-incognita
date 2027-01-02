//! The game's end, held a few seconds. The last tile has been slammed and the hands turned face up one by
//! one as they are counted; then the winning pair stand up from the table with their arms up, the beaten
//! pair sit back, and the winners' tally is chalked big on bare table (or over them), stroke by stroke,
//! swelling for a beat. Left alone, the winners sit down again, the chalk is wiped off, and the tiles are
//! mixed for the next game. A person's match's end stays until a touch.

use crate::cel::Brush;
use crate::game::SEATS;
use crate::scene::{self, alpha, rgb};
use crate::table::Phase;
use crate::Dominoes;
use toy_kit::rounds::Stage;

/// Seconds the end is held before the table, left alone, mixes again.
pub const HOLD: f64 = 7.2;
/// When the wiping starts, and how long it takes (s).
const WIPE: (f64, f64) = (5.8, 1.2);

fn ease(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn add(a: [f64; 2], b: [f64; 2], k: f64) -> [f64; 2] {
    [a[0] + b[0] * k, a[1] + b[1] * k]
}

impl Dominoes {
    /// The game's end so far: the seconds into it and the seat that won (None outside it).
    pub(crate) fn over(&self) -> Option<(f64, usize)> {
        match (self.play.phase, self.cheer) {
            (Phase::Over { for_s }, Some((_, w))) => Some((for_s, w)),
            _ => None,
        }
    }

    /// How far the table, left alone, has wiped the end away (0 to 1).
    pub(crate) fn wiped(&self) -> f64 {
        match self.over() {
            Some((for_s, _)) if self.round.stage() == Stage::Ready => {
                ease((for_s - WIPE.0) / WIPE.1)
            }
            _ => 0.0,
        }
    }

    /// How far the game's end has come for seat `s`: (standing, sitting back), each 0 to 1.
    pub(crate) fn ending(&self, s: usize) -> (f64, f64) {
        let Some((for_s, w)) = self.over() else {
            return (0.0, 0.0);
        };
        let k = ease((for_s - 0.2) / 0.6) * (1.0 - self.wiped());
        if self.play.game.variant.partners(s, w) {
            (k, 0.0)
        } else {
            (0.0, k)
        }
    }

    /// Whether tile `k` of seat `s`'s hand has been turned face up yet as the hands are counted.
    pub(crate) fn turned(&self, s: usize, k: usize) -> bool {
        match self.play.counting() {
            Some(c) => c >= 0.04 + s as f64 * 0.07 + k as f64 * 0.035,
            None => true,
        }
    }

    /// The winners' score chalked big across the table's middle, upright for the winner, on a smudge of
    /// shade and ringed in their colour.
    pub(crate) fn big_tally(&self, b: &mut Brush) {
        let Some((for_s, w)) = self.over() else {
            return;
        };
        let fade = 1.0 - self.wiped();
        let show = ease((for_s - 0.45) / 0.35) * fade;
        if show <= 0.0 {
            return;
        }
        let v = self.play.game.variant;
        let score = self.play.game.scores.get(v.side(w)).copied().unwrap_or(0);
        let n = (score.div_ceil(10) as usize).clamp(1, 10);
        let bd = self.layout.board;
        let angle = self.layout.marks(w, 10).first().map_or(0.0, |m| m.angle);
        let up = [angle.sin(), -angle.cos()];
        let across = [-up[1], up[0]];
        let full = bd[2].min(bd[3]) * 0.36;
        let (mid, scale) = self.tally_spot(w, across, up, full);
        // the beat: the tally swells as its last stroke goes on, then settles
        let beat = (-((for_s - 1.55) / 0.3).powi(2)).exp();
        let len = full * scale * (1.0 + 0.15 * beat);
        let sp = len * 0.3;
        let at = |x: f64, y: f64| add(add(mid, across, x), up, y);
        let wide = len * 2.4;
        b.soft(
            mid,
            [wide * 0.62, len * 0.95],
            across,
            len * 0.5,
            len * 0.4,
            alpha(rgb(52, 28, 20), 0.55 * show as f32),
        );
        let shirt = scene::look(w, v.pairs).shirt;
        let ring = 40;
        for i in 0..ring {
            let t0 = i as f64 / ring as f64 * std::f64::consts::TAU;
            let t1 = (i + 1) as f64 / ring as f64 * std::f64::consts::TAU;
            let p = |t: f64| at(t.cos() * wide * 0.56, t.sin() * len * 0.82);
            b.stroke(p(t0), p(t1), len * 0.06, alpha(shirt, show as f32), true);
        }
        for k in 0..n {
            let t_k = 0.6 + k as f64 * 0.08;
            let fill = ((for_s - t_k) / 0.1).clamp(0.0, 1.0);
            let gate = (k / 5) as f64;
            let gx = if n > 5 { (gate - 0.5) * 4.6 * sp } else { 0.0 };
            if k % 5 == 4 {
                scene::chalk(
                    b,
                    at(gx, 0.0),
                    angle + 1.2,
                    sp * 4.6,
                    fill,
                    0.0,
                    fade as f32,
                );
            } else {
                let x = gx + ((k % 5) as f64 - 1.5) * sp;
                scene::chalk(b, at(x, 0.0), angle, len, fill, 0.08, fade as f32);
            }
        }
    }
}

impl Dominoes {
    /// Where the winners' big tally goes, and how much smaller than `full` it is drawn: on bare table
    /// beside the line where there is room for it, else over the winning pair, never over the tiles.
    fn tally_spot(&self, w: usize, across: [f64; 2], up: [f64; 2], full: f64) -> ([f64; 2], f64) {
        let mut tiles = self.layout.line(&self.play.game.hand.line);
        for s in 0..SEATS {
            let n = self.play.game.hand.hands[s].len();
            for k in 0..n {
                tiles.push(self.layout.in_hand(s, k, n, self.layout.tile[s] * 1.25));
            }
        }
        let bd = self.layout.board;
        let size = self.layout.size;
        let mid = [bd[0] + bd[2] * 0.5, bd[1] + bd[3] * 0.5];
        // over the winning pair first, then the board's bare places
        let v = self.play.game.variant;
        let mut spots: Vec<[f64; 2]> = (0..SEATS)
            .filter(|&s| v.partners(s, w))
            .map(|s| {
                let seat = self.layout.seat(s);
                seat.to_screen([seat.size()[0] * 0.5, self.layout.depth[s] * 0.55])
            })
            .collect();
        for i in 0..5 {
            for j in 0..7 {
                spots.push([
                    bd[0] + bd[2] * (0.1 + 0.2 * i as f64),
                    bd[1] + bd[3] * (0.08 + 0.14 * j as f64),
                ]);
            }
        }
        let hits = |c: [f64; 2], hx: f64, hy: f64| {
            tiles
                .iter()
                .filter(|p| {
                    let d = [p.c[0] - c[0], p.c[1] - c[1]];
                    let x = d[0] * across[0] + d[1] * across[1];
                    let y = d[0] * up[0] + d[1] * up[1];
                    x.abs() < hx + p.w && y.abs() < hy + p.w
                })
                .count()
        };
        let fits = |c: [f64; 2], hx: f64, hy: f64| {
            let ex = (across[0] * hx).abs() + (up[0] * hy).abs();
            let ey = (across[1] * hx).abs() + (up[1] * hy).abs();
            c[0] - ex > 2.0
                && c[0] + ex < size[0] - 2.0
                && c[1] - ey > 2.0
                && c[1] + ey < size[1] - 2.0
        };
        let mut best = (usize::MAX, mid, 0.62);
        for scale in [1.0, 0.8, 0.62] {
            let len = full * scale;
            let (hx, hy) = (len * 2.4 * 0.62, len * 0.95);
            // the bare place nearest the table's middle, at the largest size that has one
            let bare = spots
                .iter()
                .filter(|&&c| fits(c, hx, hy) && hits(c, hx, hy) == 0)
                .min_by(|a, b| dist(**a, mid).total_cmp(&dist(**b, mid)));
            if let Some(&c) = bare {
                return (c, scale);
            }
            for &c in &spots {
                let n = hits(c, hx, hy);
                if fits(c, hx, hy) && n < best.0 {
                    best = (n, c, scale);
                }
            }
        }
        (best.1, best.2)
    }
}

fn dist(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

#[cfg(test)]
mod tests {
    use crate::game::Variant;
    use crate::layout::Table;
    use crate::table::Ev;

    #[test]
    fn the_toy_opens_a_few_seconds_before_a_game_is_won() {
        for size in [[393.0, 852.0], [852.0, 393.0], [1024.0, 1366.0]] {
            let layout = Table::new(size);
            let mut play = crate::opening(Variant::default(), 0xD0_0E5, &layout);
            assert!(play.game.hand.line.len() >= 3, "{size:?}");
            let won = (0..600).find(|_| {
                play.update(0.05, &layout);
                play.take_events()
                    .iter()
                    .any(|e| matches!(e, Ev::Won { .. }))
            });
            let at = won.map(|i| i as f64 * 0.05);
            assert!(
                at.is_some_and(|s| (6.0..25.0).contains(&s)),
                "{size:?} {at:?}"
            );
        }
    }
}
