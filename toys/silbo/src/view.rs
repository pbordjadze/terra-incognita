//! Where everything is on the screen, and the cels of one drawing laid out over the background: the
//! whistlers on either side of the ravine (crowd.rs, cels.rs), the goats on your ledge, the whistle's line
//! flying through the air between them (scene.rs › `Path`), the cards.

use crate::cels::{self, Coat, Dress};
use crate::crowd::Crowd;
use crate::game::{Phase, SHEPHERD};
use crate::play::Play;
use crate::scene::{self, Card, Path};
use crate::words::{RATE, WORDS};
use toy_kit::paint::Painter;

/// The screen, in pixels, and pixels a point.
#[derive(Clone, Copy, Debug)]
pub struct Lay {
    pub w: f32,
    pub h: f32,
    pub ppp: f32,
}

/// Where the whistlers across the ravine stand, left to right of the screen: the shepherd first.
pub const SLOTS: [f32; 4] = [0.8, 0.64, 0.91, 0.53];

/// The far side's skyline (as land.wgsl paints it, without its brush's wander).
pub fn far_top(x: f32) -> f32 {
    let climb = ((0.8 - x) / 0.8).clamp(0.0, 1.0).powf(1.4) * 0.12;
    0.468 + climb + (x - 0.8).max(0.0) * 0.03 + 0.004
}

impl Lay {
    /// A screen of one by one (for places as shares of the screen).
    pub fn unit() -> Lay {
        Lay {
            w: 1.0,
            h: 1.0,
            ppp: 1.0,
        }
    }
    pub fn me(&self) -> ([f32; 2], f32) {
        ([0.16 * self.w, 0.845 * self.h], 0.15 * self.h)
    }
    /// My mouth (and ear), where my whistle leaves and theirs comes to.
    pub fn my_mouth(&self) -> [f32; 2] {
        let (feet, tall) = self.me();
        [feet[0] + 0.1 * tall, feet[1] - 0.86 * tall]
    }
    pub fn far(&self, slot: usize) -> ([f32; 2], f32) {
        let x = SLOTS[slot.min(3)];
        ([x * self.w, far_top(x) * self.h], 0.076 * self.h)
    }
    /// The way a whistle flies from the mouth `a` toward `b` (px): across the sky over the ravine.
    pub fn path(&self, a: [f32; 2], b: [f32; 2]) -> Path {
        // the word rides from just past the whistler's mouth to beyond the listener, and drops to them
        let dir = if b[0] >= a[0] { 1.0 } else { -1.0 };
        let x0 = a[0] + dir * 0.03 * self.w;
        let x1 = (0.5 + dir * 0.38) * self.w;
        Path {
            x0,
            x1,
            sky: 0.26 * self.h,
            amp: 0.2 * self.h,
            arch: 0.018 * self.h,
        }
    }
    /// The three cards' centres, and their size.
    pub fn card(&self, k: usize) -> ([f32; 2], f32, f32) {
        let x = [0.19, 0.5, 0.81][k.min(2)];
        ([x * self.w, 0.92 * self.h], 0.295 * self.w, 0.074 * self.h)
    }
    /// The card a point (px) is on.
    pub fn card_at(&self, q: [f32; 2]) -> Option<u8> {
        (0..3).find_map(|k| {
            let (c, w, h) = self.card(k);
            let inside = (q[0] - c[0]).abs() < w * 0.5 && (q[1] - c[1]).abs() < h * 0.75;
            inside.then_some(k as u8)
        })
    }
    /// The height a finger at `y` (px) whistles.
    pub fn pitch(&self, y: f32) -> f32 {
        let (hi, lo) = (0.1 * self.h, 0.84 * self.h);
        ((lo - y) / (lo - hi)).clamp(0.0, 1.0)
    }
    /// A goat's place on the ledge.
    pub fn goat(&self, k: usize) -> ([f32; 2], f32) {
        let xs = [0.36, 0.5, 0.64, 0.77, 0.9, 0.43];
        let ys = [0.835, 0.842, 0.832, 0.84, 0.833, 0.82];
        let k = k.min(5);
        ([xs[k] * self.w, ys[k] * self.h], 0.058 * self.h)
    }
}

/// A goat on the ledge: its place, when it set out, and when it goes home.
#[derive(Clone, Debug)]
pub struct Goat {
    pub slot: usize,
    pub came: f64,
    pub going: Option<f64>,
}

/// A seat's colour, for its line, its sash and its dot on the cards.
pub fn colour(seat: u8, me: u8) -> [f32; 3] {
    if seat == SHEPHERD {
        return [0.99, 0.96, 0.86];
    }
    if seat == me {
        return [0.9, 0.33, 0.22];
    }
    [
        [0.28, 0.47, 0.82],
        [0.3, 0.64, 0.36],
        [0.85, 0.62, 0.2],
        [0.62, 0.36, 0.7],
    ][usize::from(seat) % 4]
}

fn dress(seat: u8, me: u8, face: bool) -> Dress {
    Dress {
        shirt: [0.95, 0.93, 0.87],
        vest: if seat == SHEPHERD {
            [0.22, 0.2, 0.19]
        } else {
            [0.3, 0.24, 0.2]
        },
        sash: if seat == SHEPHERD {
            [0.62, 0.2, 0.16]
        } else {
            colour(seat, me)
        },
        legs: [0.32, 0.27, 0.24],
        face,
    }
}

pub struct Frame<'a> {
    pub lay: Lay,
    pub play: &'a Play,
    pub crowd: &'a Crowd,
    pub goats: &'a [Goat],
    pub t: f64,
    /// the whistle crossing is heard spoken (the switch off): its line goes faint
    pub spoken: bool,
}

/// Lays one drawing's cels into the painter.
pub fn cels(p: &mut Painter, f: &Frame) {
    let lay = f.lay;
    let ppp = lay.ppp;
    // across the ravine first, small and far
    for x in &f.crowd.far {
        let s = x.stand(&lay, f.t);
        if s.alpha <= 0.01 {
            continue;
        }
        let mut pose = x.pose;
        pose.walk = s.walk;
        cels::figure(
            p,
            s.feet,
            s.tall,
            s.facing,
            pose,
            dress(x.seat, f.play.me, true),
            cels::pen(s.tall, ppp * 0.8, s.alpha),
        );
    }
    goats(p, f);
    // you, on the ledge, from behind
    let (feet, tall) = lay.me();
    cels::figure(
        p,
        feet,
        tall,
        1.0,
        f.crowd.near,
        dress(f.play.me, f.play.me, false),
        cels::pen(tall, ppp, 1.0),
    );
    sky(p, f);
    cards(p, f);
}

/// The goats come up onto the ledge, graze, and go home.
fn goats(p: &mut Painter, f: &Frame) {
    let lay = f.lay;
    let t = f.t as f32;
    for k in f.goats {
        let (home, long) = lay.goat(k.slot);
        let walk = ((f.t - k.came) / 2.4).clamp(0.0, 1.0) as f32;
        let leave = k
            .going
            .map(|s| ((f.t - s) / 2.0).clamp(0.0, 1.0) as f32)
            .unwrap_or(0.0);
        let from = lay.w * 1.08;
        let x = from + (home[0] - from) * walk + (from - home[0]) * leave;
        let walking = walk < 1.0 || leave > 0.0;
        let step = if walking { t * 2.2 } else { 0.0 };
        let graze = if walking {
            0.0
        } else {
            (0.5 + 0.5 * (t * 0.5 + k.slot as f32 * 1.7).sin()).powf(3.0)
        };
        // walking in and the even ones face left; going home and the odd ones, right
        let facing = if leave <= 0.0 && (walking || k.slot % 2 == 0) {
            -1.0
        } else {
            1.0
        };
        let coat = [
            Coat {
                hair: [0.46, 0.32, 0.22],
                dark: [0.24, 0.17, 0.13],
                patch: None,
            },
            Coat {
                hair: [0.9, 0.86, 0.78],
                dark: [0.5, 0.4, 0.32],
                patch: Some(([-0.05, 0.55], 0.12)),
            },
            Coat {
                hair: [0.26, 0.22, 0.2],
                dark: [0.13, 0.11, 0.1],
                patch: None,
            },
        ][k.slot % 3];
        cels::goat(
            p,
            cels::Spot {
                feet: [x, home[1]],
                size: long,
                facing,
            },
            graze,
            step,
            coat,
            cels::pen(long * 1.4, lay.ppp, 1.0),
        );
    }
}

/// The whistle in the air between whoever whistles and whoever listens.
fn sky(p: &mut Painter, f: &Frame) {
    let lay = f.lay;
    let ppp = lay.ppp;
    let g = &f.play.game;
    if g.phase == Phase::Dusk {
        return;
    }
    let me = f.play.me;
    let span = f.play.span() as f32 * RATE;
    let path = if g.who == me {
        let to = f
            .crowd
            .listener()
            .map(|x| x.mouth(&lay, f.t))
            .unwrap_or(lay.far(0).0);
        lay.path(lay.my_mouth(), to)
    } else {
        let Some(x) = f.crowd.whistler(f.play) else {
            return;
        };
        lay.path(x.mouth(&lay, f.t), lay.my_mouth())
    };
    // the day's first two words: the two heights lettered beside the start
    if g.day == 0 && g.of_day < 2 {
        let a = match g.phase {
            Phase::Reveal if g.of_day == 1 => (1.0 - g.clock as f32 / 1.5).clamp(0.0, 1.0),
            _ => 1.0,
        };
        let x = path.x0 + (path.x1 - path.x0).signum() * 0.07 * lay.w;
        scene::heights(p, &path, x, ppp, a * 0.9);
    }
    // the word's line as the book has it: dotted for the whistler, and over everyone's once it's told
    let told = g.phase == Phase::Reveal;
    if (g.who == me && g.phase == Phase::Listen) || told {
        let a = if told {
            (g.clock as f32 / 0.5).clamp(0.0, 1.0) * 0.8
        } else {
            1.0
        };
        scene::guide(p, &path, &f.play.book, span, ppp, a);
    }
    if g.who == me {
        mine(p, f, &path, span);
    } else {
        theirs(p, f, &path, span);
    }
}

/// My own whistle leaving my mouth, its pen, and its front flying across.
fn mine(p: &mut Painter, f: &Frame, path: &Path, span: f32) {
    let ppp = f.lay.ppp;
    let g = &f.play.game;
    let me = f.play.me;
    scene::line(
        p,
        path,
        (&f.play.mine, f.play.mine_n),
        span,
        colour(me, me),
        3.2 * ppp,
        1.0,
    );
    // the pen: waiting at the line's start, pulsing, then wherever the finger holds it
    let waiting = f.play.mine_n == 0;
    let at = if waiting {
        f.play.lead()
    } else {
        f.play.mine_n
    };
    if g.phase == Phase::Listen && !f.play.mine_done && (waiting || f.play.finger.is_some()) {
        let q = path.at(at as f32 / span, f.play.finger.unwrap_or(0.55));
        let pulse = if waiting {
            0.5 + 0.5 * (f.t as f32 * 3.0).sin()
        } else {
            1.0
        };
        p.disc(
            q,
            6.0 * ppp,
            2.0,
            toy_kit::paint::pm([0.17, 0.11, 0.09, 0.8]),
        );
        p.disc(
            q,
            4.2 * ppp,
            1.0,
            toy_kit::paint::pm([1.0, 0.92, 0.7, 0.6 + 0.4 * pulse]),
        );
        if waiting {
            p.ring(
                q,
                (10.0 + 6.0 * pulse) * ppp,
                1.2 * ppp,
                1.0,
                toy_kit::paint::pm([1.0, 0.97, 0.88, 0.7 * (1.0 - pulse)]),
            );
        } else {
            scene::front(p, q, ppp, f.t as f32, 0.8);
        }
    }
}

/// The whistle from across the ravine, as far as it has come, its front, and its fall to my ear.
fn theirs(p: &mut Painter, f: &Frame, path: &Path, span: f32) {
    let ppp = f.lay.ppp;
    let g = &f.play.game;
    let me = f.play.me;
    let Some((track, upto)) = f.play.hearing() else {
        return;
    };
    let a = if f.spoken { 0.25 } else { 1.0 };
    let begun = track.iter().take(upto).any(|v| *v >= 0.0);
    if !begun {
        return;
    }
    scene::line(
        p,
        path,
        (track, upto),
        span,
        colour(g.who, me),
        3.2 * ppp,
        a,
    );
    if f.play.sounding() {
        let i = upto.saturating_sub(1).min(track.len().saturating_sub(1));
        if let Some(v) = track.get(i).filter(|v| **v >= 0.0) {
            scene::front(p, path.at(i as f32 / span, *v), ppp, f.t as f32, a);
        }
    }
}

/// The cards: yours to whistle, or the three to pick from, and the answer when it's told.
fn cards(p: &mut Painter, f: &Frame) {
    let lay = f.lay;
    let ppp = lay.ppp;
    let g = &f.play.game;
    let me = f.play.me;
    let word = |k: usize| WORDS[usize::from(g.ch[k]).min(WORDS.len() - 1)];
    match g.phase {
        Phase::Listen if g.who == me => {
            let (c, w, h) = lay.card(1);
            let w0 = WORDS[usize::from(g.word).min(WORDS.len() - 1)];
            let rise = (g.clock as f32 / 0.4).clamp(0.0, 1.0);
            let card = Card {
                at: [lay.w * 0.56, c[1]],
                w: w * 1.55,
                h: h * 1.1,
                lift: 0.0,
                glow: 0.0,
                fade: 0.0,
                alpha: rise,
            };
            scene::card(p, card, w0.es, w0.en, ppp);
            // over it, lettered: it's yours to whistle
            let size = h * 0.17;
            let at = [lay.w * 0.56, c[1] - h * 0.78];
            for (brush, ink) in [
                (
                    size * 0.2,
                    [scene::INK[0], scene::INK[1], scene::INK[2], 0.6 * rise],
                ),
                (size * 0.09, [1.0, 0.96, 0.86, rise]),
            ] {
                let pen = crate::letters::Pen {
                    size,
                    brush,
                    ink: toy_kit::paint::pm(ink),
                    lean: 0.1,
                };
                crate::letters::centred(p, "your word", at, pen);
            }
        }
        Phase::Listen | Phase::Reveal => {
            let show = if g.phase == Phase::Reveal {
                1.0
            } else {
                g.began
                    .map(|b| ((g.clock - b) as f32 / 0.5).clamp(0.0, 1.0))
                    .unwrap_or(0.0)
            };
            let told = g.phase == Phase::Reveal;
            let mine = f.play.guess.filter(|(n, _)| *n == g.turn).map(|(_, c)| c);
            for k in 0..3 {
                let (c, w, h) = lay.card(k);
                let picked = mine == Some(k as u8);
                let glow = if told && k == usize::from(g.at) {
                    (g.clock as f32 / 0.6).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let fade = if told && k != usize::from(g.at) {
                    (g.clock as f32 / 0.6).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let card = Card {
                    at: c,
                    w,
                    h,
                    lift: if picked { 1.0 } else { 0.0 },
                    glow,
                    fade,
                    alpha: show,
                };
                let wd = word(k);
                scene::card(p, card, wd.es, wd.en, ppp);
                // everyone's pick, a dot of their colour (the shepherd's too)
                if told {
                    let picks = g.guesses.iter().filter(|(_, ch)| usize::from(*ch) == k);
                    for (j, (s, _)) in picks.enumerate() {
                        let col = colour(*s, me);
                        let q = [c[0] - w * 0.36 + j as f32 * 16.0 * ppp, c[1] - h * 0.56];
                        p.disc(
                            q,
                            7.5 * ppp,
                            0.8,
                            toy_kit::paint::pm([0.17, 0.11, 0.09, 1.0]),
                        );
                        p.disc(
                            q,
                            5.8 * ppp,
                            0.8,
                            toy_kit::paint::pm([col[0], col[1], col[2], 1.0]),
                        );
                    }
                }
            }
        }
        Phase::Dusk => {}
    }
}
