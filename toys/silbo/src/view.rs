//! Where everything is on the screen, and the cels of one drawing laid out over the background: the
//! whistlers on either side of the ravine (crowd.rs, cels.rs), the goats on your ledge, the whistle's line
//! flying through the air between them (scene.rs › `Path`), the cards.

use crate::cels::{self, Coat, Dress};
use crate::crowd::Crowd;
use crate::game::{self, Phase, SHEPHERD};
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
    /// My ear, where a whistle from across comes to.
    pub fn my_ear(&self) -> [f32; 2] {
        let (feet, tall) = self.me();
        [feet[0] + 0.07 * tall, feet[1] - 0.9 * tall]
    }
    /// The way a whistle flies from the fingers at `a` to the ear at `b` (px): across the barranco.
    pub fn path(&self, a: [f32; 2], b: [f32; 2]) -> Path {
        Path {
            a,
            b,
            lift: 0.13 * self.h,
            amp: 0.15 * self.h,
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

impl Frame<'_> {
    /// Which drawing this is (from 1: every one inked anew).
    fn drawing(&self) -> u32 {
        (self.t * 12.0).round().max(0.0) as u32 + 1
    }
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
            cels::pen(s.tall, ppp * 0.8, s.alpha).drawing(f.drawing()),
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
        cels::pen(tall, ppp, 1.0).drawing(f.drawing()),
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
            cels::pen(long * 1.4, lay.ppp, 1.0).drawing(f.drawing() ^ k.slot as u32),
        );
    }
}

/// The whistle in the air between whoever whistles and whoever listens: from the whistler's fingers, over
/// the ravine, to the listener's ear, where it lands with the cartoonist's sound marks.
fn sky(p: &mut Painter, f: &Frame) {
    let lay = f.lay;
    let ppp = lay.ppp;
    let g = &f.play.game;
    if g.phase == Phase::Dusk {
        return;
    }
    let me = f.play.me;
    let span = f.play.span() as f32 * RATE;
    // who whistles, who hears, and where each one's ear is (with the side the sound comes in from)
    let (path, ear, ear_size, side) = if g.who == me {
        let (to, tall) = f
            .crowd
            .listener()
            .map(|x| (x.mouth(&lay, f.t), x.stand(&lay, f.t).tall))
            .unwrap_or((lay.far(0).0, lay.far(0).1));
        (lay.path(lay.my_mouth(), to), to, tall, -1.0)
    } else {
        let Some(x) = f.crowd.whistler(f.play) else {
            return;
        };
        let ear = lay.my_ear();
        (lay.path(x.mouth(&lay, f.t), ear), ear, lay.me().1, 1.0)
    };
    // the word's line as the book has it, in the rough's blue pencil, for the whistler to follow; it goes
    // once the whistle is over and on its way, so nothing is left drawn in the air
    if g.who == me && g.phase == Phase::Listen {
        let a = 1.0 - (f.play.carry / (0.4 * RATE)).clamp(0.0, 1.0);
        scene::guide(p, &path, &f.play.book, span, ppp, a);
    }
    if g.who == me {
        mine(p, f, &path, span);
    } else {
        theirs(p, f, &path, span);
    }
    let a = if f.spoken { 0.25 } else { 1.0 };
    let col = colour(g.who, me);
    // the sound leaving the fingers, carried on across with the rest of the line once it is over
    let head = f.play.head;
    let on = f.play.carry;
    if head > 0.0 {
        let shift = (1.0 - 2.0 * scene::CLIMB) * on / span.max(1.0);
        let to = scene::along((head - on).max(0.0) / span.max(1.0)).min(scene::CLIMB) + shift;
        let k = scene::arriving(to.min(1.0));
        if k > 0.0 {
            path.stretch(p, (shift, to.min(1.0)), 3.0 * ppp, col, a * k);
        }
    }
    // the front flying on to the ear, and landing there
    if let Some(fl) = f.play.flight() {
        let fingered = g.who == me && f.play.finger.is_some() && !f.play.mine_done;
        let v = scene::along(fl.v);
        if v < 1.0 && !fingered {
            let q = path.at(v, if fl.pitch >= 0.0 { fl.pitch } else { 0.5 });
            let k = if fl.pitch >= 0.0 { 1.0 } else { 0.55 };
            scene::front(p, q, ppp, f.t as f32, a * k);
        }
        if let Some(age) = fl.landed {
            let size = (ear_size * 0.32).max(9.0 * ppp);
            scene::marks(p, ear, size, side, age, col);
        }
    }
}

/// My own whistle leaving my fingers, and the pen where the finger holds it.
fn mine(p: &mut Painter, f: &Frame, path: &Path, span: f32) {
    let ppp = f.lay.ppp;
    let g = &f.play.game;
    let me = f.play.me;
    scene::line(
        p,
        path,
        (&f.play.mine, f.play.mine_n),
        span,
        f.play.carry,
        colour(me, me),
        3.2 * ppp,
        1.0,
    );
    // the pen: waiting at the line's start, glowing softly, then wherever the finger holds it
    let waiting = f.play.mine_n == 0;
    let at = if waiting {
        f.play.lead()
    } else {
        f.play.mine_n
    };
    if g.phase == Phase::Listen && !f.play.mine_done && (waiting || f.play.finger.is_some()) {
        let q = path.at(
            scene::along(at as f32 / span),
            f.play.finger.unwrap_or(0.55),
        );
        let pulse = if waiting {
            0.5 + 0.5 * (f.t as f32 * 3.0).sin()
        } else {
            1.0
        };
        p.disc(
            q,
            4.4 * ppp,
            1.5,
            toy_kit::paint::pm([0.17, 0.11, 0.09, 0.7]),
        );
        p.disc(
            q,
            3.0 * ppp,
            1.0,
            toy_kit::paint::pm([1.0, 0.92, 0.7, 0.55 + 0.45 * pulse]),
        );
        if !waiting {
            scene::front(p, q, ppp, f.t as f32, 0.8);
        }
    }
}

/// The whistle from across the ravine, as far as it has come.
fn theirs(p: &mut Painter, f: &Frame, path: &Path, span: f32) {
    let ppp = f.lay.ppp;
    let g = &f.play.game;
    let me = f.play.me;
    let Some((track, upto)) = f.play.hearing() else {
        return;
    };
    let a = if f.spoken { 0.25 } else { 1.0 };
    if !track.iter().take(upto).any(|v| *v >= 0.0) {
        return;
    }
    scene::line(
        p,
        path,
        (track, upto),
        span,
        f.play.carry,
        colour(g.who, me),
        3.2 * ppp,
        a,
    );
}

/// The cards: yours to whistle, or the three to pick from, and the answer when it's told.
fn cards(p: &mut Painter, f: &Frame) {
    let lay = f.lay;
    let ppp = lay.ppp;
    let g = &f.play.game;
    let me = f.play.me;
    let word = |k: usize| WORDS[usize::from(g.ch[k]).min(WORDS.len() - 1)];
    // the cards come up off the rock at the day's first turn and go down at its last, a cel slid in and
    // out under the camera; between turns they stay, and only their words change, the old ink lifting off
    // and the new coming on, never blinking; my own card and the three slide past each other
    let (rise, ink, was, up) = motion(f);
    if let Some(wide) = was {
        if g.clock < 0.45 {
            blank(p, f, wide, up);
        }
    }
    // slid down off the screen's foot, opaque until nearly gone
    let drop = (1.0 - rise) * lay.h * 0.14;
    let rise = (rise * 3.0).min(1.0);
    match g.phase {
        Phase::Listen if g.who == me => {
            let (c, w, h) = lay.card(1);
            let w0 = WORDS[usize::from(g.word).min(WORDS.len() - 1)];
            let card = Card {
                at: [lay.w * 0.56, c[1] + drop],
                w: w * 1.55,
                h: h * 1.1,
                lift: 0.0,
                glow: 0.0,
                fade: 0.0,
                alpha: rise,
                ink,
            };
            scene::card(p, card, w0.es, w0.en, ppp);
            // over it, lettered: it's yours to whistle
            let size = h * 0.17;
            let at = [lay.w * 0.56, c[1] - h * 0.78 + drop];
            for (brush, ink) in [
                (
                    size * 0.2,
                    [
                        scene::INK[0],
                        scene::INK[1],
                        scene::INK[2],
                        0.6 * rise * ink,
                    ],
                ),
                (size * 0.09, [1.0, 0.96, 0.86, rise * ink]),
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
            let show = rise;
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
                    at: [c[0], c[1] + drop],
                    w,
                    h,
                    lift: if picked { ink } else { 0.0 },
                    glow: glow * ink,
                    fade: fade * ink,
                    alpha: show,
                    ink,
                };
                let wd = word(k);
                scene::card(p, card, wd.es, wd.en, ppp);
                // everyone's pick, a dot of their colour (the shepherd's too)
                if told {
                    picks(p, f, k, [c[0] - w * 0.36, c[1] - h * 0.56 + drop], ink);
                }
            }
        }
        Phase::Dusk => {}
    }
}

/// How the cards move now: how far up they are, how much of their words' ink is on, which paper is going
/// down as they come up (my one card, or the three), and how far into a slide it is.
fn motion(f: &Frame) -> (f32, f32, Option<bool>, f32) {
    let g = &f.play.game;
    let me = f.play.me;
    let ease = |x: f32| x * x * (3.0 - 2.0 * x);
    let up = ease((g.clock as f32 / 0.45).clamp(0.0, 1.0));
    let last = g.of_day + 1 >= game::TURNS;
    // a turn's last moments (the answer told) always lie as three cards; my own whistle's as one
    let (rise, ink, was) = match g.phase {
        // the day's first: up off the rock
        Phase::Listen if g.of_day == 0 => (up, 1.0, None),
        // mine to whistle: the three go down as my card comes up
        Phase::Listen if g.who == me => (up, 1.0, Some(false)),
        Phase::Listen => (1.0, ease((g.clock as f32 / 0.35).clamp(0.0, 1.0)), None),
        Phase::Reveal => {
            let end = ease(((g.clock as f32 - (game::REVEAL as f32 - 0.4)) / 0.4).clamp(0.0, 1.0));
            // after my own whistle, my card goes down as the three come up
            let (start, was) = if g.who == me {
                (up, Some(true))
            } else {
                (1.0, None)
            };
            if last {
                (start.min(1.0 - end), 1.0, was)
            } else {
                (start, 1.0 - end, was)
            }
        }
        Phase::Dusk => (0.0, 0.0, None),
    };
    (rise, ink, was, up)
}

/// The cards just left, bare paper, going down (`down` 0 up, 1 gone): my one wide card, or the three.
fn blank(p: &mut Painter, f: &Frame, was_mine: bool, down: f32) {
    let lay = f.lay;
    let drop = down * lay.h * 0.14;
    let alpha = ((1.0 - down) * 3.0).min(1.0);
    let plain = |at: [f32; 2], w: f32, h: f32| Card {
        at,
        w,
        h,
        lift: 0.0,
        glow: 0.0,
        fade: 0.0,
        alpha,
        ink: 0.0,
    };
    if was_mine {
        let (c, w, h) = lay.card(1);
        scene::card(
            p,
            plain([lay.w * 0.56, c[1] + drop], w * 1.55, h * 1.1),
            "",
            "",
            lay.ppp,
        );
    } else {
        for k in 0..3 {
            let (c, w, h) = lay.card(k);
            scene::card(p, plain([c[0], c[1] + drop], w, h), "", "", lay.ppp);
        }
    }
}

/// Who picked card `k`: a dot of each one's colour, in a row from `at`.
fn picks(p: &mut Painter, f: &Frame, k: usize, at: [f32; 2], alpha: f32) {
    let ppp = f.lay.ppp;
    let g = &f.play.game;
    let them = g.guesses.iter().filter(|(_, ch)| usize::from(*ch) == k);
    for (j, (s, _)) in them.enumerate() {
        let col = colour(*s, f.play.me);
        let q = [at[0] + j as f32 * 16.0 * ppp, at[1]];
        p.disc(
            q,
            7.5 * ppp,
            0.8,
            toy_kit::paint::pm([0.17, 0.11, 0.09, alpha]),
        );
        p.disc(
            q,
            5.8 * ppp,
            0.8,
            toy_kit::paint::pm([col[0], col[1], col[2], alpha]),
        );
    }
}
