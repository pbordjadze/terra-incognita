//! Where everything stands in front of the set, for each way the toy is seen: the big screen (or a tablet,
//! or a laptop alone: `Wide`), a phone alone (`Tall`) and a phone round a big screen (`Pad`); and the cel
//! drawn there each drawing.

use crate::cel::{self, Cel, Pose, Rgb, FLOWERS, V2};
use crate::chorus::{Chorus, PLAYERS, SLOT_ORDER};
use crate::letters;
use toy_kit::paint::Painter;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Framing {
    Wide,
    Tall,
    Pad,
}

/// A player's leaf: where its cricket stands, how long it is (px), which way it faces, and its flower.
#[derive(Clone, Copy, Debug)]
pub struct Slot {
    pub leaf: V2,
    pub len: f32,
    pub face: f32,
    pub flower: V2,
}

/// A field cricket's perch on the hanging vine.
#[derive(Clone, Copy, Debug)]
pub struct Perch {
    pub at: V2,
    pub len: f32,
    pub face: f32,
}

#[derive(Clone, Debug)]
pub struct Layout {
    pub framing: Framing,
    pub w: f32,
    pub h: f32,
    pub slots: Vec<Slot>,
    pub perches: Vec<Perch>,
    /// the hanging vines (px), each a run of points
    pub hanging: Vec<Vec<V2>>,
    /// the creeping vines along the bottom
    pub creeping: Vec<Vec<V2>>,
    /// the thermometer's board: left, top, width, height (px)
    pub thermo: Option<[f32; 4]>,
    /// the set's camera: how close, its middle (x, y in set units), the horizon
    pub cam: [f32; 4],
}

/// Which colour a leaf's flower is, and its name.
pub fn flower_of(slot: usize) -> (Rgb, &'static str) {
    let i = SLOT_ORDER.iter().position(|s| *s == slot).unwrap_or(0) % FLOWERS.len();
    FLOWERS[i]
}

fn hang(from: V2, to: V2, sag: f32, n: usize) -> Vec<V2> {
    (0..=n)
        .map(|i| {
            let s = i as f32 / n as f32;
            [
                from[0] + (to[0] - from[0]) * s,
                from[1] + (to[1] - from[1]) * s + sag * (s * std::f32::consts::PI).sin(),
            ]
        })
        .collect()
}

fn creep(y: f32, w: f32, amp: f32, phase: f32) -> Vec<V2> {
    (0..=24)
        .map(|i| {
            let s = i as f32 / 24.0;
            let x = -0.04 * w + s * 1.08 * w;
            [x, y + amp * (s * 11.0 + phase).sin()]
        })
        .collect()
}

impl Layout {
    pub fn new(w: f32, h: f32, framing: Framing, pad_slot: Option<usize>) -> Layout {
        match framing {
            Framing::Wide => Layout::wide(w, h),
            Framing::Tall => Layout::tall(w, h),
            Framing::Pad => Layout::pad(w, h, pad_slot.unwrap_or(SLOT_ORDER[0])),
        }
    }

    fn wide(w: f32, h: f32) -> Layout {
        let k = h;
        let hw = w / h / 2.0;
        let x = |u: f32| w / 2.0 + u * k;
        // the leaves run between the join code's corner (bottom left) and the thermometer (right)
        let left = -hw + 0.27;
        let right = hw - 0.27;
        let s = (right - left) / 8.0;
        let len = (0.92 * s).min(0.15) * k;
        let mut slots = Vec::new();
        for i in 0..PLAYERS {
            let lower = i % 2 == 0;
            let col = (i / 2) as f32;
            let u = if lower {
                left + (col + 0.5) * s
            } else {
                left + (col + 1.0) * s
            };
            let y = if lower { 0.905 } else { 0.735 } + 0.012 * (u * 11.0).sin();
            let face = if u < 0.0 { 1.0 } else { -1.0 };
            slots.push(Slot {
                leaf: [x(u), y * k],
                len,
                face,
                flower: [x(u - face * 0.42 * s), (y - 0.035) * k],
            });
        }
        let creeping = vec![
            creep(0.925 * k, w, 0.012 * k, 0.4),
            creep(0.755 * k, w, 0.012 * k, 2.2),
        ];
        let fl = 0.10 * k;
        let a = hang(
            [x(-hw - 0.02), 0.01 * k],
            [x(-0.02), 0.12 * k],
            0.20 * k,
            14,
        );
        let b = hang(
            [x(hw * 0.2), 0.01 * k],
            [x(hw - 0.30), 0.03 * k],
            0.12 * k,
            10,
        );
        let pick = |v: &Vec<V2>, i: usize, face: f32| Perch {
            at: [v[i][0], v[i][1] - 0.035 * k],
            len: fl,
            face,
        };
        let perches = vec![
            pick(&a, 3, 1.0),
            pick(&a, 6, -1.0),
            pick(&a, 9, 1.0),
            pick(&a, 12, 1.0),
            pick(&b, 2, -1.0),
            pick(&b, 5, 1.0),
            pick(&b, 8, -1.0),
        ];
        let tw = 0.085 * k;
        Layout {
            framing: Framing::Wide,
            w,
            h,
            slots,
            perches,
            hanging: vec![a, b],
            creeping,
            thermo: Some([x(hw - 0.17) - tw / 2.0, 0.17 * k, tw, 0.52 * k]),
            cam: [1.0, 0.0, 0.5, 0.60],
        }
    }

    fn tall(w: f32, h: f32) -> Layout {
        let len = 0.40 * w;
        let me = Slot {
            leaf: [0.50 * w, 0.79 * h],
            len,
            face: 1.0,
            flower: [0.15 * w, 0.755 * h],
        };
        let slots = vec![me; PLAYERS];
        let a = hang([-0.06 * w, 0.05 * h], [1.06 * w, 0.10 * h], 0.20 * h, 12);
        let fl = 0.19 * w;
        let pick = |i: usize, face: f32| Perch {
            at: [a[i][0], a[i][1] - 0.012 * h],
            len: fl,
            face,
        };
        let perches = vec![pick(2, 1.0), pick(5, 1.0), pick(8, -1.0), pick(10, -1.0)];
        let tw = 0.12 * w;
        Layout {
            framing: Framing::Tall,
            w,
            h,
            slots,
            perches,
            hanging: vec![a],
            creeping: vec![
                creep(0.82 * h, w, 0.008 * h, 1.0),
                creep(0.93 * h, w, 0.01 * h, 2.5),
            ],
            thermo: Some([0.87 * w - tw / 2.0, 0.40 * h, tw, 0.24 * h]),
            cam: [0.58, -0.17, 0.42, 0.60],
        }
    }

    fn pad(w: f32, h: f32, slot: usize) -> Layout {
        let me = Slot {
            leaf: [0.52 * w, 0.76 * h],
            len: 0.58 * w,
            face: 1.0,
            flower: [0.11 * w, 0.655 * h],
        };
        let mut slots = vec![me; PLAYERS];
        slots[slot.min(PLAYERS - 1)] = me;
        let a = hang([-0.05 * w, 0.24 * h], [1.05 * w, 0.27 * h], 0.10 * h, 12);
        let fl = 0.2 * w;
        let pick = |i: usize, face: f32| Perch {
            at: [a[i][0], a[i][1] - 0.014 * h],
            len: fl,
            face,
        };
        Layout {
            framing: Framing::Pad,
            w,
            h,
            slots,
            perches: vec![pick(3, 1.0), pick(6, -1.0), pick(9, -1.0)],
            hanging: vec![a],
            creeping: vec![
                creep(0.80 * h, w, 0.01 * h, 0.3),
                creep(0.95 * h, w, 0.01 * h, 2.0),
            ],
            thermo: None,
            cam: [0.66, -0.12, 0.52, 0.60],
        }
    }
}

/// The lamps' colour on the cel through the night (the foreground light wheels): kept warmer and brighter
/// than the set's, so the figures read.
pub fn lamp(n: f64) -> Rgb {
    let n = n as f32;
    let dusk = [1.08, 0.95, 0.86];
    let moon = [0.88, 0.95, 1.06];
    let dawn = [1.10, 0.96, 0.96];
    let day = [1.2, 1.18, 1.1];
    let mix = |a: Rgb, b: Rgb, s: f32| -> Rgb {
        let s = s.clamp(0.0, 1.0);
        [
            a[0] + (b[0] - a[0]) * s,
            a[1] + (b[1] - a[1]) * s,
            a[2] + (b[2] - a[2]) * s,
        ]
    };
    if n < 1.0 {
        mix(dusk, moon, n / 0.16)
    } else {
        let k = ((n - 1.0) / 0.057).clamp(0.0, 1.0);
        if k < 0.3 {
            mix(moon, dawn, k / 0.3)
        } else if k < 0.6 {
            mix(dawn, day, (k - 0.3) / 0.3)
        } else {
            mix(day, dusk, (k - 0.6) / 0.4)
        }
    }
}

/// How a cricket that last chirped `ago` seconds ago, chirps lasting `dur`, shakes its wings (0..1).
pub fn buzz(ago: f64, dur: f32) -> f32 {
    let a = ago as f32;
    if !(0.0..dur + 0.08).contains(&a) {
        return 0.0;
    }
    if a < dur {
        1.0
    } else {
        1.0 - (a - dur) / 0.08
    }
}

/// Everything the cel shows at one drawing.
pub struct Moment<'a> {
    pub chorus: &'a Chorus,
    pub t: f64,
    pub dur: f32,
    pub night: f64,
    /// the slot this device plays, if any, and when its own cricket last chirped (keeper's clock)
    pub mine: Option<usize>,
    pub line: f32,
}

fn vines(c: &mut Cel, l: &Layout) {
    let r = (0.006 * l.h.min(l.w * 1.8)).max(1.5);
    for v in &l.hanging {
        cel::vine(c, v, r);
    }
    for (j, v) in l.creeping.iter().enumerate() {
        cel::vine(c, v, r * 1.2);
        // leaves all along it, between the players' (a few each side of each, smaller and darker)
        let size = l.w.min(l.h * 1.2)
            * if l.framing == Framing::Wide {
                0.075
            } else {
                0.16
            };
        let every = if l.framing == Framing::Wide { 1 } else { 2 };
        for (i, q) in v.iter().enumerate().skip(1).step_by(every) {
            let up = (i + j) % 2 == 0;
            let face = if up { 1.0 } else { -1.0 };
            let wob = ((i * 7 + j * 3) as f32 * 1.7).sin();
            let tilt = if up { -0.5 } else { 0.45 } + 0.35 * wob;
            let sz = size * (0.8 + 0.35 * ((i * 13 + j) as f32 * 0.9).cos());
            let off = if up { -0.25 } else { 0.3 } * sz;
            cel::leaf_dark(c, [q[0] + wob * sz * 0.2, q[1] + off], sz, face, tilt);
        }
    }
}

/// The cel for the big screen and for a device alone.
pub fn draw(p: &mut Painter, l: &Layout, m: &Moment) {
    let lamp = lamp(m.night);
    let mut c = Cel::new(m.line, lamp);
    vines(&mut c, l);
    // the hanging vine's leaves, and the field's crickets on them
    for (i, pr) in l.perches.iter().enumerate() {
        cel::grape_leaf(
            &mut c,
            [pr.at[0], pr.at[1] + pr.len * 0.22],
            pr.len * 1.25,
            0.2 * (i as f32 - 3.0).sin(),
        );
    }
    c.flush(p);
    for (i, pr) in l.perches.iter().enumerate() {
        let Some(f) = m.chorus.field.get(i) else {
            continue;
        };
        let resting = m.t < f.rest_until || m.chorus.day();
        let b = if resting {
            0.0
        } else {
            buzz(m.t - f.last, m.dur)
        };
        cel::cricket(
            &mut c,
            &Pose {
                at: pr.at,
                len: pr.len,
                face: pr.face,
                wing: if resting { 0.0 } else { 0.72 + 0.28 * b },
                buzz: b,
                glow: 0.0,
                t: (m.t as f32) + i as f32,
            },
        );
        c.flush(p);
    }
    // the leaves along the bottom: a player's cricket on each that has one
    let shown: Vec<usize> = match l.framing {
        Framing::Wide => (0..PLAYERS).collect(),
        _ => vec![m.mine.unwrap_or(SLOT_ORDER[0])],
    };
    for &s in &shown {
        let sl = l.slots[s];
        cel::flower(&mut c, sl.flower, sl.len * 0.17, flower_of(s).0);
        cel::leaf(
            &mut c,
            [sl.leaf[0], sl.leaf[1] + sl.len * 0.05],
            sl.len * 0.95,
            sl.face,
            0.12 * ((s * 5) as f32).sin(),
        );
    }
    c.flush(p);
    for &s in &shown {
        let sl = l.slots[s];
        let player = m.chorus.players.iter().find(|q| q.slot == s);
        // on a phone its own cricket sits on its leaf from the first frame, waiting for a tap
        let (singing, b, gone, in_time) = match player {
            Some(q) => (
                q.singing(m.t) || m.mine == Some(s),
                buzz(m.t - q.last, m.dur),
                q.gone_at.is_some(),
                q.in_time,
            ),
            None if l.framing != Framing::Wide => (false, 0.0, false, false),
            None => continue,
        };
        let mut cc = Cel::new(
            m.line,
            if gone {
                [lamp[0] * 0.55, lamp[1] * 0.55, lamp[2] * 0.6]
            } else {
                lamp
            },
        );
        cel::cricket(
            &mut cc,
            &Pose {
                at: [sl.leaf[0], sl.leaf[1] - sl.len * 0.17],
                len: sl.len,
                face: sl.face,
                wing: if singing && !gone {
                    0.72 + 0.28 * b
                } else {
                    0.0
                },
                buzz: b,
                glow: if in_time && singing { 1.0 } else { 0.0 },
                t: m.t as f32 + s as f32 * 0.7,
            },
        );
        cc.flush(p);
    }
    if let Some(r) = l.thermo {
        thermometer(p, r, l.h, m.chorus.says, m.chorus.air, lamp, m.line);
    }
}

/// Dolbear's thermometer as a prop on a post: a painted tin board, its glass and the red column standing
/// at the temperature the chorus says by his rule; a brass pointer marks the air's.
pub fn thermometer(
    p: &mut Painter,
    r: [f32; 4],
    ground: f32,
    says: f32,
    air: f32,
    lamp: Rgb,
    line: f32,
) {
    let [x, y, w, h] = r;
    let cx = x + w / 2.0;
    board(p, r, ground, lamp, line);
    let top = y + h * 0.13;
    let bot = y + h * 0.80;
    let yof = |f: f32| bot - (f.clamp(38.0, 92.0) - 40.0) / 50.0 * (bot - top);
    let tube = cx + w * 0.12;
    scale(p, tube, w, line, &yof);
    let size = w * 0.15;
    let tw = letters::width("°F", size);
    letters::letter(
        p,
        "°F",
        [cx - tw / 2.0, y + h * 0.035],
        size,
        0.33,
        INK,
        None,
    );
    glass(p, tube, [top, bot, w, h], yof(says), lamp, line);
    pointer(p, tube + w * 0.12, yof(air), w, lamp, line);
}

/// The ink as a painter's colour.
const INK: [f32; 4] = [cel::INK[0], cel::INK[1], cel::INK[2], 1.0];

/// The thermometer's post and its round-topped board.
fn board(p: &mut Painter, r: [f32; 4], ground: f32, lamp: Rgb, line: f32) {
    let [x, y, w, h] = r;
    let mut c = Cel::new(line, lamp);
    let cx = x + w / 2.0;
    c.part(
        [cx, y + h * 0.9],
        [cx, ground + w],
        w * 0.16,
        [0.36, 0.27, 0.19],
    );
    let (a, b) = ([cx, y + w * 0.4], [cx, y + h - w * 0.4]);
    c.part(a, b, w * 0.5, [0.80, 0.18, 0.16]);
    c.part(a, b, w * 0.43, [0.94, 0.89, 0.75]);
    c.flush(p);
}

/// The scale: a tick each two degrees, a figure each ten.
fn scale(p: &mut Painter, tube: f32, w: f32, line: f32, yof: &dyn Fn(f32) -> f32) {
    for d in (40..=90).step_by(2) {
        let yy = yof(d as f32);
        let long = d % 10 == 0;
        let x0 = tube - w * if long { 0.2 } else { 0.12 };
        p.line(
            [x0, yy],
            [tube - w * 0.07, yy],
            (line * 0.55).max(0.8),
            0.8,
            INK,
        );
        if long {
            let size = w * 0.15;
            let txt = format!("{d}");
            let tw = letters::width(&txt, size);
            let at = [x0 - w * 0.04 - tw, yy - size / 2.0];
            letters::letter(p, &txt, at, size, 0.33, INK, None);
        }
    }
}

/// The glass, the bulb and the red column up to `col`.
fn glass(p: &mut Painter, tube: f32, g: [f32; 4], col: f32, lamp: Rgb, line: f32) {
    let [top, bot, w, h] = g;
    let red = [0.86 * lamp[0].min(1.1), 0.12, 0.12, 1.0];
    let (a, b) = ([tube, top - h * 0.03], [tube, bot + h * 0.06]);
    p.line(a, b, w * 0.065 + line, 0.8, INK);
    p.line(a, b, w * 0.065, 0.8, [0.86, 0.90, 0.92, 1.0]);
    p.disc([tube, bot + h * 0.085], w * 0.13 + line, 0.8, INK);
    p.disc([tube, bot + h * 0.085], w * 0.13, 0.8, red);
    p.line([tube, col], [tube, bot + h * 0.07], w * 0.04, 0.8, red);
    let shine = [1.0, 0.75, 0.7, 0.8];
    p.disc([tube - w * 0.04, bot + h * 0.07], w * 0.035, 0.8, shine);
}

/// The brass pointer at the air's temperature, on the right of the glass.
fn pointer(p: &mut Painter, px: f32, ya: f32, w: f32, lamp: Rgb, line: f32) {
    let brass = [0.85 * lamp[0].min(1.1), 0.66, 0.26, 1.0];
    let (up, down) = (
        [px + w * 0.16, ya - w * 0.08],
        [px + w * 0.16, ya + w * 0.08],
    );
    for (a, b) in [([px, ya], up), ([px, ya], down), (up, down)] {
        p.line(a, b, w * 0.02 + line * 0.5, 0.8, INK);
    }
    for i in 0..5 {
        let s = i as f32 / 4.0;
        let to = [px + w * 0.15, ya + (s - 0.5) * w * 0.13];
        p.line([px + w * 0.02, ya], to, w * 0.018, 0.8, brass);
    }
}

/// What a phone round a big screen shows.
pub struct PadMoment<'a> {
    pub slot: Option<usize>,
    /// how far through the beat now (0 on it; None: no beat known), the beat's cycle
    pub beat: Option<f32>,
    pub period: f32,
    pub dur: f32,
    /// its own last chirp (seconds ago) and whether it was in time
    pub ago: f64,
    pub in_time: bool,
    pub t: f64,
    pub night: f64,
    pub top: &'a [String],
    pub bottom: &'a str,
    pub line: f32,
}

pub fn draw_pad(p: &mut Painter, l: &Layout, m: &PadMoment) {
    let lamp = lamp(m.night);
    let mut c = Cel::new(m.line, lamp);
    vines(&mut c, l);
    for (i, pr) in l.perches.iter().enumerate() {
        cel::grape_leaf(
            &mut c,
            [pr.at[0], pr.at[1] + pr.len * 0.22],
            pr.len * 1.25,
            0.25 * (i as f32 - 1.0),
        );
    }
    let slot = m.slot.unwrap_or(SLOT_ORDER[0]);
    let sl = l.slots[slot];
    cel::flower(&mut c, sl.flower, sl.len * 0.13, flower_of(slot).0);
    cel::leaf(
        &mut c,
        [sl.leaf[0], sl.leaf[1] + sl.len * 0.05],
        sl.len * 1.2,
        1.0,
        0.0,
    );
    c.flush(p);
    // three of the field, chirping on the beat the screen keeps
    for (i, pr) in l.perches.iter().enumerate() {
        let b = match m.beat {
            Some(ph) => buzz((ph * m.period) as f64 - 0.01 * i as f64, m.dur),
            None => 0.0,
        };
        cel::cricket(
            &mut c,
            &Pose {
                at: pr.at,
                len: pr.len,
                face: pr.face,
                wing: 0.72 + 0.28 * b,
                buzz: b,
                glow: 0.0,
                t: m.t as f32 + i as f32,
            },
        );
        c.flush(p);
    }
    let b = buzz(m.ago, m.dur);
    let resting = m.ago > 8.0;
    cel::cricket(
        &mut c,
        &Pose {
            at: [sl.leaf[0], sl.leaf[1] - sl.len * 0.17],
            len: sl.len,
            face: 1.0,
            wing: if resting { 0.0 } else { 0.72 + 0.28 * b },
            buzz: b,
            glow: if m.in_time && m.ago < 1.5 {
                1.0 - (m.ago as f32 / 1.5)
            } else {
                0.0
            },
            t: m.t as f32,
        },
    );
    c.flush(p);
    // the words, lettered over the scene as the Screen Songs lettered theirs
    let size = l.w * 0.052;
    let white = [0.98, 0.96, 0.88, 1.0];
    let ink = [0.06, 0.05, 0.05, 1.0];
    for (i, line) in m.top.iter().enumerate() {
        letters::centred(
            p,
            line,
            l.w / 2.0,
            l.h * 0.055 + i as f32 * size * 1.55,
            size,
            white,
            ink,
        );
    }
    if !m.bottom.is_empty() {
        let s2 = size * 0.85;
        for (i, line) in letters::wrap(m.bottom, s2, l.w * 0.86).iter().enumerate() {
            letters::centred(
                p,
                line,
                l.w / 2.0,
                l.h * 0.905 + i as f32 * s2 * 1.5,
                s2,
                white,
                ink,
            );
        }
    }
}
