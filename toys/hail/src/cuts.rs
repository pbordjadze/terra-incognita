//! The cut-outs laid over the batik and moved by hand between frames, two frames a drawing (twelve a
//! second), each put down a hair off where it was meant to go: the stone, cut open to show its rings,
//! stuck on a card of its player's colour; the cloud's supercooled drops as cut paper dots riding the
//! updraft; the stones kept, one a player, laid out on the near ridge of tea; the next player's place
//! marked out in their colour. Paper casts a small shadow on the cloth under the rostrum's lamp.

use crate::show;
use crate::storm::{self, Mark, Phase, Rings, Storm, PLAYERS};
use toy_kit::paint::Painter;

/// A stone's radius on screen, points for each cm of its radius (the same for the stone in the storm and
/// the stones kept, so they can be compared).
pub const PT_PER_CM: f64 = 28.0;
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
const FROST: [f32; 4] = [0.90, 0.92, 0.94, 1.0];

/// The picture: points across and down, and the storm's half width.
#[derive(Clone, Copy)]
pub struct View {
    pub size: [f64; 2],
    pub ppp: f64,
}

impl View {
    /// A point in the storm (km across, km up) to points on the screen.
    pub fn at(&self, x: f64, z: f64) -> [f64; 2] {
        let (x, z) = (
            if x.is_finite() { x } else { 0.0 },
            if z.is_finite() { z } else { storm::GROUND },
        );
        let u = 0.5 + x / (2.0 * storm::HALF);
        let v = Y_GROUND - (z - storm::GROUND) / (storm::TOP - storm::GROUND) * (Y_GROUND - Y_TOP);
        [u * self.size[0], v * self.size[1]]
    }
    /// A screen point's place across the storm (km).
    pub fn across(&self, px: f64) -> f64 {
        let k = px / self.size[0].max(1.0);
        if k.is_finite() {
            (k - 0.5) * 2.0 * storm::HALF
        } else {
            0.0
        }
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

/// A shown stone: its place (points), its rings, its card, how large (1 as in the storm), how freshly
/// its outer ring was pasted on (1 just lifted, 0 down) and how many rings show (from the inside).
pub struct Piece<'a> {
    pub at: [f64; 2],
    pub rings: &'a Rings,
    pub card: [f32; 3],
    pub scale: f64,
    pub alpha: f32,
    pub paste: f32,
    pub upto: usize,
}

/// A stone cut open, on its card, with its shadow. Its outer ring, if freshly cut, is still being laid
/// down: larger, lifted off the stone, its shadow further off.
pub fn stone(p: &mut Painter, v: &View, s: &Piece) {
    let c = v.px(s.at);
    let k = (PT_PER_CM * s.scale * v.ppp) as f32;
    let rings = s.rings.all();
    let shown = s.upto.clamp(1, s.rings.n);
    let outer = rings[rings.len() - 1].r * k;
    let card = outer + (2.6 * v.ppp * s.scale.sqrt().max(1.0)) as f32;
    let a = s.alpha;
    let sh = (1.4 * v.ppp) as f32;
    p.disc(
        [c[0] + sh, c[1] + sh * 1.4],
        card + 0.5,
        sh * 1.6,
        [0.0, 0.0, 0.05, 0.38 * a],
    );
    p.disc(c, card, 0.8, [s.card[0], s.card[1], s.card[2], a]);
    let last = rings.len() - 1;
    for (i, r) in rings.iter().enumerate().rev() {
        // a ring not yet shown on the cut face is the stone's frosted outside
        let col = if i >= shown {
            FROST
        } else if r.clear {
            CLEAR
        } else {
            WHITE
        };
        let (mut rr, mut cc) = (r.r * k, c);
        if i == last && s.paste > 0.0 && last > 0 {
            // the new ring, still in the hand: bigger, higher, its shadow on the stone below
            let lift = s.paste * s.paste;
            rr *= 1.0 + 0.45 * lift;
            cc = [c[0] - sh * 2.0 * lift, c[1] - sh * 3.0 * lift];
            let o = sh * (1.0 + 5.0 * lift);
            p.disc(
                [cc[0] + o, cc[1] + o * 1.4],
                rr,
                sh * 2.0,
                [0.0, 0.0, 0.05, 0.35 * a],
            );
        }
        // clear ice lets the card show through
        p.disc(cc, rr, 0.7, [s.card[0], s.card[1], s.card[2], a]);
        p.disc(cc, rr, 0.7, [col[0], col[1], col[2], col[3] * a]);
        if i >= shown {
            continue;
        }
        p.ring(
            cc,
            rr,
            (0.35 * v.ppp * s.scale.sqrt()) as f32,
            0.6,
            [0.35, 0.40, 0.50, 0.45 * a],
        );
    }
}

pub fn card(player: Option<usize>) -> [f32; 3] {
    player.map(|p| CARDS[p % PLAYERS]).unwrap_or(KRAFT)
}

/// How much the kept stones are shrunk, all alike, so the biggest fits its place.
pub fn fit(v: &View, s: &Storm) -> f64 {
    let biggest = s
        .marks
        .iter()
        .flatten()
        .map(|m| m.rings.outer() as f64)
        .fold(0.0, f64::max);
    let (_, room) = v.slot(0);
    (room / (biggest.max(0.01) * PT_PER_CM)).clamp(0.3, 2.2)
}

/// The kept stones (but `arriving`'s, still on its way), and the next player's place: an empty card in
/// their colour, lifted off the tea and breathing, waiting for their stone.
fn marks(p: &mut Painter, v: &View, s: &Storm, arriving: Option<usize>, t: f64) {
    let fit = fit(v, s);
    for i in 0..PLAYERS {
        let (at, room) = v.slot(i);
        if arriving == Some(i) {
            continue;
        }
        if let Some(Mark { player, rings }) = &s.marks[i] {
            let n = rings.n;
            stone(
                p,
                v,
                &Piece {
                    at,
                    rings,
                    card: card(Some(*player)),
                    scale: fit,
                    alpha: 1.0,
                    paste: 0.0,
                    upto: n,
                },
            );
        }
        let playing = s.player == Some(i) && s.phase == Phase::Flying;
        if playing && s.marks[i].is_none() {
            // where this player's stone will lie: an empty place, ringed in their colour
            let c = CARDS[i];
            let r = ((room * 0.42).max(11.0) * v.ppp) as f32;
            p.ring(
                v.px(at),
                r,
                (2.0 * v.ppp) as f32,
                0.8,
                [c[0], c[1], c[2], 0.85],
            );
        }
        if i == s.next && s.player.is_none() {
            let c = CARDS[i];
            let breath = 0.5 + 0.5 * (t * 3.2).sin();
            let r = ((room * 0.42).max(11.0) * (1.0 + 0.08 * breath) * v.ppp) as f32;
            let lift = ((1.5 + 2.5 * breath) * v.ppp) as f32;
            let c0 = v.px(at);
            p.ring(
                [c0[0] + lift, c0[1] + lift * 1.4],
                r,
                (3.2 * v.ppp) as f32,
                lift,
                [0.0, 0.0, 0.05, 0.35],
            );
            p.ring(c0, r, (3.2 * v.ppp) as f32, 0.8, [c[0], c[1], c[2], 1.0]);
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
            (d.s as f64 * 1.9 * v.ppp) as f32,
            0.7,
            [0.96, 0.95, 0.90, 0.85],
        );
    }
}

/// One drawing's moment: where the stone stands (points; sampled on twos), its hand's error, seconds
/// since a ring began, and the toy's time.
pub struct Frame {
    pub at: [f64; 2],
    pub jitter: f64,
    pub since_ring: f64,
    pub t: f64,
}

/// How the stone is moving, drawn: falling, slivers of paper streaming up off it and the stone
/// trembling as the air lets it go; rising, a short wake under it.
fn motion(p: &mut Painter, v: &View, s: &Storm, at: [f64; 2], r: f64, jitter: f64) -> [f64; 2] {
    let net = s.net();
    let c = v.px(at);
    let ppp = v.ppp as f32;
    if net < -1.0 {
        let fall = (-net).min(30.0);
        let len = (fall * 3.0) as f32 * ppp;
        for (i, o) in [-0.55f32, 0.0, 0.55, -0.25, 0.3].iter().enumerate() {
            let x = c[0] + o * r as f32 * ppp;
            let top = c[1] - (r as f32 * ppp) * (0.6 + 0.1 * i as f32);
            let l = len * (0.6 + 0.4 * ((i as f64 * 3.7 + jitter).sin().abs() as f32));
            p.line(
                [x, top],
                [x, top - l],
                1.1 * ppp,
                0.8,
                [0.98, 0.96, 0.90, 0.85],
            );
        }
        let shake = (fall * 0.18).min(4.0);
        return [at[0] + (jitter * 2.7).sin() * shake, at[1]];
    }
    if net > 2.0 {
        let len = (net.min(26.0) * 1.4) as f32 * ppp;
        for o in [-0.35f32, 0.35] {
            let x = c[0] + o * r as f32 * ppp;
            let bot = c[1] + r as f32 * ppp * 1.05;
            p.line(
                [x, bot],
                [x, bot + len],
                0.9 * ppp,
                0.8,
                [0.98, 0.96, 0.90, 0.6],
            );
        }
    }
    at
}

/// Everything cut out, but the air, for the drawing `f`.
pub fn draw(p: &mut Painter, v: &View, s: &Storm, f: &Frame) {
    drops(p, v, s, f.jitter);
    let landed = match s.phase {
        Phase::Landed(when) => Some(s.t - when),
        Phase::Flying => None,
    };
    let kept = s.player.filter(|pl| s.marks[*pl].is_some());
    let arriving = match (landed, kept) {
        (Some(k), Some(pl)) if k < show::PLACED => Some(pl),
        _ => None,
    };
    marks(p, v, s, arriving, f.t);
    let card = card(s.player);
    if let Some(k) = landed {
        let to = kept.map(|pl| (v.slot(pl).0, fit(v, s)));
        if k < show::PLACED || to.is_none() {
            show::landed(p, v, s, k, f.at, card, to);
        }
        return;
    }
    let r = s.rings.outer() as f64 * PT_PER_CM + 2.6;
    let at = motion(p, v, s, f.at, r, f.jitter);
    if s.player.is_none() {
        // no one's yet: the next player's colour round it, asking
        let c = CARDS[s.next];
        let breath = 0.5 + 0.5 * (f.t * 3.2).sin();
        let rr = ((r + 5.0 + 3.0 * breath) * v.ppp) as f32;
        p.ring(
            v.px(at),
            rr,
            (2.4 * v.ppp) as f32,
            0.8,
            [c[0], c[1], c[2], 0.95],
        );
    }
    let paste = (1.0 - f.since_ring / 0.4).clamp(0.0, 1.0) as f32;
    stone(
        p,
        v,
        &Piece {
            at,
            rings: &s.rings,
            card,
            scale: 1.0,
            alpha: 1.0,
            paste,
            upto: s.rings.n,
        },
    );
}
