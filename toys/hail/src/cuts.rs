//! The cut-outs laid over the batik and moved by hand between frames, two frames a drawing (twelve a
//! second), each put down a hair off where it was meant to go: the stone, cut open to show its rings,
//! stuck on a card of its player's colour; the cloud's supercooled drops as cut paper dots riding the
//! updraft; the stones kept, one a player, laid out on the near ridge of tea; the next player's place
//! marked out in their colour. Paper casts a small shadow on the cloth under the rostrum's lamp.

use crate::paper;
use crate::show;
use crate::storm::{self, Mark, Phase, Rings, Storm, PLAYERS};
use crate::things;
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
const CLEAR: [f32; 3] = [0.44, 0.60, 0.79];
const WHITE: [f32; 4] = [0.97, 0.96, 0.92, 1.0];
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
/// its outer ring was pasted on (1 just lifted, 0 down), how many rings show (from the inside), and its
/// own bulges' seed.
pub struct Piece<'a> {
    pub at: [f64; 2],
    pub rings: &'a Rings,
    pub card: [f32; 3],
    pub scale: f64,
    pub alpha: f32,
    pub paste: f32,
    pub upto: usize,
    pub seed: u32,
}

/// The stone in the storm is drawn at one scale until it would be wider than this (points of radius),
/// then shrunk to fit, the thing beside it with it.
const FLY_MOST: f64 = 58.0;

pub fn fly_scale(outer_cm: f64) -> f64 {
    (FLY_MOST / (outer_cm.max(0.01) * PT_PER_CM)).min(1.0)
}

/// How lumpy a layer of radius `r` (cm) is: a pellet nearly round, a big stone lobed.
pub fn lumpy(r: f32) -> f32 {
    let k = ((r - 0.4) / 2.6).clamp(0.0, 1.0);
    0.06 + 0.12 * k * k * (3.0 - 2.0 * k)
}

fn mix(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * k,
        a[1] + (b[1] - a[1]) * k,
        a[2] + (b[2] - a[2]) * k,
    ]
}

/// A stone cut open, on its torn card: each ring a layer of torn paper laid on the last, white paper
/// for white ice, tracing paper for clear (the card's colour shows through it, and it shines). Its outer
/// ring, if freshly torn, is still being laid down: larger, lifted off the stone, its shadow further off.
pub fn stone(p: &mut Painter, v: &View, s: &Piece) {
    let c = v.px(s.at);
    let k = (PT_PER_CM * s.scale * v.ppp) as f32;
    let rings = s.rings.all();
    let shown = s.upto.clamp(1, s.rings.n);
    let outer = rings[rings.len() - 1].r;
    let lumps = paper::Lumps::of(s.seed);
    let a = s.alpha;
    let sh = (1.4 * v.ppp) as f32;
    let card_r = outer * k + (2.6 * v.ppp * s.scale.sqrt().max(1.0)) as f32;
    let mut card = paper::Piece::round(c, card_r, lumpy(outer) * 0.8, 99);
    card.squash = [1.0, 0.86 + 0.1 * paper::hash(s.seed ^ 0x5a)];
    paper::lay(p, &lumps, &card, [s.card[0], s.card[1], s.card[2], a], sh);
    let last = rings.len() - 1;
    let centres = off_centre(c, rings.iter().map(|r| r.r * k), s.seed);
    let squash = card.squash;
    for (i, r) in rings.iter().enumerate().rev() {
        // a ring not yet shown on the cut face is the stone's frosted outside
        let col = if i >= shown {
            FROST
        } else if r.clear {
            let t = mix(s.card, CLEAR, 0.86);
            [t[0], t[1], t[2], 1.0]
        } else {
            WHITE
        };
        let mut piece = paper::Piece::round(centres[i], r.r * k, lumpy(r.r), i as u32);
        piece.squash = squash;
        let mut shadow = sh * 0.7;
        if i == last && s.paste > 0.0 && last > 0 {
            // the new ring, still in the hand: bigger, higher, its shadow on the stone below
            let lift = s.paste * s.paste;
            piece.r *= 1.0 + 0.45 * lift;
            piece.c = [
                centres[i][0] - sh * 2.0 * lift,
                centres[i][1] - sh * 3.0 * lift,
            ];
            shadow = sh * (1.0 + 5.0 * lift);
        }
        paper::lay(
            p,
            &lumps,
            &piece,
            [col[0], col[1], col[2], col[3] * a],
            shadow,
        );
        if i < shown && r.clear && i > 0 {
            sheen(p, &lumps, &piece, rings[i - 1].r * k, a);
        }
    }
}

/// Where each layer of a stone is centred (pixels), from radii (pixels) inside out: a hailstone doesn't
/// grow evenly, so each layer sits a little off the one inside it, toward the side that caught more
/// cloud, but never so far that the one inside shows past it.
fn off_centre(
    c: [f32; 2],
    radii: impl Iterator<Item = f32>,
    seed: u32,
) -> [[f32; 2]; storm::RINGS] {
    let mut out = [c; storm::RINGS];
    let radii: Vec<f32> = radii.collect();
    // from the outside in: the outermost layer is the stone's place, each inner one is moved off it
    for i in (0..radii.len().saturating_sub(1)).rev() {
        let gap = radii[i + 1] - radii[i];
        let a = paper::hash(seed ^ (i as u32).wrapping_mul(0x9e37)) * std::f32::consts::TAU;
        let d = gap * 0.28;
        out[i] = [out[i + 1][0] + a.cos() * d, out[i + 1][1] + a.sin() * d];
    }
    out
}

/// Tracing paper's shine: a soft light along the upper left of a clear layer, between its edge and the
/// layer inside it.
fn sheen(p: &mut Painter, lumps: &paper::Lumps, piece: &paper::Piece, inner: f32, a: f32) {
    let band = piece.r - inner;
    if band < 2.5 {
        return;
    }
    let mid = (inner + band * 0.5) / piece.r;
    let w = (band * 0.18).clamp(0.6, 3.0);
    for j in 0..6 {
        let t0 = 3.55 + j as f32 * 0.13;
        let e0 = piece.edge(lumps, t0);
        let e1 = piece.edge(lumps, t0 + 0.11);
        p.line(
            [piece.c[0] + e0[0] * mid, piece.c[1] + e0[1] * mid],
            [piece.c[0] + e1[0] * mid, piece.c[1] + e1[1] * mid],
            w,
            w,
            [
                1.0,
                1.0,
                1.0,
                0.45 * a * (1.0 - (j as f32 - 2.5).abs() / 3.5),
            ],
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
        if let Some(Mark {
            player,
            rings,
            seed,
        }) = &s.marks[i]
        {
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
                    seed: *seed,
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
    /// Seconds since the round began and since the stone reached its size on the chart; whether it is
    /// falling out of the updraft; the last touch (points) and how long ago.
    pub since_begin: f64,
    pub since_step: f64,
    pub falling: bool,
    pub touch: Option<([f64; 2], f64)>,
    pub t: f64,
}

/// How the stone is moving, drawn: falling, slivers of paper streaming up off it and the stone
/// trembling as the air lets it go; rising, a short wake under it.
fn motion(p: &mut Painter, v: &View, s: &Storm, f: &Frame, r: f64) -> [f64; 2] {
    let (at, jitter) = (f.at, f.jitter);
    let net = s.net();
    let c = v.px(at);
    let ppp = v.ppp as f32;
    if f.falling {
        let fall = (-net).clamp(4.0, 30.0);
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
        // the stone trembles as the air lets it go
        let shake = (2.0 + fall * 0.2).min(6.0);
        return [
            at[0] + (jitter * 2.7).sin() * shake,
            at[1] + (jitter * 1.9).cos() * shake * 0.4,
        ];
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
    touched(p, v, s, f);
    let card = card(s.player);
    if let Some(k) = landed {
        let to = kept.map(|pl| (v.slot(pl).0, fit(v, s)));
        if k < show::PLACED || to.is_none() {
            show::landed(p, v, s, k, f.at, card, to);
        }
        return;
    }
    let fly = fly_scale(s.rings.outer() as f64);
    let r = s.rings.outer() as f64 * PT_PER_CM * fly + 2.6;
    let at = motion(p, v, s, f, r);
    announce(p, v, s, at, r, f.since_begin);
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
    let card = if s.player.is_none() {
        mix(card, CARDS[s.next], turn(f.since_begin))
    } else {
        card
    };
    stone(
        p,
        v,
        &Piece {
            at,
            rings: &s.rings,
            card,
            scale: fly,
            alpha: 1.0,
            paste,
            upto: s.rings.n,
            seed: s.round,
        },
    );
    beside(p, v, s, at, (r, fly), f.since_step);
}

/// A round begins: the new pellet's card is lit twice in the next player's colour, then settles to a
/// tint of it until someone takes the stone (0 the cotton's own, 1 their colour).
fn turn(since: f64) -> f32 {
    const FLASHES: f64 = 2.0;
    const EACH: f64 = 0.7;
    if since < FLASHES * EACH {
        (0.5 - 0.5 * (since / EACH * std::f64::consts::TAU).cos()) as f32
    } else {
        let k = ((since - FLASHES * EACH) / 0.4).min(1.0) as f32;
        0.35 * k
    }
}

/// A round begins: a ring of the next player's colour closes in on the new pellet from the picture's
/// edges, so whoever holds the phone knows it is theirs.
fn announce(p: &mut Painter, v: &View, s: &Storm, at: [f64; 2], r: f64, since: f64) {
    const CLOSE: f64 = 1.1;
    if since > CLOSE || s.player.is_some() {
        return;
    }
    let k = since / CLOSE;
    let g = 1.0 - (1.0 - k) * (1.0 - k);
    let far = v.size[0] * 0.55;
    let rr = far + (r + 6.0 - far) * g;
    let c = CARDS[s.next];
    let w = (6.0 - 3.0 * g) * v.ppp;
    p.ring(
        v.px([at[0] + 2.0, at[1] + 3.0]),
        (rr * v.ppp) as f32,
        w as f32,
        (2.0 * v.ppp) as f32,
        [0.0, 0.0, 0.05, 0.30 * (1.0 - k as f32)],
    );
    p.ring(
        v.px(at),
        (rr * v.ppp) as f32,
        w as f32,
        0.8,
        [c[0], c[1], c[2], 1.0],
    );
}

/// Beside the stone, at its own scale, the thing on the chart it is as big as; swapped for the next as
/// it grows, the new one put down from the hand.
fn beside(p: &mut Painter, v: &View, s: &Storm, at: [f64; 2], r: (f64, f64), since: f64) {
    let (r, fly) = r;
    let (thing, d) = things::of(things::step(s.d));
    let tr = d * 0.5 * PT_PER_CM * fly;
    let side = if at[0] > v.size[0] * 0.5 { -1.0 } else { 1.0 };
    let gap = r + tr + 8.0;
    let lift = (1.0 - since / 0.45).clamp(0.0, 1.0);
    let o = [at[0] + side * gap, at[1] + tr * 0.2];
    let grow = 1.0 + 0.35 * lift * lift;
    things::draw(
        p,
        thing,
        v.px(o),
        (tr * grow * v.ppp) as f32,
        ((1.0 + 9.0 * lift) * v.ppp) as f32,
        0.96,
    );
}

/// The last touch, answered where the finger is: a ring of paper put down under it, fading.
pub fn touched(p: &mut Painter, v: &View, s: &Storm, f: &Frame) {
    let Some((at, ago)) = f.touch else {
        return;
    };
    const FADE: f64 = 0.6;
    if !(0.0..FADE).contains(&ago) {
        return;
    }
    let k = ago / FADE;
    let c = card(s.player.or(Some(s.next)));
    let r = (14.0 + 10.0 * k) * v.ppp;
    p.ring(
        v.px(at),
        r as f32,
        (2.4 * v.ppp) as f32,
        0.8,
        [c[0], c[1], c[2], 0.9 * (1.0 - k as f32)],
    );
}
