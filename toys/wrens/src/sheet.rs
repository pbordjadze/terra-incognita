//! The sheet under the camera, as Eggeling and Niemeyer laid theirs: a black sheet of paper with shapes
//! cut out of it, lit from behind so the cuts are lines of light, and cut-outs of tin foil laid on it,
//! lit from the front. Here the foil is the bamboo and the wrens; the cuts are the song, drawn along the
//! film's diagonal, her phrases on one side and his on the other, each as its pitch goes, so that a duet
//! sung on time is one unbroken line crossing the diagonal, and a phrase missed leaves a hole.
//!
//! The layer's channels are what lies there, not colours: red the light through a cut, green the foil
//! (how much covers the paper), blue which piece of foil it is (each catches the lamp differently).

use crate::song::{contour, Plan, Slot, Song, Who};
use toy_kit::paint::Painter;

/// The diagonal across the frame, from low left to high right (shares of the width and height).
const FROM: [f64; 2] = [0.06, 0.83];
const TO: [f64; 2] = [0.94, 0.21];
/// Pitches drawn from the diagonal out to the line's height (Hz, the lowest and highest a phrase goes).
const LOW: f32 = 600.0;
const HIGH: f32 = 2400.0;

/// One straight stroke of foil.
#[derive(Clone, Copy, Debug)]
pub struct Piece {
    pub a: [f64; 2],
    pub b: [f64; 2],
    pub r: f64,
    pub facet: f32,
    /// how high up its stem (0 ground .. 1 tip): how far the air moves it
    pub up: f64,
}

/// Where everything lies for this screen.
pub struct View {
    pub w: f64,
    pub h: f64,
    pub ppp: f64,
    a: [f64; 2],
    d: [f64; 2],
    n: [f64; 2],
    len: f64,
    /// how far a phrase's line rises from the diagonal at the top of its range (px)
    pub rise: f64,
    pub bamboo: Vec<Piece>,
}

/// Where a wren sits: its feet, which way it faces, its size (px).
#[derive(Clone, Copy, Debug)]
pub struct Perch {
    pub at: [f64; 2],
    pub face: f64,
    pub s: f64,
}

/// What the camera sees of the song's time: the shared clock's time at the middle of the diagonal, and
/// how many seconds the diagonal holds.
#[derive(Clone, Copy, Debug)]
pub struct Window {
    pub mid: f64,
    pub span: f64,
}

fn rng(seed: &mut u32) -> f64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 17;
    *seed ^= *seed << 5;
    *seed as f64 / u32::MAX as f64
}

impl View {
    pub fn new(w: f64, h: f64, ppp: f64) -> View {
        let a = [FROM[0] * w, FROM[1] * h];
        let b = [TO[0] * w, TO[1] * h];
        let v = [b[0] - a[0], b[1] - a[1]];
        let len = (v[0] * v[0] + v[1] * v[1]).sqrt().max(1.0);
        let d = [v[0] / len, v[1] / len];
        let mut view = View {
            w,
            h,
            ppp,
            a,
            d,
            n: [d[1], -d[0]],
            len,
            rise: w.min(h * 0.6) * 0.2,
            bamboo: Vec::new(),
        };
        view.bamboo = view.grow();
        view
    }

    /// A point `u` of the way along the diagonal, lifted `up` px toward her side (negative: his).
    pub fn at(&self, u: f64, up: f64) -> [f64; 2] {
        [
            self.a[0] + self.d[0] * u * self.len + self.n[0] * up,
            self.a[1] + self.d[1] * u * self.len + self.n[1] * up,
        ]
    }

    /// The wrens' places: hers above the diagonal at the left, his below at the right, the first of each
    /// part nearest the middle.
    pub fn perch(&self, part: usize, k: usize) -> Perch {
        let s = self.w.min(self.h * 0.5) * 0.12;
        let (x, y) = match (part, k) {
            (0, 0) => (0.30, 0.38),
            (0, _) => (0.13, 0.47),
            (_, 0) => (0.70, 0.67),
            _ => (0.87, 0.58),
        };
        Perch {
            at: [x * self.w, y * self.h],
            face: if part == 0 { 1.0 } else { -1.0 },
            s,
        }
    }

    /// The bamboo: Chusquea's slender stems arching over, a whorl of thin branches at every node, narrow
    /// leaves; a stem through each perch, and more behind.
    fn grow(&self) -> Vec<Piece> {
        let mut out = Vec::with_capacity(900);
        let mut seed = 0x9E37_79B9u32;
        let mut feet: Vec<([f64; 2], f64)> = (0..2)
            .flat_map(|p| (0..2).map(move |k| (p, k)))
            .map(|(p, k)| {
                let q = self.perch(p, k);
                (q.at, if p == 0 { 1.0 } else { -1.0 })
            })
            .collect();
        // the thicket behind: a few stems from the edges, arching in over the top
        for (x, y, lean) in [
            (0.04, 0.3, 1.0),
            (0.97, 0.36, -1.0),
            (0.5, 0.16, -1.0),
            (0.16, 0.62, 1.0),
        ] {
            feet.push(([x * self.w, y * self.h], lean));
        }
        for (i, (foot, lean)) in feet.iter().enumerate() {
            let back = i >= 4;
            self.stem(&mut out, *foot, *lean, back, &mut seed);
        }
        out
    }

    /// One stem from the ground up through `foot`, arching over toward `lean`.
    fn stem(&self, out: &mut Vec<Piece>, foot: [f64; 2], lean: f64, back: bool, seed: &mut u32) {
        let r = self.w * if back { 0.0035 } else { 0.005 };
        let ground = [foot[0] - lean * 0.06 * self.w, self.h * 1.02];
        let top = [
            foot[0] + lean * (0.18 + 0.1 * rng(seed)) * self.w,
            foot[1] - (0.16 + 0.1 * rng(seed)) * self.h,
        ];
        // the stem through the foot (a quadratic from the ground, through the foot, to the tip)
        let n = 18;
        let mut last = ground;
        let facet = (rng(seed) * 0.45) as f32;
        for j in 1..=n {
            let u = j as f64 / n as f64;
            let p = bez(ground, foot, top, u);
            out.push(Piece {
                a: last,
                b: p,
                r: r * (1.0 - 0.5 * u),
                facet,
                up: u,
            });
            if j % 4 == 2 && u > 0.3 {
                self.node(out, p, u, lean, seed);
            }
            last = p;
        }
    }

    /// A node's whorl: a few thin branches, each with its narrow leaves.
    fn node(&self, out: &mut Vec<Piece>, at: [f64; 2], up: f64, lean: f64, seed: &mut u32) {
        let count = 2 + (rng(seed) * 2.0) as usize;
        for _ in 0..count {
            let ang = -std::f64::consts::FRAC_PI_2 + lean * (0.4 + 1.6 * rng(seed)) - 0.5;
            let l = self.w * (0.03 + 0.05 * rng(seed));
            let tip = [at[0] + ang.cos() * l, at[1] + ang.sin() * l];
            let facet = (rng(seed) * 0.45) as f32;
            out.push(Piece {
                a: at,
                b: tip,
                r: self.w * 0.0016,
                facet,
                up,
            });
            // leaves: long, narrow blades arching out and down from the branch's end, widest a third along
            for _ in 0..2 {
                let mut ang = -0.3 * lean + lean * (rng(seed) - 0.5) * 1.2;
                let ll = self.w * (0.07 + 0.05 * rng(seed)) / 4.0;
                let mut at = tip;
                for (j, w) in [0.0026, 0.0045, 0.0038, 0.0016].iter().enumerate() {
                    // each piece bends further toward the ground, as a blade's weight bends it
                    ang += lean * 0.22 + 0.0;
                    let dir = [ang.cos() * lean, ang.sin().abs() * 0.35 + 0.25 * j as f64];
                    let n = (dir[0] * dir[0] + dir[1] * dir[1]).sqrt().max(1e-6);
                    let next = [at[0] + dir[0] / n * ll, at[1] + dir[1] / n * ll];
                    out.push(Piece {
                        a: at,
                        b: next,
                        r: self.w * w,
                        facet,
                        up: up + 0.04 * (j + 1) as f64,
                    });
                    at = next;
                }
            }
        }
    }

    /// Where song time `st` (shared clock) lies along the diagonal.
    pub fn u(&self, win: &Window, st: f64) -> f64 {
        0.5 + (st - win.mid) / win.span.max(0.1)
    }
}

fn bez(a: [f64; 2], b: [f64; 2], c: [f64; 2], u: f64) -> [f64; 2] {
    // through b at the middle: control point so the curve passes b
    let ctl = [
        2.0 * b[0] - 0.5 * (a[0] + c[0]),
        2.0 * b[1] - 0.5 * (a[1] + c[1]),
    ];
    let v = 1.0 - u;
    [
        v * v * a[0] + 2.0 * v * u * ctl[0] + u * u * c[0],
        v * v * a[1] + 2.0 * v * u * ctl[1] + u * u * c[1],
    ]
}

/// The pitch `u` (0..1) of the way through a phrase, as the theremin glides it.
pub fn pitch_at(p: &[f32; 4], u: f64) -> f32 {
    let u = u.clamp(0.0, 1.0) as f32 * 3.0;
    let i = (u.floor() as usize).min(2);
    let f = u - i as f32;
    let f = f * f * (3.0 - 2.0 * f);
    p[i] + (p[i + 1] - p[i]) * f
}

/// Light (the red channel), added.
fn light(p: &mut Painter, a: [f64; 2], b: [f64; 2], r: f64, amount: f64) {
    p.glow(
        [a[0] as f32, a[1] as f32],
        [b[0] as f32, b[1] as f32],
        r as f32,
        1.0,
        [1.0, 0.0, 0.0, amount.clamp(0.0, 1.0) as f32],
    );
}

/// Foil (green: covered; blue: the piece), laid over.
pub fn foil(p: &mut Painter, a: [f64; 2], b: [f64; 2], r: f64, facet: f32) {
    p.line(
        [a[0] as f32, a[1] as f32],
        [b[0] as f32, b[1] as f32],
        r as f32,
        1.0,
        [0.0, 1.0, facet, 1.0],
    );
}

/// The bamboo, the air moving its tips a little (`t`, seconds; `still` for Reduce Motion).
pub fn bamboo(p: &mut Painter, v: &View, t: f64, still: bool) {
    let k = if still { 0.0 } else { 1.0 };
    let sway = |q: [f64; 2], up: f64| {
        let s =
            k * up * up * v.w * 0.006 * ((t * 0.7 + q[1] * 0.004).sin() + 0.4 * (t * 1.9).sin());
        [q[0] + s, q[1]]
    };
    for piece in &v.bamboo {
        let up_a = (piece.up - 0.06).max(0.0);
        foil(
            p,
            sway(piece.a, up_a),
            sway(piece.b, piece.up),
            piece.r,
            piece.facet,
        );
    }
}

/// The diagonal itself, faint, and the moment now: a short cut across it.
pub fn diagonal(p: &mut Painter, v: &View, now_u: f64) {
    light(p, v.at(0.0, 0.0), v.at(1.0, 0.0), 0.6 * v.ppp, 0.16);
    let tick = v.rise * 0.22;
    light(p, v.at(now_u, tick), v.at(now_u, -tick), 1.3 * v.ppp, 0.9);
    let c = v.at(now_u, 0.0);
    p.glow(
        [c[0] as f32, c[1] as f32],
        [c[0] as f32, c[1] as f32],
        (3.0 * v.ppp) as f32,
        (4.0 * v.ppp) as f32,
        [1.0, 0.0, 0.0, 0.5],
    );
}

/// How a phrase's line is cut: how bright, how wide (px), and how far along it is cut yet (song time).
#[derive(Clone, Copy)]
pub struct Cut {
    pub bright: f64,
    pub r: f64,
    pub upto: f64,
    /// lines side by side (birds of one sex singing in unison)
    pub double: bool,
}

/// One phrase's line: slot position `k` of the song `plan`, from song time `start` (shared clock) for
/// `dur`, on her side or his.
#[allow(clippy::too_many_arguments)] // a phrase is all of these; a struct for them would be one use
pub fn phrase(
    p: &mut Painter,
    v: &View,
    win: &Window,
    plan: &Plan,
    k: usize,
    start: f64,
    dur: f64,
    cut: Cut,
) {
    let pitch = contour(k, plan.kind(k));
    let side = if k.is_multiple_of(2) { 1.0 } else { -1.0 };
    let n = 14;
    let span = (HIGH / LOW).ln();
    let mut last: Option<[f64; 2]> = None;
    for j in 0..=n {
        let f = j as f64 / n as f64;
        let tt = start + dur * f;
        if tt > cut.upto {
            break;
        }
        let u = v.u(win, tt);
        let height = ((pitch_at(&pitch, f) / LOW).ln() / span).clamp(0.05, 1.0) as f64;
        let env = (std::f64::consts::PI * f).sin().max(0.0).powf(0.55);
        let q = v.at(u, side * v.rise * (0.2 + 0.8 * height) * env);
        if let Some(l) = last {
            if (-0.05..1.05).contains(&u) {
                light(p, l, q, cut.r, cut.bright);
                if cut.double {
                    let o = [v.n[0] * cut.r * 2.6, v.n[1] * cut.r * 2.6];
                    light(
                        p,
                        [l[0] + o[0], l[1] + o[1]],
                        [q[0] + o[0], q[1] + o[1]],
                        cut.r * 0.7,
                        cut.bright * 0.7,
                    );
                }
            }
        }
        last = Some(q);
    }
}

/// The song's lines: the score ahead faint, each sung phrase cut as it was sung, a missed one a hole.
/// `now` is the shared clock; `flare` lights a song that ran whole; `double` marks the parts sung in
/// unison (hers, his); `mine` the reader's part, whose score ahead is brighter.
#[allow(clippy::too_many_arguments)] // the sheet, the song and how to show it: all of them, each once
pub fn song(
    p: &mut Painter,
    v: &View,
    win: &Window,
    s: &Song,
    now: f64,
    flare: f64,
    double: [bool; 2],
    mine: Option<usize>,
) {
    let plan = &s.plan;
    let last = s.end.unwrap_or(s.slots.len());
    let r = 1.6 * v.ppp;
    for (i, slot) in s.slots.iter().enumerate() {
        let k = i % 4;
        let at = plan.t0 + plan.at(i);
        let dur = plan.dur(i);
        let u = v.u(win, at);
        if !(-0.2..1.2).contains(&u) {
            continue;
        }
        match slot {
            Slot::Sung(e, who) => {
                let start = at + *e as f64;
                let mine = *who == Who::Me;
                let cut = Cut {
                    bright: (0.92 + 0.3 * flare).min(1.0),
                    r: if mine { r * 1.25 } else { r } * (1.0 + 0.35 * flare),
                    upto: now,
                    double: double[k % 2],
                };
                phrase(p, v, win, plan, k, start, dur, cut);
            }
            Slot::Open if i < last => {
                let cut = Cut {
                    bright: if mine == Some(k % 2) { 0.42 } else { 0.16 },
                    r: r * 0.55,
                    upto: f64::INFINITY,
                    double: false,
                };
                phrase(p, v, win, plan, k, at, dur, cut);
            }
            _ => {
                // a hole, the score's line still faintly there
                let cut = Cut {
                    bright: 0.07,
                    r: r * 0.5,
                    upto: f64::INFINITY,
                    double: false,
                };
                phrase(p, v, win, plan, k, at, dur, cut);
            }
        }
    }
    for st in &s.strays {
        let k = if st.part.i() == 0 { 0 } else { 1 };
        let cut = Cut {
            bright: 0.55,
            r: r * 0.8,
            upto: now,
            double: false,
        };
        phrase(p, v, win, plan, k, plan.t0 + st.at, plan.dur(k) * 0.6, cut);
    }
}

/// How a wren is posed now.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pose {
    /// 0 quiet .. 1 singing (beak open, head up)
    pub sing: f64,
    /// the tail's flick
    pub tail: f64,
    /// the reader's own: lit from behind
    pub mine: bool,
    /// how far in from off the sheet it has come (0 off .. 1 on its perch)
    pub here: f64,
}

/// A plain-tailed wren in tin foil: plump body, tail cocked, the head a separate piece, an eye cut through.
pub fn wren(p: &mut Painter, q: &Perch, pose: &Pose) {
    if pose.here <= 0.0 {
        return;
    }
    let s = q.s;
    let f = q.face;
    // laid in from the sheet's edge it faces away from, a frame at a time
    let off = -(1.0 - pose.here).powi(2) * 0.6 * f * s * 12.0;
    let o = [q.at[0] + off, q.at[1] - (1.0 - pose.here) * s * 2.0];
    let at = |x: f64, y: f64| [o[0] + f * x * s, o[1] + y * s];
    let lift = pose.sing * 0.12;
    let pieces: [([f64; 2], [f64; 2], f64, f32); 6] = [
        // body: round, a wren's
        (at(-0.3, -0.62), at(0.28, -0.68 - lift * 0.5), 0.46, 0.71),
        // wing, a second piece over the body
        (at(-0.3, -0.74), at(0.12, -0.78), 0.25, 0.93),
        // tail, short and cocked up, flicking
        (
            at(-0.6, -0.8),
            at(-1.0 - 0.08 * pose.tail, -1.3 - 0.2 * pose.tail),
            0.1,
            0.62,
        ),
        // head, close on the body
        (
            at(0.52, -1.02 - lift),
            at(0.58, -1.06 - lift * 1.4),
            0.28,
            0.84,
        ),
        // legs
        (at(-0.05, -0.3), at(-0.12, 0.0), 0.035, 0.55),
        (at(0.12, -0.3), at(0.12, 0.0), 0.035, 0.55),
    ];
    if pose.mine {
        // the reader's wren: a cut round it, so the lamp behind rims it with light
        for (a, b, r, _) in pieces.iter().take(4) {
            light(p, *a, *b, (r * s + 2.2 * q.s / 30.0).max(2.0), 0.55);
        }
    }
    for (a, b, r, facet) in pieces {
        foil(p, a, b, r * s, facet);
    }
    // the beak, open as it sings
    let gape = 0.05 + 0.32 * pose.sing;
    let base = at(0.8, -1.07 - lift * 1.3);
    let up = -0.2 - lift;
    foil(
        p,
        base,
        at(1.22, -1.07 - lift * 1.3 + up * 0.4 - gape * 0.5),
        0.05 * s,
        0.6,
    );
    foil(
        p,
        base,
        at(1.18, -1.07 - lift * 1.3 + up * 0.2 + gape * 0.5),
        0.04 * s,
        0.6,
    );
    // the eye: a pinhole through the head's foil, and its pale stripe above
    let eye = at(0.64, -1.13 - lift * 1.4);
    p.disc(
        [eye[0] as f32, eye[1] as f32],
        (0.055 * s) as f32,
        1.0,
        [0.9, 0.0, 0.0, 1.0],
    );
    let brow = [at(0.4, -1.24 - lift * 1.4), at(0.78, -1.24 - lift * 1.4)];
    p.line(
        [brow[0][0] as f32, brow[0][1] as f32],
        [brow[1][0] as f32, brow[1][1] as f32],
        (0.025 * s) as f32,
        1.0,
        [0.45, 0.0, 0.0, 1.0],
    );
}
