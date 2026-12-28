//! The cut-outs laid over the batik and moved by hand between frames, two frames a drawing (twelve a
//! second), each put down a hair off where it was meant to go: the stone, cut open to show its rings,
//! stuck on a card of its player's colour; the cloud's supercooled drops as cut paper dots riding the
//! updraft; the stones kept, one a player, laid out on the near ridge of tea; the next player's place
//! marked out in their colour. Paper casts a small shadow on the cloth under the rostrum's lamp.

use crate::storm::{self, Mark, Phase, Rings, Storm, PLAYERS};
use toy_kit::paint::Painter;

/// A stone's radius on screen, points for each cm of its radius (the same for the stone in the storm and
/// the stones kept, so they can be compared).
pub const PT_PER_CM: f64 = 20.0;
/// Where the tea's far ridge is, and the kept stones' row, as shares of the screen's height (scene.wgsl).
pub const Y_GROUND: f64 = 0.80;
const Y_TOP: f64 = 0.03;
const Y_MARKS: f64 = 0.905;

/// The players' cards: madder, saffron, turquoise and plum; no one's, the cotton's own.
pub const CARDS: [[f32; 3]; PLAYERS] = [
    [0.76, 0.20, 0.14],
    [0.94, 0.66, 0.12],
    [0.08, 0.60, 0.58],
    [0.52, 0.22, 0.52],
];
const KRAFT: [f32; 3] = [0.66, 0.52, 0.36];
const CLEAR: [f32; 4] = [0.40, 0.52, 0.64, 0.92];
const WHITE: [f32; 4] = [0.98, 0.97, 0.93, 1.0];

/// The picture: points across and down, and the storm's half width.
#[derive(Clone, Copy)]
pub struct View {
    pub size: [f64; 2],
    pub ppp: f64,
}

impl View {
    /// A point in the storm (km across, km up) to points on the screen.
    pub fn at(&self, x: f64, z: f64) -> [f64; 2] {
        let u = 0.5 + x / (2.0 * storm::HALF);
        let v = Y_GROUND - (z - storm::GROUND) / (storm::TOP - storm::GROUND) * (Y_GROUND - Y_TOP);
        [u * self.size[0], v * self.size[1]]
    }
    /// A screen point's place across the storm (km).
    pub fn across(&self, px: f64) -> f64 {
        (px / self.size[0] - 0.5) * 2.0 * storm::HALF
    }
    /// Where player `i`'s stone lies, and the most room it has (points).
    pub fn slot(&self, i: usize) -> ([f64; 2], f64) {
        let w = self.size[0] / PLAYERS as f64;
        let r = (w * 0.42).min(self.size[1] * 0.06);
        ([w * (i as f64 + 0.5), self.size[1] * Y_MARKS], r)
    }
    fn px(&self, p: [f64; 2]) -> [f32; 2] {
        [(p[0] * self.ppp) as f32, (p[1] * self.ppp) as f32]
    }
}

/// A shown stone: its place (points), its rings, its card, how large (1 as in the storm).
pub struct Piece<'a> {
    pub at: [f64; 2],
    pub rings: &'a Rings,
    pub card: [f32; 3],
    pub scale: f64,
    pub alpha: f32,
}

/// A stone cut open, on its card, with its shadow.
pub fn stone(p: &mut Painter, v: &View, s: &Piece) {
    let c = v.px(s.at);
    let k = (PT_PER_CM * s.scale * v.ppp) as f32;
    let outer = s.rings.outer() * k;
    let card = outer + (2.6 * v.ppp) as f32;
    let a = s.alpha;
    let sh = (1.4 * v.ppp) as f32;
    p.disc(
        [c[0] + sh, c[1] + sh * 1.4],
        card + 0.5,
        sh * 1.6,
        [0.0, 0.0, 0.05, 0.38 * a],
    );
    p.disc(c, card, 0.8, [s.card[0], s.card[1], s.card[2], a]);
    for r in s.rings.all().iter().rev() {
        let col = if r.clear { CLEAR } else { WHITE };
        // clear ice lets the card show through
        p.disc(c, r.r * k, 0.7, [s.card[0], s.card[1], s.card[2], a]);
        p.disc(c, r.r * k, 0.7, [col[0], col[1], col[2], col[3] * a]);
        p.ring(
            c,
            r.r * k,
            (0.35 * v.ppp) as f32,
            0.6,
            [0.35, 0.40, 0.50, 0.45 * a],
        );
    }
}

fn card(player: Option<usize>) -> [f32; 3] {
    player.map(|p| CARDS[p % PLAYERS]).unwrap_or(KRAFT)
}

/// How much the kept stones are shrunk, all alike, so the biggest fits its place.
fn fit(v: &View, s: &Storm) -> f64 {
    let biggest = s
        .marks
        .iter()
        .flatten()
        .map(|m| m.rings.outer() as f64)
        .fold(0.0, f64::max);
    let (_, room) = v.slot(0);
    (room / (biggest.max(0.01) * PT_PER_CM)).clamp(0.3, 2.2)
}

/// The kept stones (but `arriving`'s, still on its way), and the next player's place.
fn marks(p: &mut Painter, v: &View, s: &Storm, arriving: Option<usize>) {
    let fit = fit(v, s);
    for i in 0..PLAYERS {
        let (at, room) = v.slot(i);
        if arriving == Some(i) {
            continue;
        }
        if let Some(Mark { player, rings }) = &s.marks[i] {
            stone(
                p,
                v,
                &Piece {
                    at,
                    rings,
                    card: card(Some(*player)),
                    scale: fit,
                    alpha: 1.0,
                },
            );
        }
        if i == s.next {
            let c = CARDS[i];
            let r = (room * 0.35).max(9.0);
            p.ring(
                v.px(at),
                (r * v.ppp) as f32,
                (1.6 * v.ppp) as f32,
                1.0,
                [c[0], c[1], c[2], 0.9],
            );
        }
    }
}

fn drops(p: &mut Painter, v: &View, s: &Storm, jitter: f64) {
    for (i, d) in s.drops.iter().enumerate() {
        let at = v.at(d.x, d.z);
        let j = ((i as f64 * 12.9898 + jitter).sin() * 0.5) * v.ppp;
        let c = v.px(at);
        p.disc(
            [c[0] + j as f32, c[1]],
            (d.s as f64 * 1.5 * v.ppp) as f32,
            0.7,
            [0.96, 0.95, 0.90, 0.85],
        );
    }
}

/// Everything cut out, for the drawing whose stone stands at `at` (points; the stone's place sampled on
/// twos) with `jitter` its hand's error.
pub fn draw(p: &mut Painter, v: &View, s: &Storm, at: [f64; 2], jitter: f64) {
    drops(p, v, s, jitter);
    let landed = match s.phase {
        Phase::Landed(when) => Some(((s.t - when) / storm::LIE).clamp(0.0, 1.0)),
        Phase::Flying => None,
    };
    let arriving = match (landed, s.player) {
        (Some(k), Some(pl)) if k < 0.75 => Some(pl),
        _ => None,
    };
    marks(p, v, s, arriving);
    let (mut at, mut scale, mut alpha) = (at, 1.0, 1.0);
    if let Some(k) = landed {
        // a bounce on the tea, then to its place in the row (or, if no one played, it melts away)
        let bounce = (k * 18.0).sin().abs() * (1.0 - k * 4.0).max(0.0) * 14.0;
        at[1] -= bounce;
        let glide = ((k - 0.3) / 0.45).clamp(0.0, 1.0);
        let glide = glide * glide * (3.0 - 2.0 * glide);
        match s.player {
            Some(pl) if s.marks[pl].is_some() => {
                let (slot, _) = v.slot(pl);
                at = [
                    at[0] + (slot[0] - at[0]) * glide,
                    at[1] + (slot[1] - at[1]) * glide,
                ];
                scale = 1.0 + (fit(v, s) - 1.0) * glide;
                if k >= 0.75 {
                    return;
                }
            }
            _ => {
                alpha = (1.0 - glide) as f32;
                scale = 1.0 - 0.5 * glide;
            }
        }
    }
    stone(
        p,
        v,
        &Piece {
            at,
            rings: &s.rings,
            card: card(s.player),
            scale,
            alpha,
        },
    );
}
