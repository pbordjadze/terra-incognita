//! The cels: what moves, inked and painted again for every drawing, laid in levels over the board as an
//! animation camera's stand holds them. The far level is the other kites over the city and the birds; the
//! middle is the two fliers on their roofs and the score; the top is the two fighting kites on their lines.

use crate::pen::{local, rgb, Pen};
use crate::sky::{World, SEG};

/// Each player's paper and manja.
pub const PAPER: [[f32; 4]; 2] = [rgb(214, 42, 112), rgb(244, 178, 32)];
pub const MARK: [[f32; 4]; 2] = [rgb(250, 196, 48), rgb(28, 112, 72)];
pub const MANJA: [[f32; 4]; 2] = [rgb(150, 20, 60), rgb(24, 90, 52)];
const KURTA: [[f32; 4]; 2] = [rgb(226, 92, 132), rgb(236, 160, 50)];
const SKIN: [f32; 4] = rgb(150, 92, 60);
const HAIR: [f32; 4] = rgb(34, 24, 22);
const CAP: [[f32; 4]; 2] = [rgb(244, 240, 228), rgb(70, 52, 130)];
const BAMBOO: [f32; 4] = rgb(120, 82, 40);

/// A kite as a drawing shows it.
#[derive(Clone, Copy, Debug, Default)]
pub struct KitePose {
    pub p: [f64; 2],
    pub nose: f64,
    pub free: bool,
}

/// A flier as a drawing shows them: the hand where the line leaves it, and what they're doing.
#[derive(Clone, Copy, Debug, Default)]
pub struct Flier {
    pub hand: [f64; 2],
    /// 0..1: a tug on the line (the count-in's beats, a pull).
    pub tug: f64,
    /// 0..1: both arms up, the round won; -1..0: the line gone slack, the round lost.
    pub cheer: f64,
    /// Someone's finger is on this half (the flier leans in).
    pub held: bool,
    /// The spool's turn (radians).
    pub spool: f64,
}

/// One drawing: everything the cels show.
#[derive(Clone, Debug)]
pub struct Drawing {
    pub kites: [KitePose; 2],
    pub lines: [[[f64; 2]; SEG + 1]; 2],
    pub fliers: [Flier; 2],
    pub crossing: Option<[f64; 2]>,
    /// How worn each line is at the crossing (0..1).
    pub worn: [f32; 2],
    /// Each seat's score marks: where (world) and whether won.
    pub tally: [[([f64; 2], bool); 3]; 2],
    /// The film's clock at this drawing (for the far kites and birds).
    pub t: f64,
    /// The lines cut, falling from the hands, and how long they've fallen.
    pub dropped: [Option<([[f64; 2]; SEG + 1], f64)>; 2],
    /// How long the wind has been gone (0 blowing .. 1 calm a while).
    pub calm: f64,
}

impl Default for Drawing {
    fn default() -> Drawing {
        Drawing {
            kites: [KitePose::default(); 2],
            lines: [[[0.0; 2]; SEG + 1]; 2],
            fliers: [Flier::default(); 2],
            crossing: None,
            worn: [0.0; 2],
            tally: [[([0.0; 2], false); 3]; 2],
            t: 0.0,
            calm: 0.0,
            dropped: [None; 2],
        }
    }
}

/// A patang: a square of paper on its corner, a bamboo spine and bow, a little tail. `s` its spine's
/// length (points), `seat` its colours (None: a far kite, `tint` its colour).
pub fn patang(
    p: &mut Pen,
    at: [f64; 2],
    nose: f64,
    s: f64,
    paper: [f32; 4],
    mark: [f32; 4],
    ink_w: f64,
) {
    let up = [nose.sin(), nose.cos()];
    let right = [up[1], -up[0]];
    let q = |u: f64, v: f64| local(at, right, up, u * s, v * s);
    let (top, rt, bot, lt) = (q(0.0, 0.5), q(0.52, 0.04), q(0.0, -0.5), q(-0.52, 0.04));
    p.paint(&[top, rt, bot, lt], paper);
    // the upper half in the second colour, as many patang are pasted
    p.paint(&[top, rt, q(0.0, 0.04), lt], mark);
    // a round patch of the first colour on it
    let c = q(0.0, 0.2);
    let mut disc = [[0.0; 2]; 10];
    for (i, d) in disc.iter_mut().enumerate() {
        let a = i as f64 / 10.0 * std::f64::consts::TAU;
        *d = local(c, right, up, a.cos() * s * 0.11, a.sin() * s * 0.11);
    }
    p.paint(&disc, paper);
    // the tail: a small triangle pasted at the foot
    let tail = [bot, q(0.13, -0.66), q(-0.13, -0.66)];
    p.paint(&tail, mark);
    if ink_w > 0.0 {
        p.outline(&[top, rt, bot, lt], ink_w);
        p.outline(&tail, ink_w * 0.8);
        let ic = p.ink_c;
        p.ink_c = BAMBOO;
        p.line(top, bot, ink_w * 1.1);
        // the bow: a curve over the spine
        let mut prev = lt;
        for i in 1..=6 {
            let u = -0.52 + 1.04 * i as f64 / 6.0;
            let v = 0.04 + 0.14 * (1.0 - (u / 0.52) * (u / 0.52));
            let nq = q(u, v);
            p.line(prev, nq, ink_w);
            prev = nq;
        }
        p.ink_c = ic;
    }
}

/// The far level: other people's kites over the city on both sides, and black kites circling.
pub fn far(p: &mut Pen, w: &World, t: f64, calm: f64) {
    p.boil = 0.25;
    let colours = [
        (rgb(236, 120, 150), rgb(250, 230, 200)),
        (rgb(120, 70, 160), rgb(240, 200, 60)),
        (rgb(40, 120, 170), rgb(240, 240, 230)),
        (rgb(230, 90, 40), rgb(40, 60, 120)),
        (rgb(60, 150, 90), rgb(236, 120, 150)),
    ];
    for seat in 0..2 {
        for (k, &(a, b)) in colours.iter().enumerate() {
            let ph = k as f64 * 1.7 + seat as f64 * 0.9;
            let x = w.across
                * (0.1 + 0.8 * ((k as f64 * 0.23 + t * 0.012 + seat as f64 * 0.37).fract()));
            let y = w.deep * (0.215 + 0.06 * ((k * 7 % 5) as f64 / 5.0) - 0.09 * calm)
                + 4.0 * (t * 0.8 + ph).sin();
            let at = w.of_seat(seat, [x, y]);
            let nose =
                if seat == 0 { 0.0 } else { std::f64::consts::PI } + 0.35 * (t * 1.3 + ph).sin();
            let s = 7.0 + (k % 3) as f64 * 1.5;
            // its line, down to a roof out of sight
            let end = w.of_seat(seat, [x + 30.0 - k as f64 * 14.0, w.deep * 0.14]);
            p.line_c(at, end, 0.45, [0.25, 0.18, 0.2, 0.45]);
            patang(p, at, nose, s, a, b, 0.5);
        }
    }
    // the black kites over the city, circling on a thermal
    for k in 0..3 {
        let a = t * 0.35 + k as f64 * 2.1;
        let c = [
            w.across * (0.3 + 0.2 * k as f64),
            w.deep * (0.47 + 0.03 * k as f64),
        ];
        let at = [c[0] + 46.0 * a.cos(), c[1] + 20.0 * a.sin()];
        bird(p, at, a + std::f64::consts::FRAC_PI_2, t * 3.0 + k as f64);
    }
}

/// A black kite seen from below: a long-winged bird, its wings gently bent.
fn bird(p: &mut Pen, at: [f64; 2], heading: f64, flap: f64) {
    let up = [heading.sin(), heading.cos()];
    let right = [up[1], -up[0]];
    let bend = 0.15 * flap.sin();
    let q = |u: f64, v: f64| local(at, right, up, u, v);
    let c = rgb(52, 38, 34);
    p.ink_c = c;
    p.line(q(-11.0, -1.0 + bend * 8.0), q(-4.0, 2.0), 1.4);
    p.line(q(-4.0, 2.0), q(0.0, 0.0), 1.8);
    p.line(q(0.0, 0.0), q(4.0, 2.0), 1.8);
    p.line(q(4.0, 2.0), q(11.0, -1.0 + bend * 8.0), 1.4);
    p.paint(
        &[q(-1.5, -1.0), q(1.5, -1.0), q(2.0, -6.0), q(-2.0, -6.0)],
        c,
    );
    p.ink_c = INK;
}

pub const INK: [f32; 4] = rgb(40, 22, 20);

/// The middle level: each flier from behind on their roof, and the score kites on the parapet.
pub fn fliers(p: &mut Pen, w: &World, d: &Drawing) {
    p.boil = 0.3;
    for seat in 0..2 {
        flier(p, w, seat, &d.fliers[seat]);
        for &(at, won) in &d.tally[seat] {
            let nose = if seat == 0 { 0.0 } else { std::f64::consts::PI };
            // a fresh kite for each round won, leaning on the parapet; the rounds to come, blank paper
            if won {
                patang(p, at, nose + 0.15, 24.0, PAPER[seat], MARK[seat], 1.1);
            } else {
                let blank = rgb(246, 240, 226);
                patang(p, at, nose + 0.15, 24.0, blank, blank, 1.0);
            }
        }
    }
}

fn flier(p: &mut Pen, w: &World, seat: usize, f: &Flier) {
    let x0 = w.across * 0.46;
    let q = |x: f64, y: f64| w.of_seat(seat, [x, y]);
    let lean = if f.held { 2.5 } else { 0.0 };
    let sh = w.deep * 0.082;
    helper(p, w, seat, f);
    // the kurta, from behind, cut off by the screen's edge, its shoulders rounded
    let body = [
        q(x0 - 23.0, -4.0),
        q(x0 + 23.0, -4.0),
        q(x0 + 22.0 + lean, sh - 8.0),
        q(x0 + 17.0 + lean, sh),
        q(x0 - 17.0 + lean, sh),
        q(x0 - 22.0 + lean, sh - 8.0),
    ];
    // the arms behind the body first: the one that pulls line in, or both up for a won round
    let other = q(x0 - 17.0 + lean, sh - 4.0);
    if f.cheer > 0.0 {
        let up = q(x0 - 30.0, sh + 46.0 + 8.0 * f.cheer);
        arm(p, other, q(x0 - 34.0, sh + 20.0), up, KURTA[seat]);
    } else {
        let low = -f.cheer * 10.0;
        arm(
            p,
            other,
            q(x0 - 30.0 + lean, sh - 22.0 - low),
            q(x0 - 14.0 + lean, sh - 30.0 - low),
            KURTA[seat],
        );
    }
    p.shape(&body, KURTA[seat], 1.3);
    // a fold down the back, and the hem's border
    p.line(
        q(x0 + lean * 0.5, sh - 6.0),
        q(x0 + 1.0, w.deep * 0.012),
        0.9,
    );
    let neck = q(x0 + lean, sh + 2.0);
    let head = q(x0 + lean, sh + 15.0);
    p.disc(neck, 6.0, SKIN, 0.0);
    // the ears either side, then the hair from behind
    p.disc(q(x0 + lean - 13.5, sh + 14.0), 3.6, SKIN, 1.0);
    p.disc(q(x0 + lean + 13.5, sh + 14.0), 3.6, SKIN, 1.0);
    p.disc(head, 14.0, HAIR, 1.3);
    if seat == 1 {
        // a plait down her back, tied with a ribbon
        let mut prev = q(x0 + lean, sh + 4.0);
        for k in 1..5 {
            let nq = q(
                x0 + lean + if k % 2 == 0 { 1.5 } else { -1.5 },
                sh + 4.0 - k as f64 * 7.0,
            );
            p.disc(prev, 3.4, HAIR, 0.9);
            prev = nq;
        }
        p.disc(prev, 3.0, CAP[seat], 0.9);
    } else {
        // a white cap
        let cap = [
            q(x0 + lean - 14.0, sh + 18.0),
            q(x0 + lean + 14.0, sh + 18.0),
            q(x0 + lean + 11.0, sh + 27.0),
            q(x0 + lean - 11.0, sh + 27.0),
        ];
        p.shape(&cap, CAP[seat], 1.1);
    }
    // the line arm: up to the hand, which tugs on the beats
    let shoulder = q(x0 + 17.0 + lean, sh - 4.0);
    let elbow = q(x0 + 35.0 + lean, sh + 8.0 + f.tug * 4.0);
    arm(p, shoulder, elbow, f.hand, KURTA[seat]);
}

/// The helper who holds the spool (the charkhi) beside the flier: a small child, the spool on its two
/// handles turning as line runs off it or back.
fn helper(p: &mut Pen, w: &World, seat: usize, f: &Flier) {
    let x0 = w.across * 0.85;
    let q = |x: f64, y: f64| w.of_seat(seat, [x, y]);
    let sh = w.deep * 0.05;
    let body = [
        q(x0 - 13.0, -4.0),
        q(x0 + 13.0, -4.0),
        q(x0 + 11.0, sh),
        q(x0 - 11.0, sh),
    ];
    p.shape(&body, rgb(240, 232, 214), 1.1);
    p.disc(q(x0, sh + 10.0), 10.0, HAIR, 1.1);
    // the spool, held up in front at the chest: seen end on, its rim and spokes turning
    let c = q(x0 - 20.0, sh + 8.0);
    p.disc(c, 9.0, BAMBOO, 1.0);
    p.disc(c, 6.0, MANJA[seat], 0.0);
    for k in 0..4 {
        let a = f.spool + k as f64 * std::f64::consts::FRAC_PI_2;
        p.line(c, [c[0] + a.cos() * 9.0, c[1] + a.sin() * 9.0], 0.9);
    }
    arm(
        p,
        q(x0 - 9.0, sh - 4.0),
        q(x0 - 14.0, sh - 10.0),
        c,
        rgb(240, 232, 214),
    );
    // the line from the spool up to the flier's hand
    p.line_c(c, f.hand, 0.7, MANJA[seat]);
}

/// An arm in two pieces, sleeve then hand.
fn arm(p: &mut Pen, a: [f64; 2], b: [f64; 2], c: [f64; 2], sleeve: [f32; 4]) {
    let thick = |p: &mut Pen, s: [f64; 2], e: [f64; 2], r: f64, col: [f32; 4]| {
        let d = [e[0] - s[0], e[1] - s[1]];
        let l = d[0].hypot(d[1]).max(1e-6);
        let n = [-d[1] / l * r, d[0] / l * r];
        p.shape(
            &[
                [s[0] + n[0], s[1] + n[1]],
                [e[0] + n[0], e[1] + n[1]],
                [e[0] - n[0], e[1] - n[1]],
                [s[0] - n[0], s[1] - n[1]],
            ],
            col,
            1.0,
        );
    };
    thick(p, a, b, 5.0, sleeve);
    thick(p, b, c, 3.4, SKIN);
    p.disc(c, 3.6, SKIN, 1.0);
}

/// The top level: the two lines and the two kites on them, and the glass's bite where they cross.
pub fn fight(p: &mut Pen, d: &Drawing) {
    p.boil = 0.35;
    for i in 0..2 {
        let pts = &d.lines[i];
        let mut c = MANJA[i];
        if d.kites[i].free {
            c[3] = 0.7;
        }
        for j in 0..SEG {
            p.line_c(pts[j], pts[j + 1], 1.4, c);
        }
    }
    for i in 0..2 {
        if let Some((pts, age)) = &d.dropped[i] {
            let mut c = MANJA[i];
            c[3] = (1.0 - (age - 1.2) / 0.8).clamp(0.0, 1.0) as f32;
            if c[3] > 0.0 {
                for j in 0..SEG {
                    p.line_c(pts[j], pts[j + 1], 1.2, c);
                }
            }
        }
    }
    if let Some(x) = d.crossing {
        // the bite: glass glints and the worn line's frayed threads
        let worse = if d.worn[0] > d.worn[1] { 0 } else { 1 };
        let fray = d.worn[worse] as f64;
        let n = 3 + (fray * 8.0) as usize;
        for k in 0..n {
            let a = k as f64 * 2.4 + d.t * 9.0;
            let r = 3.0 + fray * 7.0 + (k % 3) as f64 * 1.5;
            let e = [x[0] + a.cos() * r, x[1] + a.sin() * r];
            p.line_c(
                x,
                e,
                0.7,
                if k % 2 == 0 {
                    rgb(255, 250, 230)
                } else {
                    MANJA[worse]
                },
            );
        }
    }
    for i in 0..2 {
        let k = &d.kites[i];
        patang(p, k.p, k.nose, 46.0, PAPER[i], MARK[i], 1.4);
    }
}
