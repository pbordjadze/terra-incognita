//! The sheet under the camera, as Eggeling and Niemeyer laid theirs: a black sheet of paper with shapes
//! cut out of it, lit from behind so the cuts are lines and forms of light, and cut-outs of tin foil laid
//! on it, lit from the front. Here the foil is the bamboo, laid back and dark; the wrens are cut from the
//! paper (`wren.rs`); the song is cut along the film's diagonal, her phrases on one side and his on the
//! other, each as its pitch goes, so that a duet sung on time is one unbroken line crossing the diagonal,
//! and a phrase missed leaves a hole. Her phrases are sails, solid down to the diagonal; his are harps,
//! strings from the diagonal up to his line: two of the film's own kinds of form, one for each part.
//!
//! The layer's channels are what lies there, not colours: red the light through a cut, green the foil
//! (how much covers the paper), blue which piece of foil it is (each catches the lamp differently).

use crate::cut::Pieces;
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
    /// how bright the part's own form under the line: her phrases a solid sail down to the diagonal, his
    /// a harp of strings (two of the film's kinds of form)
    pub fill: f64,
    /// how far out from the diagonal the line goes, as a share of its usual height
    pub grow: f64,
}

/// One phrase's line: slot position `k` of the song `plan`, from song time `start` (shared clock) for
/// `dur`, on her side or his.
#[allow(clippy::too_many_arguments)] // a phrase is all of these; a struct for them would be one use
pub fn phrase(
    p: &mut Painter,
    cuts: &mut Pieces,
    v: &View,
    win: &Window,
    plan: &Plan,
    k: usize,
    start: f64,
    dur: f64,
    cut: Cut,
) {
    let pitch = contour(k, plan.kind(k));
    let hers = k.is_multiple_of(2);
    let side = if hers { 1.0 } else { -1.0 };
    let n = 14;
    let span = (HIGH / LOW).ln();
    let mut edge = [[0.0; 2]; 15];
    let mut base = [[0.0; 2]; 15];
    let mut m = 0;
    for j in 0..=n {
        let f = j as f64 / n as f64;
        let tt = start + dur * f;
        if tt > cut.upto {
            break;
        }
        let u = v.u(win, tt);
        if !(-0.05..1.05).contains(&u) {
            continue;
        }
        let height = ((pitch_at(&pitch, f) / LOW).ln() / span).clamp(0.05, 1.0) as f64;
        let env = (std::f64::consts::PI * f).sin().max(0.0).powf(0.55);
        let q = v.at(u, side * v.rise * (0.2 + 0.8 * height) * env * cut.grow);
        edge[m] = q;
        base[m] = v.at(u, side * 1.5 * v.ppp);
        m += 1;
        if cut.fill > 0.0 && !hers && j % 2 == 1 {
            // his harp: a string from the diagonal up to the line
            light(p, base[m - 1], q, cut.r * 0.5, cut.fill);
        }
    }
    if m < 2 {
        return;
    }
    if hers && cut.fill > 0.0 {
        // her sail, cut out between the diagonal and her line
        cuts.light_band(&base[..m], &edge[..m], cut.fill);
    }
    // the line itself: one clean cut of even width along the phrase
    let line = &edge[..m];
    cut_line(cuts, line, cut.r, 0.0, cut.bright);
    if cut.double {
        cut_line(cuts, line, cut.r * 0.7, cut.r * 2.6, cut.bright * 0.7);
    }
}

/// A cut of half-width `r` along `line`, moved `off` px to the side, its light `amount`.
fn cut_line(cuts: &mut Pieces, line: &[[f64; 2]], r: f64, off: f64, amount: f64) {
    let n = line.len().min(15);
    let mut a = [[0.0; 2]; 15];
    let mut b = [[0.0; 2]; 15];
    for i in 0..n {
        let p = line[i.saturating_sub(1)];
        let q = line[(i + 1).min(n - 1)];
        let d = [q[0] - p[0], q[1] - p[1]];
        let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-6);
        let nn = [-d[1] / l, d[0] / l];
        let c = [line[i][0] + nn[0] * off, line[i][1] + nn[1] * off];
        a[i] = [c[0] + nn[0] * r, c[1] + nn[1] * r];
        b[i] = [c[0] - nn[0] * r, c[1] - nn[1] * r];
    }
    cuts.light_band(&a[..n], &b[..n], amount);
}

/// How a song is shown: `flare` lights a song that ran whole (0..1); `double` marks the parts sung in
/// unison (hers, his); `mine` is the reader's part, whose score ahead is brighter; `fade` dims a song
/// that is over and going.
#[derive(Clone, Copy, Debug, Default)]
pub struct Show {
    pub flare: f64,
    pub double: [bool; 2],
    pub mine: Option<usize>,
    pub fade: f64,
    /// how many of the song's cycles sung as one bird are counted out so far: each lights up in turn
    pub counted: u32,
}

/// The song's lines: the score ahead faint, each sung phrase cut as it was sung (a person's clean through,
/// the wild bird's under tissue, at half the light), a missed one a hole. `now` is the shared clock.
pub fn song(
    p: &mut Painter,
    cuts: &mut Pieces,
    v: &View,
    win: &Window,
    s: &Song,
    now: f64,
    show: &Show,
) {
    let plan = &s.plan;
    let last = s.end.unwrap_or(s.slots.len());
    let r = 1.6 * v.ppp;
    let flare = show.flare;
    let keep = 1.0 - show.fade.clamp(0.0, 1.0);
    let close = plan.close() as f32;
    let mut rank = 0u32;
    let mut lit = false;
    for (i, slot) in s.slots.iter().enumerate() {
        let k = i % 4;
        if k == 0 {
            // a cycle sung as one bird, lit as the count reaches it
            let one = s.slots.get(i..i + 4).is_some_and(|c| {
                c.iter()
                    .all(|x| matches!(x, Slot::Sung(e, _) if e.abs() <= close))
            });
            lit = one && rank < show.counted;
            rank += u32::from(one);
        }
        let lit_up = if lit { 0.45 } else { 0.0 };
        let at = plan.t0 + plan.at(i);
        let dur = plan.dur(i);
        let u = v.u(win, at);
        if !(-0.2..1.2).contains(&u) {
            continue;
        }
        let cut = match slot {
            Slot::Sung(e, who) => {
                let person = *who != Who::Bird;
                let mine = *who == Who::Me;
                let lit = if person { 1.0 } else { 0.85 };
                let c = Cut {
                    bright: (lit + 0.3 * flare + lit_up).min(1.0) * keep,
                    r: if mine { r * 1.25 } else { r } * (1.0 + 0.35 * flare),
                    upto: now,
                    double: show.double[k % 2],
                    fill: (if person { 0.34 } else { 0.2 } + 0.3 * flare + 0.3 * lit_up) * keep,
                    grow: 1.0 + 0.12 * lit_up,
                };
                phrase(p, cuts, v, win, plan, k, at + *e as f64, dur, c);
                continue;
            }
            Slot::Open if i < last => {
                let ahead = show.mine == Some(k % 2);
                Cut {
                    bright: if ahead { 0.42 } else { 0.16 },
                    r: r * 0.55,
                    upto: f64::INFINITY,
                    double: false,
                    fill: if ahead { 0.07 } else { 0.03 },
                    grow: 1.0,
                }
            }
            // a hole, the score's line still faintly there
            _ => Cut {
                bright: 0.07 * keep,
                r: r * 0.5,
                upto: f64::INFINITY,
                double: false,
                fill: 0.0,
                grow: 1.0,
            },
        };
        phrase(p, cuts, v, win, plan, k, at, dur, cut);
    }
    for st in &s.strays {
        let k = if st.part.i() == 0 { 0 } else { 1 };
        let cut = Cut {
            bright: 0.55 * keep,
            r: r * 0.8,
            upto: now,
            double: false,
            fill: 0.0,
            grow: 1.0,
        };
        phrase(
            p,
            cuts,
            v,
            win,
            plan,
            k,
            plan.t0 + st.at,
            plan.dur(k) * 0.6,
            cut,
        );
    }
}
