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
    let fit = |s: &str, size: f32, room: f32| size.min(room / (letters::width(s, 1.0)).max(0.01));
    let size = fit(word, c.h * 0.26, c.w * 0.8);
    let ink = [INK[0], INK[1], INK[2], c.alpha * (1.0 - 0.45 * c.fade)];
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
    let soft = [0.45, 0.3, 0.22, c.alpha * 0.9 * (1.0 - 0.45 * c.fade)];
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

/// The way a whistle flies: across the sky at `sky`, from over the whistler's head at `x0` toward the
/// listener and past them to `x1`, the word's pitch `amp` px from low to high (all px).
#[derive(Clone, Copy, Debug)]
pub struct Path {
    pub x0: f32,
    pub x1: f32,
    pub sky: f32,
    pub amp: f32,
    /// the crossing's gentle rise in the middle (px)
    pub arch: f32,
}

impl Path {
    /// The way itself, `v` 0..1 along the word's crossing.
    pub fn base(&self, v: f32) -> [f32; 2] {
        let x = self.x0 + (self.x1 - self.x0) * v;
        [x, self.sky - self.arch * (std::f32::consts::PI * v).sin()]
    }
    /// A pitch (0 low, 1 high) at `v` along the word.
    pub fn at(&self, v: f32, pitch: f32) -> [f32; 2] {
        let q = self.base(v);
        [q[0], q[1] - (pitch.clamp(0.0, 1.0) - 0.5) * self.amp]
    }
}

/// A whistle's line in the air: `track` up to sample `upto`, stretched over `span` samples of the path.
pub fn line(
    p: &mut Painter,
    path: &Path,
    (track, upto): (&[f32], usize),
    span: f32,
    col: [f32; 3],
    width: f32,
    alpha: f32,
) {
    let n = upto.min(track.len());
    let pt = |i: usize| path.at(i as f32 / span.max(1.0), track[i]);
    let ink = pm([INK[0], INK[1], INK[2], alpha * 0.9]);
    let paint = pm([col[0], col[1], col[2], alpha]);
    for pass in 0..2 {
        let (r, c) = if pass == 0 {
            (width + 1.3, ink)
        } else {
            (width, paint)
        };
        let mut i = 0;
        while i + 1 < n {
            if track[i] > SILENT * 0.5 && track[i + 1] > SILENT * 0.5 {
                p.line(pt(i), pt(i + 1), r, 0.8, c);
            } else if track[i] > SILENT * 0.5 && (i == 0 || track[i - 1] <= SILENT * 0.5) {
                p.disc(pt(i), r, 0.8, c);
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

/// The word's line as the book has it, dotted, for the whistler to follow (and over the answer).
pub fn guide(p: &mut Painter, path: &Path, track: &[f32], span: f32, ppp: f32, alpha: f32) {
    let c = pm([0.99, 0.97, 0.9, 0.8 * alpha]);
    let edge = pm([INK[0], INK[1], INK[2], 0.45 * alpha]);
    let pt = |i: usize| path.at(i as f32 / span.max(1.0), track[i]);
    // dashes along the line: three samples drawn, two left out; a run too short to read is left out
    for pass in 0..2 {
        let (r, col) = if pass == 0 {
            (2.6 * ppp, edge)
        } else {
            (1.6 * ppp, c)
        };
        let mut i = 0;
        while i + 1 < track.len() {
            let run = track[i..].iter().take_while(|v| **v >= 0.0).count();
            if run >= 4 {
                for k in i..i + run - 1 {
                    if (k / 3) % 2 == 0 {
                        p.line(pt(k), pt(k + 1), r, 0.8, col);
                    }
                }
            }
            i += run.max(1);
        }
    }
}

/// The two heights, lettered small beside the word's start for the day's first words: i and e high, a, o
/// and u low.
pub fn heights(p: &mut Painter, path: &Path, x: f32, ppp: f32, alpha: f32) {
    if alpha <= 0.01 {
        return;
    }
    for (lv, label, off) in [(1.0, "i e", -0.15), (0.0, "a o u", 0.65)] {
        let y = path.at(0.1, lv)[1] + off * 22.0 * ppp;
        for (brush, ink) in [
            (2.4, [INK[0], INK[1], INK[2], 0.5 * alpha]),
            (1.3, [0.99, 0.97, 0.9, 0.9 * alpha]),
        ] {
            letters::centred(
                p,
                label,
                [x, y],
                Pen {
                    size: 11.0 * ppp,
                    brush: brush * ppp,
                    ink: pm(ink),
                    lean: 0.1,
                },
            );
        }
    }
}
