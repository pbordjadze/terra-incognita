//! The cels that are not figures (cels.rs): the cards, and the whistle's line, drawn in the air where the
//! sound goes, from over the whistler's head across the ravine to the listener (`Path`). Its height above or
//! below the way it flies is the whistle's pitch, so a word's shape rides across the barranco.

use crate::letters::{self, Pen};
use crate::words::SILENT;
use toy_kit::paint::{pm, Painter};

pub use crate::ink::INK;

/// A card: a paper ticket with its word and, smaller, the word in English.
#[derive(Clone, Copy, Debug)]
pub struct Card {
    pub at: [f32; 2],
    pub w: f32,
    pub h: f32,
    /// lifted (picked), 0..1
    pub lift: f32,
    /// how bright the answer's glow is, 0..1
    pub glow: f32,
    /// faded (another was the answer), 0..1
    pub fade: f32,
    pub alpha: f32,
    /// its words' ink, 0..1 (a turn's words go and the next's come on paper that stays)
    pub ink: f32,
}

pub fn card(p: &mut Painter, c: Card, word: &str, gloss: &str, ppp: f32) {
    if c.alpha <= 0.01 {
        return;
    }
    let y = c.at[1] - c.lift * c.h * 0.18;
    let half = (c.w - c.h) * 0.5;
    let (a, b) = ([c.at[0] - half, y], [c.at[0] + half, y]);
    let r = c.h * 0.5;
    if c.glow > 0.0 {
        p.line(
            a,
            b,
            r + 6.0 * ppp,
            12.0 * ppp,
            pm([1.0, 0.86, 0.45, 0.8 * c.glow * c.alpha]),
        );
    }
    // the shadow it casts on the rock, the ink, the paper
    p.line(
        [a[0] + 2.0 * ppp, a[1] + (3.0 + c.lift * 6.0) * ppp],
        [b[0] + 2.0 * ppp, b[1] + (3.0 + c.lift * 6.0) * ppp],
        r,
        3.0 * ppp,
        pm([0.1, 0.06, 0.05, 0.35 * c.alpha]),
    );
    p.line(
        a,
        b,
        r + 1.6 * ppp,
        0.8,
        pm([INK[0], INK[1], INK[2], c.alpha]),
    );
    let paper = [
        0.96 - 0.2 * c.fade,
        0.92 - 0.2 * c.fade,
        0.8 - 0.16 * c.fade,
    ];
    p.line(a, b, r, 0.8, pm([paper[0], paper[1], paper[2], c.alpha]));
    if c.glow > 0.0 {
        p.line(
            a,
            b,
            r - 2.0 * ppp,
            0.8,
            pm([0.88, 0.66, 0.2, c.glow * c.alpha]),
        );
        p.line(
            a,
            b,
            r - 4.0 * ppp,
            0.8,
            pm([paper[0], paper[1], paper[2], c.alpha]),
        );
    }
    if c.lift > 0.0 {
        p.line(
            a,
            b,
            r - 2.2 * ppp,
            0.8,
            pm([0.86, 0.32, 0.22, c.lift * c.alpha]),
        );
        p.line(
            a,
            b,
            r - 3.6 * ppp,
            0.8,
            pm([paper[0], paper[1], paper[2], c.alpha]),
        );
    }
    lettered(p, &c, word, gloss, y);
}

/// A card's word and, smaller, its English, in ink as strong as the card's `ink`.
fn lettered(p: &mut Painter, c: &Card, word: &str, gloss: &str, y: f32) {
    if c.ink <= 0.01 {
        return;
    }
    let fit = |s: &str, size: f32, room: f32| size.min(room / (letters::width(s, 1.0)).max(0.01));
    let size = fit(word, c.h * 0.26, c.w * 0.8);
    let ink = [
        INK[0],
        INK[1],
        INK[2],
        c.alpha * c.ink * (1.0 - 0.45 * c.fade),
    ];
    letters::centred(
        p,
        word,
        [c.at[0], y - c.h * 0.01],
        Pen {
            size,
            brush: (size * 0.09).max(0.9),
            ink: pm(ink),
            lean: 0.12,
        },
    );
    let gs = fit(gloss, c.h * 0.12, c.w * 0.66);
    let soft = [
        0.45,
        0.3,
        0.22,
        c.alpha * c.ink * 0.9 * (1.0 - 0.45 * c.fade),
    ];
    letters::centred(
        p,
        gloss,
        [c.at[0], y + c.h * 0.35],
        Pen {
            size: gs,
            brush: (gs * 0.08).max(0.7),
            ink: pm(soft),
            lean: 0.0,
        },
    );
}

/// The way a whistle flies: from the whistler's fingers `a` across the barranco to the listener's ear `b`
/// (all px), bowed `lift` px above the straight way between them, as a thing thrown from one side to the
/// other is. The word's pitch rides on it, `amp` px from low to high, full over the ravine and smaller where
/// it leaves the fingers and comes to the ear.
#[derive(Clone, Copy, Debug)]
pub struct Path {
    pub a: [f32; 2],
    pub b: [f32; 2],
    pub lift: f32,
    pub amp: f32,
}

/// How far into the crossing it is at `v` (0 at a person, 1 over the ravine): the pitch's swing grows as
/// the sound leaves the fingers and shrinks as it comes to the ear.
fn aloft(v: f32) -> f32 {
    let e = |x: f32| (x.clamp(0.0, 1.0) * std::f32::consts::FRAC_PI_2).sin();
    e(v / 0.2) * e((1.0 - v) / 0.2)
}

/// The share of the way the sound takes to climb off the fingers before the word rides on it, and to fall
/// to the ear after.
pub const CLIMB: f32 = 0.15;
/// Where a word's sample `u` (0 its window's start, 1 its end) is on the way.
pub fn along(u: f32) -> f32 {
    CLIMB + (1.0 - 2.0 * CLIMB) * u
}
/// The share of its window at which a word's sound reaches the ear.
pub const ARRIVE: f32 = (1.0 - CLIMB) / (1.0 - 2.0 * CLIMB);

impl Path {
    /// The climb off the fingers (or the fall to the ear), `from` to `to` of the way, a thin inked line.
    pub fn stretch(
        &self,
        p: &mut Painter,
        (from, to): (f32, f32),
        w: f32,
        col: [f32; 3],
        alpha: f32,
    ) {
        if to <= from {
            return;
        }
        let n = 12;
        let pt = |k: usize| self.at(from + (to - from) * k as f32 / n as f32, 0.5);
        // fine where it leaves the hand, swelling into the word as it goes up: a stroke, not a pole
        for (extra, c) in [
            (0.8, pm([INK[0], INK[1], INK[2], 0.6 * alpha])),
            (0.0, pm([col[0], col[1], col[2], 0.85 * alpha])),
        ] {
            for k in 0..n {
                let u = (k as f32 + 0.5) / n as f32;
                p.line(pt(k), pt(k + 1), w * (0.25 + 0.75 * u * u) + extra, 0.8, c);
            }
        }
    }

    /// The way itself, `v` 0..1 from the fingers to the ear: across all the way, never straight up.
    pub fn base(&self, v: f32) -> [f32; 2] {
        let v = v.clamp(0.0, 1.0);
        let x = self.a[0] + (self.b[0] - self.a[0]) * v;
        let y = self.a[1] + (self.b[1] - self.a[1]) * v;
        [x, y - self.lift * (std::f32::consts::PI * v).sin()]
    }
    /// A pitch (0 low, 1 high) at `v` along the word.
    pub fn at(&self, v: f32, pitch: f32) -> [f32; 2] {
        let q = self.base(v);
        let swing = 0.3 + 0.7 * aloft(v.clamp(0.0, 1.0));
        [
            q[0],
            q[1] - (pitch.clamp(0.0, 1.0) - 0.5) * self.amp * swing,
        ]
    }
}

/// How much of a whistle is left at `v` of the way: whole over the ravine, fading as it comes to the ear.
pub fn arriving(v: f32) -> f32 {
    ((1.0 - v) / 0.14).clamp(0.0, 1.0)
}

/// A whistle's line in the air: `track` up to sample `upto`, stretched over `span` samples of the path and
/// carried `on` samples further along it once it is over (`Play::carry`).
#[allow(clippy::too_many_arguments)] // the line's own few numbers; a struct for one call each would hide them
pub fn line(
    p: &mut Painter,
    path: &Path,
    (track, upto): (&[f32], usize),
    span: f32,
    on: f32,
    col: [f32; 3],
    width: f32,
    alpha: f32,
) {
    let n = upto.min(track.len());
    let v = |i: usize| along((i as f32 + on) / span.max(1.0));
    let pt = |i: usize| path.at(v(i), track[i]);
    for pass in 0..2 {
        let r = if pass == 0 { width + 1.3 } else { width };
        let c = |a: f32| {
            if pass == 0 {
                pm([INK[0], INK[1], INK[2], a * 0.9])
            } else {
                pm([col[0], col[1], col[2], a])
            }
        };
        let mut i = 0;
        while i + 1 < n {
            let k = arriving(v(i));
            let a = alpha * k;
            if k > 0.004 && track[i] > SILENT * 0.5 && track[i + 1] > SILENT * 0.5 {
                p.line(pt(i), pt(i + 1), r * (0.5 + 0.5 * k), 0.8, c(a));
            } else if k > 0.004
                && track[i] > SILENT * 0.5
                && (i == 0 || track[i - 1] <= SILENT * 0.5)
            {
                p.disc(pt(i), r, 0.8, c(a));
            }
            i += 1;
        }
    }
}

/// The front of a whistle while it sounds: a bright point where the sound has got to.
pub fn front(p: &mut Painter, q: [f32; 2], ppp: f32, t: f32, alpha: f32) {
    let pulse = 0.75 + 0.25 * (t * 9.0).sin();
    p.glow(
        q,
        q,
        10.0 * ppp,
        14.0 * ppp,
        pm([1.0, 0.95, 0.75, 0.35 * alpha * pulse]),
    );
    p.disc(q, 3.0 * ppp, 1.0, pm([1.0, 0.99, 0.94, alpha]));
}

/// The word's line as the book has it, for the whistler to follow (and over the answer once it's told):
/// drawn as the animator's rough is, in light blue pencil under the inked line, thin and a little unsteady,
/// the kind of line the camera does not see on a real cel; here it is seen, faintly.
pub fn guide(p: &mut Painter, path: &Path, track: &[f32], span: f32, ppp: f32, alpha: f32) {
    if alpha <= 0.01 {
        return;
    }
    let lead = pm([0.36, 0.52, 0.78, 0.42 * alpha]);
    let pt = |i: usize, k: f32| {
        let q = path.at(along(i as f32 / span.max(1.0)), track[i]);
        // the pencil's hand: a slow wander, a second pass not quite on the first
        let w = (i as f32 * 0.37 + k * 5.1).sin() * 0.7 * ppp;
        [q[0] + w * 0.4, q[1] + w]
    };
    for (k, r) in [(0.0, 0.75 * ppp), (1.0, 0.5 * ppp)] {
        let mut i = 0;
        while i + 1 < track.len() {
            if track[i] >= 0.0 && track[i + 1] >= 0.0 {
                p.line(pt(i, k), pt(i + 1, k), r, 0.9, lead);
            }
            i += 1;
        }
    }
}

/// A whistle landing at an ear: the cartoonist's sound marks, three short inked arcs that open out from
/// it, `age` seconds since it came (they are gone by 0.9 s), on the side `side` (1 right, -1 left).
pub fn marks(p: &mut Painter, ear: [f32; 2], size: f32, side: f32, age: f32, col: [f32; 3]) {
    if !(0.0..0.9).contains(&age) {
        return;
    }
    let grow = (age / 0.35).min(1.0);
    let fade = 1.0 - ((age - 0.5) / 0.4).clamp(0.0, 1.0);
    let ink = pm([INK[0], INK[1], INK[2], 0.9 * fade]);
    let paint = pm([col[0], col[1], col[2], fade]);
    for k in 0..3 {
        let r = size * (0.5 + 0.42 * k as f32) * (0.6 + 0.4 * grow);
        let arc = |j: usize| {
            let a = (j as f32 / 6.0 - 0.5) * 1.3;
            [ear[0] + side * a.cos() * r, ear[1] + a.sin() * r]
        };
        for (w, c) in [(size * 0.11, ink), (size * 0.06, paint)] {
            for j in 0..6 {
                p.line(arc(j), arc(j + 1), w, 0.8, c);
            }
        }
    }
}
