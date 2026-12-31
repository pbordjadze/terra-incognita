//! The cels: what moves, inked and painted again for every drawing, laid in levels over the board as an
//! animation camera's stand holds them. The far level is the other kites over the city and the birds; the
//! middle is the two fliers on their roofs and the score; the top is the two fighting kites on their lines.

use crate::pen::{local, rgb, Pen};
use crate::sky::{World, SEG};

/// Each player's colour: their kurta, their kite's paper, their score's kites, all one dye (rani pink,
/// saffron); the kite's small patch and tail in cream; their manja dyed a darker shade of the same.
pub const PAPER: [[f32; 4]; 2] = [rgb(222, 48, 120), rgb(246, 150, 22)];
pub const MARK: [[f32; 4]; 2] = [rgb(250, 238, 216), rgb(250, 238, 216)];
pub const MANJA: [[f32; 4]; 2] = [rgb(160, 22, 78), rgb(176, 86, 8)];
const KURTA: [[f32; 4]; 2] = PAPER;
/// The fighting kites' spine (points).
pub const KITE: f64 = 70.0;
const SKIN: [f32; 4] = rgb(150, 92, 60);
const HAIR: [f32; 4] = rgb(34, 24, 22);
const CAP: [[f32; 4]; 2] = [rgb(244, 240, 228), rgb(70, 52, 130)];
pub const BAMBOO: [f32; 4] = rgb(120, 82, 40);

/// A kite as a drawing shows it.
#[derive(Clone, Copy, Debug, Default)]
pub struct KitePose {
    pub p: [f64; 2],
    pub nose: f64,
    pub free: bool,
    /// Seconds since it was cut (when free).
    pub age: f64,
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
    /// Seconds since this flier's last round won (or the match).
    pub joy: f64,
    /// The match is theirs.
    pub champion: bool,
    /// Seconds since this flier lost (their round lost, or the match): they slump and haul in the limp
    /// line. None: not lost.
    pub gloom: Option<f64>,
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
    /// Seconds since each seat's newest score kite went up.
    pub filled: [f64; 2],
    /// The last cut's puff of glass and paper.
    pub puff: Option<Puff>,
    /// Each half's thumb (world), when one is down.
    pub grips: [Option<[f64; 2]>; 2],
    /// How plainly each half asks to be held (0..1): no one's thumb is on it.
    pub cue: [f64; 2],
    /// The match won: by whom, and how long ago.
    pub party: Option<(usize, f64)>,
}

/// A line parting: where, how long ago, and whose.
#[derive(Clone, Copy, Debug)]
pub struct Puff {
    pub at: [f64; 2],
    pub age: f64,
    pub seat: usize,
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
            filled: [9.0; 2],
            puff: None,
            grips: [None; 2],
            cue: [0.0; 2],
            party: None,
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
    // a round patch (a chand) of the second colour pasted on it, small, so the paper's dye leads
    let c = q(0.0, 0.2);
    let mut disc = [[0.0; 2]; 10];
    for (i, d) in disc.iter_mut().enumerate() {
        let a = i as f64 / 10.0 * std::f64::consts::TAU;
        *d = local(c, right, up, a.cos() * s * 0.12, a.sin() * s * 0.12);
    }
    p.paint(&disc, mark);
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
pub fn far(p: &mut Pen, w: &World, d: &Drawing) {
    let (t, calm) = (d.t, d.calm);
    p.boil = 0.25;
    // the neighbours' kites, in every colour but the two players' own
    let colours = [
        (rgb(60, 120, 168), rgb(240, 240, 230)),
        (rgb(112, 76, 150), rgb(236, 230, 214)),
        (rgb(236, 234, 222), rgb(52, 110, 160)),
        (rgb(58, 132, 92), rgb(240, 236, 220)),
        (rgb(84, 80, 130), rgb(200, 220, 236)),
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
    // the black kites over the city, circling on a thermal; a line parting near them scatters them, and
    // they come back to it
    for k in 0..4 {
        let a = t * 0.35 + k as f64 * 1.6;
        let c = [
            w.across * (0.25 + 0.17 * k as f64),
            w.deep * (0.44 + 0.04 * k as f64),
        ];
        let mut at = [c[0] + 46.0 * a.cos(), c[1] + 20.0 * a.sin()];
        let mut heading = a + std::f64::consts::FRAC_PI_2;
        let mut flap = t * 3.0 + k as f64;
        if let Some(puff) = d.puff.filter(|p| p.age < 4.0) {
            let off = [at[0] - puff.at[0], at[1] - puff.at[1]];
            let r = off[0].hypot(off[1]).max(20.0);
            // out fast, then a slow drift home
            let e = (puff.age * 5.0).min(1.0) * (1.0 - (puff.age / 4.0)).powi(2);
            let push = 150.0 * e;
            at = [at[0] + off[0] / r * push, at[1] + off[1] / r * push];
            if puff.age < 2.0 {
                heading = off[0].atan2(off[1]);
                flap = t * 14.0 + k as f64;
            }
        }
        bird(p, at, heading, flap);
    }
}

/// The far level's last: the neighbours' kites over the match's winner.
pub fn far_party(p: &mut Pen, w: &World, d: &Drawing) {
    if let Some((seat, age)) = d.party {
        crate::beat::party(p, w, seat, age);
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
        let won = d.tally[seat].iter().filter(|m| m.1).count();
        for (j, &(at, filled)) in d.tally[seat].iter().enumerate() {
            let nose = if seat == 0 { 0.0 } else { std::f64::consts::PI };
            // a fresh kite for each round won, leaning on the parapet; the rounds to come, blank paper.
            // The one just won lands with a bounce.
            if filled {
                let age = if j + 1 == won { d.filled[seat] } else { 9.0 };
                let k = if age < 0.15 {
                    age / 0.15 * 1.9
                } else {
                    1.0 + 0.9 * (-(age - 0.15) * 5.0).exp()
                };
                let sway = 0.15 + 0.4 * (-(age * 3.0)).exp() * (age * 16.0).sin();
                patang(p, at, nose + sway, TALLY * k, PAPER[seat], MARK[seat], 1.3);
            } else {
                let blank = rgb(246, 240, 226);
                patang(p, at, nose + 0.15, TALLY, blank, blank, 1.0);
            }
        }
    }
}

/// The score's kites on the parapet (spine, points).
pub const TALLY: f64 = 36.0;

/// Where on their roof (shares of across) the flier stands and their helper.
const STANDS: f64 = 0.5;
const HELPER: f64 = 0.71;

/// How high a happy flier hops (points).
fn hop(f: &Flier) -> f64 {
    if f.champion {
        10.0 * (f.joy * 7.0).sin().abs()
    } else if f.cheer > 0.0 {
        9.0 * (f.joy * 9.0).sin().abs() * (-f.joy * 1.2).exp()
    } else {
        0.0
    }
}

fn flier(p: &mut Pen, w: &World, seat: usize, f: &Flier) {
    let x0 = w.across * STANDS;
    let hy = hop(f);
    let q = |x: f64, y: f64| w.of_seat(seat, [x, y + hy]);
    let lean = if f.held { 2.5 } else { 0.0 };
    // a loser's shoulders drop and their head hangs
    let slump = f.gloom.map_or(0.0, |g| (g / 0.3).min(1.0));
    let sh = w.deep * 0.082 - 10.0 * slump;
    helper(p, w, seat, f);
    // the kurta, from behind, cut off by the screen's edge, its shoulders rounded
    let body = [
        q(x0 - 23.0, -4.0 - hy),
        q(x0 + 23.0, -4.0 - hy),
        q(x0 + 22.0 + lean, sh - 8.0),
        q(x0 + 17.0 + lean, sh),
        q(x0 - 17.0 + lean, sh),
        q(x0 - 22.0 + lean, sh - 8.0),
    ];
    // the arms behind the body first: the one that pulls line in, or flung high for a won round
    let other = q(x0 - 17.0 + lean, sh - 4.0);
    if f.cheer > 0.0 || f.champion {
        let wave = 6.0 * (f.joy * 6.0).sin();
        let up = q(x0 - 30.0 + wave, sh + 62.0);
        arm(p, other, q(x0 - 38.0, sh + 26.0), up, KURTA[seat]);
    } else if let Some(g) = f.gloom {
        // hauling the limp line in, hand over hand, low at the chest: this hand reaches out as the other
        // comes in
        let k = (g * 5.0).sin() * 0.5 + 0.5;
        arm(
            p,
            other,
            q(x0 - 30.0, sh - 16.0),
            q(x0 - 12.0 + 10.0 * k, sh - 8.0 + 8.0 * k),
            KURTA[seat],
        );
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
    // a fold down the back
    p.line(
        q(x0 + lean * 0.5, sh - 6.0),
        q(x0 + 1.0, w.deep * 0.012),
        0.9,
    );
    let neck = q(x0 + lean, sh + 2.0);
    let head = q(x0 + lean, sh + 15.0 - 10.0 * slump);
    p.disc(neck, 6.0, SKIN, 0.0);
    // the ears either side, then the hair from behind
    p.disc(
        q(x0 + lean - 13.5, sh + 14.0 - 10.0 * slump),
        3.6,
        SKIN,
        1.0,
    );
    p.disc(
        q(x0 + lean + 13.5, sh + 14.0 - 10.0 * slump),
        3.6,
        SKIN,
        1.0,
    );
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
        let c = sh - 10.0 * slump;
        let cap = [
            q(x0 + lean - 14.0, c + 18.0),
            q(x0 + lean + 14.0, c + 18.0),
            q(x0 + lean + 11.0, c + 27.0),
            q(x0 + lean - 11.0, c + 27.0),
        ];
        p.shape(&cap, CAP[seat], 1.1);
    }
    // the line arm: up to the hand, which tugs on the beats
    let shoulder = q(x0 + 17.0 + lean, sh - 4.0);
    if let Some(g) = f.gloom {
        let k = 0.5 - (g * 5.0).sin() * 0.5;
        let hand = q(x0 + 12.0 - 10.0 * k, sh - 6.0 + 8.0 * k);
        arm(p, shoulder, q(x0 + 30.0, sh - 14.0), hand, KURTA[seat]);
    } else {
        let elbow = q(x0 + 35.0 + lean, sh + 8.0 + f.tug * 4.0);
        arm(p, shoulder, elbow, f.hand, KURTA[seat]);
    }
}

/// The helper who holds the spool (the charkhi) beside the flier: a small child, the spool on its two
/// handles turning as line runs off it or back; for a won match, the spool held up high.
fn helper(p: &mut Pen, w: &World, seat: usize, f: &Flier) {
    let x0 = w.across * HELPER;
    let hy = if f.champion { hop(f) * 0.8 } else { 0.0 };
    let q = |x: f64, y: f64| w.of_seat(seat, [x, y + hy]);
    let sh = w.deep * 0.05;
    let shirt = rgb(240, 232, 214);
    let body = [
        q(x0 - 13.0, -4.0 - hy),
        q(x0 + 13.0, -4.0 - hy),
        q(x0 + 11.0, sh),
        q(x0 - 11.0, sh),
    ];
    p.shape(&body, shirt, 1.1);
    p.disc(q(x0, sh + 10.0), 10.0, HAIR, 1.1);
    // the spool, held up in front at the chest (overhead for a won match): seen end on, its rim and
    // spokes turning
    let c = if f.champion {
        q(x0 - 6.0, sh + 40.0)
    } else {
        q(x0 - 20.0, sh + 8.0)
    };
    p.disc(c, 9.0, BAMBOO, 1.0);
    p.disc(c, 6.0, MANJA[seat], 0.0);
    for k in 0..4 {
        let a = f.spool + k as f64 * std::f64::consts::FRAC_PI_2;
        p.line(c, [c[0] + a.cos() * 9.0, c[1] + a.sin() * 9.0], 0.9);
    }
    arm(p, q(x0 - 9.0, sh - 4.0), q(x0 - 14.0, sh - 10.0), c, shirt);
    if f.champion {
        arm(p, q(x0 + 9.0, sh - 4.0), q(x0 + 6.0, sh + 22.0), c, shirt);
    }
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
pub fn fight(p: &mut Pen, w: &World, d: &Drawing) {
    p.boil = 0.35;
    crate::beat::ties(p, w, d);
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
        if k.free {
            crate::beat::torn(p, k.p, k.nose, k.age, i);
        } else {
            // a cream margin round the paper, so two kites close together stay two
            let up = [k.nose.sin(), k.nose.cos()];
            let right = [up[1], -up[0]];
            let q = |u: f64, v: f64| local(k.p, right, up, u * KITE, v * KITE);
            p.paint(
                &[q(0.0, 0.58), q(0.6, 0.04), q(0.0, -0.58), q(-0.6, 0.04)],
                MARK[i],
            );
            patang(p, k.p, k.nose, KITE, PAPER[i], MARK[i], 1.6);
        }
    }
}
