//! What is cut into the blocks for one impression: the ō-daiko and the shime, each seen by its player, with
//! its tacks or its ropes, the bachi that strike it, the rings a stroke sends across the head; along the
//! top of the ō-daiko's half the lesson's page, the phrase as a row of figures in the manner of the 1815
//! book's numbered steps (read from the right), each first printed pale in the grey block, as the
//! sensei shows it, and overprinted in the key block as you play it back.

use crate::drums::{Drum, Kind};
use crate::game::{Mark, Part, Stroke, Who, SLOTS};
use crate::glyphs::{self, Word};
use crate::print::{Block, Cut, Frame};
use std::f64::consts::{PI, TAU};

/// Where everything sits for this screen.
#[derive(Clone, Copy, Debug)]
pub struct Layout {
    pub big: Frame,
    pub small: Frame,
    /// each drum's centre (in its frame) and head radius (points)
    pub big_c: [f64; 2],
    pub big_r: f64,
    pub small_c: [f64; 2],
    pub small_r: f64,
    /// the page's row: its bottom and height, and a cell's width (in the big drum's frame)
    pub row_v: f64,
    pub row_h: f64,
    pub cell: f64,
    /// the room between the page's row and the shime's ropes (points), for Ogi's harbour
    pub gap: f64,
}

impl Layout {
    pub fn new(big: Frame, small: Frame) -> Layout {
        let [w, d] = big.size;
        let row_h = (d * 0.17).clamp(46.0, 96.0);
        let row_v = d - row_h - 4.0;
        let big_r = (w * 0.37).min((row_v - 40.0) * 0.41).max(10.0);
        let big_c = [0.0, 20.0 + big_r * 1.17];
        // the shime small beside the ō-daiko (whose heads are 50–100 cm across, Rossing): under half its width
        let [w1, d1] = small.size;
        let small_r = (w1 * 0.15).min(d1 * 0.15).min(big_r * 0.45).max(8.0);
        let small_c = [0.0, 30.0 + small_r * 1.5];
        Layout {
            big,
            small,
            big_c,
            big_r,
            small_c,
            small_r,
            row_v,
            row_h,
            cell: (w - 20.0) / SLOTS as f64,
            gap: (d1 - small_c[1] - small_r * 1.4 - 4.0).max(0.0),
        }
    }

    /// The middle of slot `i`'s cell (read from the right, as the book is).
    pub fn cell_at(&self, i: usize) -> [f64; 2] {
        let w = self.big.size[0];
        [
            w * 0.5 - 10.0 - (i as f64 + 0.5) * self.cell,
            self.row_v + self.row_h * 0.5,
        ]
    }
}

/// What the page shows now.
pub struct View<'a> {
    pub t: f64,
    pub phrase: [Option<Kind>; SLOTS],
    pub marks: [Mark; SLOTS],
    pub part: Part,
    pub slot: Option<usize>,
    pub wrong: u32,
    pub strokes: &'a [Stroke],
    /// the bar's progress 0..1
    pub progress: f64,
    /// the hide slack in the sea air (the "A dry day" switch off)
    pub damp: bool,
}

fn lerp(a: [f64; 2], b: [f64; 2], k: f64) -> [f64; 2] {
    [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k]
}

fn smooth(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Where the head ends and the rim begins, as a touch takes it (a share of the head's radius): inside,
/// don; past it, ka. A little inside the head's drawn edge, so a finger aimed at the rim's wood gets ka.
pub const KA_FROM: f64 = 0.93;
/// The rim's wooden band, where ka is struck (shares of the head's radius), and where a ka stroke lands.
const RIM: [f64; 2] = [1.08, 1.26];
pub const KA_R: f64 = 1.17;

/// The ō-daiko: the head of cowhide in the flesh block, darker at its centre where years of strokes
/// fell; two rows of tacks in the key block; outside them the barrel's rim of keyaki in the grey block
/// with its grain, where ka is struck, marked カ; the head marked ドン; the stand's legs.
pub fn big_drum(c: &mut Cut, l: &Layout) {
    let (o, r) = (l.big_c, l.big_r);
    c.disc(Block::Flesh, o, r * 0.99, 0.55);
    c.wash(Block::Flesh, o, r * 0.3, r * 0.25, 0.3);
    let band = RIM[1] - RIM[0];
    c.ring(Block::Grey, o, r * (RIM[0] + band * 0.5), r * band, 1.0);
    c.ring(Block::Key, o, r * RIM[1], 2.4, 1.0);
    c.ring(Block::Key, o, r * RIM[0], 1.2, 0.9);
    c.ring(Block::Key, o, r, 2.6, 1.0);
    for (k, rad, n) in [(0, 1.025, 40), (1, 1.06, 44)] {
        for i in 0..n {
            let a = (i as f64 + 0.5 * k as f64) / n as f64 * TAU;
            let p = [o[0] + r * rad * a.cos(), o[1] + r * rad * a.sin()];
            c.disc(Block::Key, p, (r * 0.014).clamp(1.1, 2.3), 1.0);
        }
    }
    // the words a drummer sings: ドン on the head, カ on the rim at either side
    let g = (r * 0.13).clamp(9.0, 18.0);
    glyphs::word(c, Block::Grey, Word::Don, [o[0], o[1] - r * 0.5], g, 0.9);
    let kr = r * (RIM[0] + band * 0.5);
    let kg = (r * band * 0.62).clamp(8.0, 16.0);
    for s in [-1.0, 1.0] {
        let a = PI * 0.5 + s * 1.05;
        let p = [o[0] + kr * a.cos(), o[1] + kr * a.sin()];
        // the rim's wood showing under it, the word cut out of the grey
        glyphs::word(c, Block::Key, Word::Ka, p, kg, 0.95);
    }
    // the stand's legs, behind the barrel, out toward the player
    for s in [-1.0, 1.0] {
        let a = [o[0] + s * r * 1.05, o[1] - r * 0.6];
        let b = [o[0] + s * r * 1.3, o[1] - r * 1.15];
        c.line(Block::Key, a, b, 5.0, 1.0);
        c.line(Block::Grey, a, b, 9.0, 1.0);
    }
}

/// The shime-daiko: its head of hide tight in an iron hoop, the ropes laced zig-zag round its body and
/// twisted tight in pairs, on its low stand.
pub fn small_drum(c: &mut Cut, l: &Layout) {
    let (o, r) = (l.small_c, l.small_r);
    // the stand's legs, splayed toward the player
    for s in [-1.0, 1.0] {
        let a = [o[0] + s * r * 0.8, o[1] - r * 0.9];
        let b = [o[0] + s * r * 1.25, o[1] - r * 1.55];
        c.line(Block::Grey, a, b, 6.0, 1.0);
        c.line(Block::Key, a, b, 2.0, 1.0);
    }
    c.disc(Block::Flesh, o, r * 0.98, 0.55);
    c.ring(Block::Grey, o, r * 1.17, r * 0.26, 1.0);
    c.ring(Block::Key, o, r * 1.32, 1.8, 1.0);
    c.ring(Block::Key, o, r * 1.03, 3.2, 1.0);
    c.ring(Block::Key, o, r * 0.97, 1.1, 0.8);
    let n = 12;
    let at = |a: f64, k: f64| [o[0] + r * k * a.cos(), o[1] + r * k * a.sin()];
    for i in 0..n {
        let a0 = i as f64 / n as f64 * TAU;
        let a1 = (i as f64 + 0.5) / n as f64 * TAU;
        let a2 = (i as f64 + 1.0) / n as f64 * TAU;
        c.line(Block::Key, at(a0, 1.06), at(a1, 1.3), 2.0, 1.0);
        c.line(Block::Key, at(a1, 1.3), at(a2, 1.06), 2.0, 1.0);
        // the two ropes of each V twisted together halfway, the tightening
        let k = 1.06 + 0.24 * 0.6;
        c.line(
            Block::Key,
            at(a0 + (a1 - a0) * 0.6, k),
            at(a1 + (a2 - a1) * 0.4, k),
            1.8,
            1.0,
        );
    }
}

/// A bachi held from the player's edge: its tip where it struck, lifting back to rest.
fn bachi(c: &mut Cut, grip: [f64; 2], tip: [f64; 2], width: f64, ink: f32) {
    let d = [tip[0] - grip[0], tip[1] - grip[1]];
    let len = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-6);
    let n = [-d[1] / len * width * 0.5, d[0] / len * width * 0.5];
    c.line(Block::Grey, grip, tip, width, ink);
    for s in [-1.0, 1.0] {
        let a = [grip[0] + n[0] * s, grip[1] + n[1] * s];
        let b = [tip[0] + n[0] * s * 0.85, tip[1] + n[1] * s * 0.85];
        c.line(Block::Key, a, b, 1.5, ink);
    }
    c.ring(Block::Key, tip, width * 0.45, 1.3, ink);
    // the hand round it, the sleeve going off the page
    c.disc(Block::Flesh, grip, width * 1.25, ink);
    c.ring(Block::Key, grip, width * 1.25, 1.4, ink);
    let back = [
        grip[0] - d[0] / len * width * 4.0,
        grip[1] - d[1] / len * width * 4.0,
    ];
    for s in [-1.0, 1.0] {
        let a = [grip[0] + n[0] * s * 2.6, grip[1] + n[1] * s * 2.6];
        let b = [back[0] + n[0] * s * 3.4, back[1] + n[1] * s * 3.4];
        c.brush(Block::Key, a, b, 2.2, ink);
    }
    c.line(Block::Grey, grip, back, width * 4.4, ink);
}

/// Where a hand's bachi is: its last stroke's spot, lifting back to rest over a quarter second.
fn tip_of(
    strokes: &[Stroke],
    (drum, hand): (Drum, u8),
    players: &[Who],
    t: f64,
    rest: [f64; 2],
    (centre, r): ([f64; 2], f64),
) -> ([f64; 2], f64) {
    let last = strokes
        .iter()
        .rev()
        .find(|s| s.drum == drum && s.hand == hand && players.contains(&s.who) && s.at <= t);
    let Some(s) = last else {
        return (rest, 1.0);
    };
    let hit = landed(s, centre, r);
    // a stroke pressed dead: the bachi held on the head, muting it, before it lifts
    let age = t - s.at - if s.dead { 0.6 } else { 0.0 };
    let k = smooth((age - 0.03) / 0.22);
    (lerp(hit, rest, k), k)
}

/// Where a stroke landed (points, in the drum's frame): on the head where it was struck, or for ka on the
/// rim's wood.
fn landed(s: &Stroke, centre: [f64; 2], r: f64) -> [f64; 2] {
    let k = match s.kind {
        Kind::Don => r,
        Kind::Ka => {
            let d = ((s.spot[0] * s.spot[0] + s.spot[1] * s.spot[1]) as f64).sqrt();
            r * KA_R / d.max(1e-6)
        }
    };
    [
        centre[0] + s.spot[0] as f64 * k,
        centre[1] + s.spot[1] as f64 * k,
    ]
}

/// How long a stroke's rings take to cross the head and fade (s).
const RING: f64 = 0.85;

/// The rings a stroke sends across the head, and the short lines of its force round the bachi's tip.
fn rings(c: &mut Cut, strokes: &[Stroke], drum: Drum, t: f64, centre: [f64; 2], r: f64) {
    for s in strokes.iter().filter(|s| s.drum == drum && s.at <= t) {
        let age = t - s.at;
        if age > RING {
            continue;
        }
        let b = if s.who == Who::Sensei {
            Block::Grey
        } else {
            Block::Key
        };
        let at = landed(s, centre, r);
        let k = age / RING;
        let fade = ((1.0 - k) * (0.4 + 0.6 * s.vel as f64)) as f32;
        if s.dead {
            c.wash(Block::Grey, at, r * 0.1, r * 0.06, 0.6 * fade);
            continue;
        }
        if s.kind == Kind::Don {
            // the hide pressed in where the bachi came down, a grey dent that fills back out
            c.wash(Block::Grey, at, r * 0.07, r * 0.06, 0.7 * fade);
        }
        match s.kind {
            Kind::Don => {
                for j in 0..2 {
                    let rr = r * (0.08 + 0.62 * (k + 0.18 * j as f64).min(1.0));
                    c.ring(b, at, rr, 1.3, fade * if j == 0 { 0.85 } else { 0.5 });
                }
            }
            Kind::Ka => {
                let a = (s.spot[1] as f64).atan2(s.spot[0] as f64);
                let spread = 0.32 + 0.55 * k;
                c.arc(b, centre, r * KA_R, [a - spread, a + spread], 3.4, fade);
                c.arc(
                    b,
                    centre,
                    r * (KA_R + 0.1 + 0.06 * k),
                    [a - spread * 0.6, a + spread * 0.6],
                    1.2,
                    fade * 0.6,
                );
            }
        }
        if age < 0.12 {
            // the strike's force, as a few short lines thrown out round it
            for j in 0..5 {
                let a = j as f64 / 5.0 * TAU + s.at * 3.1;
                let r0 = r * 0.1 + age * r * 0.6;
                let p0 = [at[0] + r0 * a.cos(), at[1] + r0 * a.sin()];
                let p1 = [
                    at[0] + (r0 + r * 0.08) * a.cos(),
                    at[1] + (r0 + r * 0.08) * a.sin(),
                ];
                c.line(b, p0, p1, 1.4, 0.9 * (1.0 - age as f32 / 0.12));
            }
        }
    }
}

/// A hide slack in damp air, stippled where the moisture sits in it.
fn damp(c: &mut Cut, o: [f64; 2], r: f64) {
    let mut k = 0x9E37_79B9u64;
    for _ in 0..140 {
        k ^= k << 13;
        k ^= k >> 7;
        k ^= k << 17;
        let a = (k % 6283) as f64 / 1000.0;
        let d = r * 0.92 * (((k >> 20) % 1000) as f64 / 1000.0).sqrt();
        c.disc(
            Block::Grey,
            [o[0] + d * a.cos(), o[1] + d * a.sin()],
            1.1 + (k >> 40) as f64 % 3.0 * 0.5,
            1.0,
        );
    }
}

/// The big drum's half: the drum, the rings, both bachi.
pub fn big_half(c: &mut Cut, l: &Layout, v: &View) {
    big_drum(c, l);
    if v.damp {
        damp(c, l.big_c, l.big_r);
    }
    rings(c, v.strokes, Drum::Odaiko, v.t, l.big_c, l.big_r);
    let r = l.big_r;
    let w = l.big.size[0];
    for hand in 0..2u8 {
        let s = if hand == 0 { 1.0 } else { -1.0 };
        let grip = [s * (w * 0.36).min(r * 1.2), -4.0];
        let rest = [l.big_c[0] + s * r * 0.5, l.big_c[1] - r * 0.62];
        let (tip, _) = tip_of(
            v.strokes,
            (Drum::Odaiko, hand),
            &[Who::You, Who::Ghost],
            v.t,
            rest,
            (l.big_c, r),
        );
        bachi(c, grip, tip, (r * 0.07).clamp(5.0, 11.0), 1.0);
    }
}

/// The shime's half: the drum, its rings, its thinner bachi.
pub fn small_half(c: &mut Cut, l: &Layout, v: &View) {
    small_drum(c, l);
    if v.damp {
        damp(c, l.small_c, l.small_r);
    }
    rings(c, v.strokes, Drum::Shime, v.t, l.small_c, l.small_r);
    let r = l.small_r;
    for hand in 0..2u8 {
        let s = if hand == 0 { 1.0 } else { -1.0 };
        let grip = [s * r * 1.05, -4.0];
        let rest = [l.small_c[0] + s * r * 0.45, l.small_c[1] - r * 0.75];
        let (tip, _) = tip_of(
            v.strokes,
            (Drum::Shime, hand),
            &[Who::Ji, Who::Friend],
            v.t,
            rest,
            (l.small_c, r),
        );
        bachi(c, grip, tip, (r * 0.055).clamp(3.5, 7.0), 1.0);
    }
}

/// Ogi's harbour over the page's row, as the book's margins hold a scene: Sado's hills, a pine on the
/// headland, the sea in rows of seigaiha waves, and a tub boat (tarai-bune) with its rower.
pub fn ogi(c: &mut Cut, l: &Layout, t: f64) {
    let w = l.big.size[0];
    let h = (l.gap - 16.0).min(150.0);
    if h < 24.0 {
        return;
    }
    // above the row, room first for the seals and the blots
    let v0 = l.row_v + l.row_h + 22.0;
    let sea = v0 + h * 0.42;
    // the hills behind, a pale tint with a line along their ridge
    let ridge = |u: f64| {
        sea + h * (0.18 + 0.2 * (u / w * 5.0 + 1.0).sin().abs() + 0.12 * (u / w * 11.0).cos())
    };
    let n = 28;
    for i in 0..n {
        let u0 = -w * 0.5 + w * i as f64 / n as f64;
        let u1 = u0 + w / n as f64;
        let (a, b) = ([u0, ridge(u0)], [u1, ridge(u1)]);
        c.line(Block::Key, a, b, 1.1, 0.9);
        let mid = (u0 + u1) * 0.5;
        let top = ridge(mid);
        c.line(
            Block::Grey,
            [mid, sea + 1.0],
            [mid, top - 1.5],
            w / n as f64 + 1.5,
            1.0,
        );
    }
    // the sea: rows of seigaiha, the rows nearer bigger
    let mut v = sea - 1.0;
    let mut s = 6.0;
    let mut row = 0;
    while v > v0 + 2.0 {
        let off = if row % 2 == 0 { 0.0 } else { s };
        let mut u = -w * 0.5 - s + off;
        while u < w * 0.5 + s {
            for k in 0..3 {
                let rr = s * (1.0 - 0.3 * k as f64);
                let b = if k == 0 { Block::Key } else { Block::Grey };
                c.arc(b, [u, v], rr, [0.0, PI], 0.7, 1.0);
            }
            u += s * 2.0;
        }
        v -= s * 0.75;
        s *= 1.1;
        row += 1;
    }
    c.line(Block::Key, [-w * 0.5, sea], [w * 0.5, sea], 1.0, 0.8);
    pine(c, [-w * 0.5 + 16.0, sea - 2.0], h);
    let bc = [w * 0.24, v0 + h * 0.2 + (t * 1.3).cos() * 0.8];
    tub_boat(c, bc, t);
}

/// A black pine (kuromatsu) leaning out from the headland, as the coast's pines grow and Hokusai drew
/// them: a crooked trunk, and the needles in flat tiers, each a grey pad edged above with short strokes.
fn pine(c: &mut Cut, foot: [f64; 2], h: f64) {
    let k = (h / 90.0).clamp(0.6, 1.4);
    let p = |x: f64, y: f64| [foot[0] + x * k, foot[1] + y * k];
    // the trunk: three crooked lengths, thinning, leaning out over the water
    let joints = [p(0.0, 0.0), p(9.0, 18.0), p(5.0, 34.0), p(19.0, 50.0)];
    for (n, w) in joints.windows(2).zip([4.2, 3.4, 2.6]) {
        c.line(Block::Grey, n[0], n[1], w * k + 2.0, 1.0);
        c.brush(Block::Key, n[0], n[1], w * k * 0.5, 1.0);
    }
    // branches out to the tiers
    let tiers = [
        (p(19.0, 50.0), 15.0, 5.0),
        (p(-2.0, 37.0), 11.0, 4.0),
        (p(24.0, 30.0), 12.0, 4.0),
        (p(4.0, 22.0), 9.0, 3.5),
    ];
    for &(at, half, thick) in &tiers {
        let from = [at[0] * 0.5 + joints[2][0] * 0.5, at[1] - 2.0 * k];
        c.line(
            Block::Key,
            from,
            [at[0], at[1] - thick * 0.3 * k],
            1.2 * k,
            1.0,
        );
        let (hw, th) = (half * k, thick * k);
        // the pad: a dark mass of needles in the key block, flat underneath, its top a fringe of tufts
        c.line(
            Block::Key,
            [at[0] - hw * 0.85, at[1]],
            [at[0] + hw * 0.85, at[1]],
            th,
            1.0,
        );
        let n = (hw / 2.0).ceil() as usize;
        for i in 0..=n {
            let x = -hw + 2.0 * hw * i as f64 / n as f64;
            let dome = th * (0.3 + 0.7 * (1.0 - (x / hw).powi(2)).max(0.0));
            let base = [at[0] + x * 0.85, at[1]];
            let tip = [at[0] + x, at[1] + dome + 1.2 * k];
            c.line(Block::Key, base, tip, 1.0, 1.0);
            let under = [at[0] + x * 0.95, at[1] - th * 0.55 - 0.8 * k];
            c.line(Block::Key, base, under, 0.8, 1.0);
        }
    }
}

/// Ogi's tub boat (tarai-bune), rocking a little on the swell, its rower standing with her oar.
fn tub_boat(c: &mut Cut, bc: [f64; 2], t: f64) {
    // the tub boat, rocking a little on the swell
    let rock = (t * 1.3).sin() * 0.06;
    let bw = 15.0;
    let tilt = |x: f64, y: f64| {
        [
            bc[0] + x * rock.cos() - y * rock.sin(),
            bc[1] + x * rock.sin() + y * rock.cos(),
        ]
    };
    c.line(Block::Grey, tilt(-bw, 0.0), tilt(bw, 0.0), 7.0, 1.0);
    c.line(
        Block::Key,
        tilt(-bw - 3.0, 3.5),
        tilt(bw + 3.0, 3.5),
        1.2,
        1.0,
    );
    c.line(Block::Key, tilt(-bw, -3.5), tilt(bw, -3.5), 1.2, 1.0);
    c.line(Block::Key, tilt(-bw - 3.0, 3.5), tilt(-bw, -3.5), 1.2, 1.0);
    c.line(Block::Key, tilt(bw + 3.0, 3.5), tilt(bw, -3.5), 1.2, 1.0);
    // the rower standing, her oar over the side
    let hip = tilt(2.0, 12.0);
    c.brush(Block::Key, tilt(0.0, 3.5), hip, 1.8, 1.0);
    c.brush(Block::Key, hip, tilt(3.0, 21.0), 1.8, 1.0);
    c.disc(Block::Flesh, tilt(3.5, 24.5), 2.6, 1.0);
    c.ring(Block::Key, tilt(3.5, 24.5), 2.6, 0.9, 1.0);
    c.line(Block::Grey, tilt(3.0, 22.5), tilt(5.5, 26.5), 3.0, 1.0);
    c.line(
        Block::Key,
        tilt(3.0, 17.0),
        tilt(-bw - 10.0, -6.0),
        1.1,
        1.0,
    );
}

/// A drummer's pose on the page, as the book draws each step anew: the stroke (None stands ready,
/// both bachi raised), and which arm strikes (the hands alternate, so the steps do).
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub kind: Option<Kind>,
    /// 0: the near arm strikes, the far one is raised; 1: the other way
    pub arm: u8,
    /// with no stroke: a rest in the phrase, upright, both bachi lowered and crossed (else stands ready)
    pub rest: bool,
}

/// The arms' places for a pose: (striking hand, its bachi's tip, other hand, its tip), in the figure's box.
fn arms(pose: Pose) -> [[f64; 2]; 4] {
    let swap = pose.arm == 1;
    match pose.kind {
        // the big stroke: one arm down on the drum's centre, the other flung up behind
        Some(Kind::Don) if !swap => [[-0.25, 0.56], [-0.42, 0.46], [0.14, 1.1], [0.34, 1.3]],
        // the other hand's don: the far arm down on the head, the near one already raised over the head
        Some(Kind::Don) => [[-0.24, 0.5], [-0.43, 0.43], [-0.06, 1.16], [-0.24, 1.36]],
        // the rim: a short stroke from the wrist, the other arm kept low at the hip
        Some(Kind::Ka) if !swap => [[-0.2, 0.7], [-0.33, 0.61], [0.16, 0.5], [0.3, 0.34]],
        // the other hand's ka: the stroke across the body, the free arm held out behind
        Some(Kind::Ka) => [[-0.1, 0.8], [-0.3, 0.64], [0.28, 0.7], [0.47, 0.75]],
        // a rest: upright, the bachi lowered and crossed in front
        None if pose.rest => [[-0.05, 0.52], [0.16, 0.36], [0.11, 0.52], [-0.1, 0.36]],
        None => [[-0.08, 1.06], [0.1, 1.24], [0.06, 1.08], [0.24, 1.2]],
    }
}

/// A drummer at a drum, small, in one of the book's poses. `full` prints the figure whole (the key block's
/// full lines, the coat's grey, the face's flesh); otherwise only its fine lines, as the step still to be
/// played.
fn figure(c: &mut Cut, base: [f64; 2], size: f64, pose: Pose, full: bool, ink: f32) {
    let at = |x: f64, y: f64| [base[0] + x * size, base[1] + y * size];
    let lw = if full { 1.0 } else { 0.55 };
    // a rest is printed in the grey block alone: no stroke to cut in black
    let k = if pose.rest { Block::Grey } else { Block::Key };
    // the body leans into a don, stands up for a ka
    let lean = match pose.kind {
        Some(Kind::Don) if pose.arm == 1 => -0.1,
        Some(Kind::Don) => -0.07,
        Some(Kind::Ka) => 0.0,
        None if pose.rest => 0.03,
        None => 0.02,
    };
    // the drum at the figure's left on its low stand, its head toward them
    let drum = at(-0.44, 0.44);
    if full {
        c.disc(Block::Grey, drum, size * 0.19, ink);
    }
    c.ring(k, drum, size * 0.19, 1.3 * lw, ink);
    c.ring(k, drum, size * 0.15, 0.7 * lw, ink);
    c.line(k, at(-0.58, 0.0), at(-0.5, 0.27), 1.2 * lw, ink);
    c.line(k, at(-0.3, 0.0), at(-0.38, 0.27), 1.2 * lw, ink);
    // the legs in their tight trousers, wide and low for a don: hip, knee, foot
    let wide = match pose.kind {
        Some(Kind::Don) => 1.0,
        Some(Kind::Ka) => 0.8,
        None if pose.rest => 0.6,
        None => 0.75,
    };
    let hip = at(0.07, 0.4 - 0.03 * wide);
    let (kf, ff) = (at(0.07 - 0.19 * wide, 0.24), at(0.07 - 0.25 * wide, 0.02));
    let (kb, fb) = (at(0.07 + 0.23 * wide, 0.2), at(0.07 + 0.29 * wide, 0.02));
    for (a, b) in [(hip, kf), (kf, ff), (hip, kb), (kb, fb)] {
        c.brush(k, a, b, 2.6 * lw, ink);
    }
    c.line(k, ff, [ff[0] - 0.09 * size, ff[1]], 1.4 * lw, ink);
    c.line(k, fb, [fb[0] + 0.08 * size, fb[1]], 1.4 * lw, ink);
    // the happi coat: its body tinted, its edges in the key block
    let sh = at(lean, 0.74);
    let hem = [at(-0.1, 0.36), at(0.2, 0.38)];
    if full {
        c.line(
            Block::Grey,
            at(0.04, 0.42),
            at(0.01 + lean, 0.7),
            size * 0.2,
            ink,
        );
    }
    c.brush(k, at(-0.08 + lean, 0.72), hem[0], 1.8 * lw, ink);
    c.brush(k, at(0.1 + lean, 0.73), hem[1], 1.8 * lw, ink);
    c.line(k, hem[0], hem[1], 1.3 * lw, ink);
    c.line(k, at(-0.04 + lean, 0.72), at(0.06, 0.56), 0.9 * lw, ink);
    // the head: its shape, the hair, the hachimaki tied with its tails flying
    let hx = -0.03 + lean * 1.3;
    let head = at(hx, 0.86);
    if full {
        c.disc(Block::Flesh, head, size * 0.07, ink);
    }
    c.arc(k, head, size * 0.07, [-2.4, 2.0], 1.1 * lw, ink);
    c.arc(k, head, size * 0.055, [0.3, 2.6], 2.2 * lw, ink);
    c.line(k, at(hx - 0.06, 0.88), at(hx + 0.07, 0.9), 1.4 * lw, ink);
    c.brush(k, at(hx + 0.07, 0.9), at(hx + 0.2, 0.97), 1.6 * lw, ink);
    c.brush(k, at(hx + 0.07, 0.89), at(hx + 0.19, 0.85), 1.6 * lw, ink);
    // the arms in their wide sleeves, and the bachi as the pose has them: the far arm first
    let [h0, t0, h1, t1] = arms(pose);
    for (hand, tip, near) in [(h1, t1, false), (h0, t0, true)] {
        let (hand, tip) = (at(hand[0], hand[1]), at(tip[0], tip[1]));
        let elbow = lerp(sh, hand, 0.5);
        let bend = if near { -0.07 } else { 0.06 };
        let elbow = [elbow[0] + 0.05 * size, elbow[1] + bend * size];
        if full {
            c.line(Block::Grey, sh, elbow, size * 0.1, ink);
        }
        c.brush(k, sh, elbow, 2.4 * lw, ink);
        c.brush(k, elbow, hand, 2.0 * lw, ink);
        c.line(k, hand, tip, 2.2 * lw, ink);
        c.disc(k, hand, 1.6 * lw, ink);
    }
}

/// A cell of the row holding a stroke: its figure (printed whole once played), the word sung for it
/// under the cell at `word_at`, and a blot over it once it has gone wrong.
#[allow(clippy::too_many_arguments)] // the cell's place, size and glyph come from the row's one layout
fn stroke_cell(
    c: &mut Cut,
    v: &View,
    i: usize,
    k: Kind,
    arm: u8,
    (base, size): ([f64; 2], f64),
    word_at: [f64; 2],
    glyph: f64,
) {
    let played = (v.marks[i] == Mark::Hit && v.part == Part::Answer)
        || (v.part == Part::Call && v.slot.is_some_and(|s| s >= i));
    let pose = Pose {
        kind: Some(k),
        arm,
        rest: false,
    };
    figure(c, base, size, pose, played, 1.0);
    let w = if k == Kind::Don { Word::Don } else { Word::Ka };
    let b = if played { Block::Key } else { Block::Grey };
    glyphs::word(c, b, w, word_at, glyph, 1.0);
    // a step gone by unplayed is spoiled as soon as its window has closed (the next slot sounding)
    let gone = v.marks[i] == Mark::Open && v.slot.is_some_and(|s| s > i);
    let spoiled = matches!(v.marks[i], Mark::Missed | Mark::Wrong) || gone;
    if spoiled && v.part == Part::Answer {
        // ink dropped over the figure's drum, a smear run off it
        let d = [base[0] - 0.44 * size, base[1] + 0.44 * size];
        c.wash(Block::Key, d, size * 0.17, size * 0.07, 0.85);
        c.brush(
            Block::Key,
            [d[0] + size * 0.1, d[1] - size * 0.05],
            [d[0] + size * 0.55, d[1] - size * 0.3],
            size * 0.06,
            0.7,
        );
    }
}

/// The page's row: ruled cells read from the right, a figure for each stroke of the phrase, a dot for each
/// rest, the slot sounding now marked above.
pub fn row(c: &mut Cut, l: &Layout, v: &View) {
    let w = l.big.size[0];
    let (y0, y1) = (l.row_v, l.row_v + l.row_h);
    let (x0, x1) = (-w * 0.5 + 10.0, w * 0.5 - 10.0);
    c.line(Block::Key, [x0, y0], [x1, y0], 1.3, 1.0);
    c.line(Block::Key, [x0, y1], [x1, y1], 1.3, 1.0);
    for i in 0..=SLOTS {
        let x = x1 - i as f64 * l.cell;
        let heavy = i % 4 == 0;
        c.line(
            Block::Key,
            [x, y0],
            [x, y1],
            if heavy { 1.3 } else { 0.7 },
            if heavy { 1.0 } else { 0.6 },
        );
    }
    let size = (l.row_h * 0.74).min(l.cell * 1.0);
    let showing = !matches!(v.part, Part::Rest | Part::Oroshi);
    let mut arm = 0u8;
    let glyph = (l.cell * 0.17).clamp(5.0, 8.0);
    for i in 0..SLOTS {
        let m = l.cell_at(i);
        let base = [m[0] + size * 0.12, y0 + l.row_h * 0.06];
        // each step numbered at its cell's top right, as the book numbers its steps
        let num = [m[0] + l.cell * 0.5 - glyph * 0.9, y1 - glyph * 0.9];
        glyphs::number(c, Block::Key, i + 1, num, glyph, 0.9);
        match v.phrase[i] {
            Some(k) if showing => {
                stroke_cell(
                    c,
                    v,
                    i,
                    k,
                    arm,
                    (base, size),
                    [m[0], y0 - glyph * 1.25],
                    glyph,
                );
                arm ^= 1;
            }
            _ if showing => {
                // a rest in the phrase: the drummer upright in grey, the bachi down, and the book's dot
                let pose = Pose {
                    kind: None,
                    arm: 0,
                    rest: true,
                };
                figure(c, base, size, pose, false, 0.9);
                c.disc(Block::Key, [m[0], y0 + l.row_h * 0.3], 1.6, 0.8);
            }
            _ => {
                let pose = Pose {
                    kind: None,
                    arm: (i % 2) as u8,
                    rest: false,
                };
                figure(c, base, size, pose, false, 1.0);
            }
        }
    }
    if let Some(i) = v.slot {
        let m = l.cell_at(i);
        let b = if v.part == Part::Answer {
            Block::Key
        } else {
            Block::Grey
        };
        let y = y1 + 3.5;
        c.line(b, [m[0] - 4.0, y + 2.5], [m[0], y - 1.0], 1.4, 1.0);
        c.line(b, [m[0] + 4.0, y + 2.5], [m[0], y - 1.0], 1.4, 1.0);
    }
    // the answers gone wrong, as blots in the left margin
    for k in 0..v.wrong.min(3) {
        let p = [x0 + 4.0 + k as f64 * 9.0, y1 + 10.0];
        c.wash(Block::Key, p, 3.4, 1.4, 0.95);
    }
    let _ = v.progress;
}
