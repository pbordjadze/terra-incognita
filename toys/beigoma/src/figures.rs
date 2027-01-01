//! The figures cut for the stand: the tops (their faces with the character cast on them, and the
//! replacement face a spinning top is swapped for, its spin drawn as streaks), a top lying on its side,
//! the players' arms and hands, the cord, and the tops each player has won.

use crate::cut::{bar, ellipse, hash, oval, Ink, Look, Stand};
use crate::physics::Kind;
use crate::scene::{corners, tone, Shot};
use toy_kit::rounds::Stage;

/// The characters cast on each seat's tops (beigoma carry a name or a character in relief): king,
/// strength, mountain, great. Strokes in a box from -1 to 1, y down.
const CHARACTERS: [&[&[[f32; 2]]]; 4] = [
    // 王
    &[
        &[[-0.7, -0.72], [0.7, -0.72]],
        &[[-0.55, 0.0], [0.55, 0.0]],
        &[[-0.85, 0.74], [0.85, 0.74]],
        &[[0.0, -0.72], [0.0, 0.74]],
    ],
    // 力
    &[
        &[[-0.7, -0.35], [0.62, -0.35], [0.5, 0.62], [0.25, 0.82]],
        &[[0.02, -0.92], [-0.08, 0.15], [-0.7, 0.85]],
    ],
    // 山
    &[
        &[[0.0, -0.9], [0.0, 0.7]],
        &[[-0.72, -0.35], [-0.72, 0.7]],
        &[[0.72, -0.35], [0.72, 0.7]],
        &[[-0.72, 0.7], [0.72, 0.7]],
    ],
    // 大
    &[
        &[[-0.82, -0.25], [0.82, -0.25]],
        &[[0.0, -0.92], [-0.08, 0.1], [-0.75, 0.86]],
        &[[0.04, 0.02], [0.78, 0.86]],
    ],
];

/// How a top is to be cut and laid.
#[derive(Clone, Copy, Debug)]
pub struct TopLook {
    pub at: [f32; 2],
    pub r: f32,
    pub kind: Kind,
    pub tone: f32,
    /// rad/s and the face's turn (rad).
    pub spin: f32,
    pub turn: f32,
    /// Its lean on the screen (rad, toward where it leans).
    pub lean: [f32; 2],
    pub seed: f32,
    /// How high in the air (0 on the canvas, 1 at the top of a throw).
    pub lift: f32,
    pub seat: usize,
}

/// Faster than this (rad/s) the face is a blur: the spinning face is laid in its place.
const BLUR: f32 = 30.0;

pub fn ink_on(tone: f32) -> f32 {
    if tone < 0.35 {
        0.88
    } else {
        0.07
    }
}

/// Squashes `p` about `c` along the lean (a leaning disc seen from above is an ellipse).
fn squash(p: [f32; 2], c: [f32; 2], lean: [f32; 2]) -> [f32; 2] {
    let l = lean[0].hypot(lean[1]);
    if l < 1e-4 {
        return p;
    }
    let d = [lean[0] / l, lean[1] / l];
    let k = 1.0 - (l * 1.4).min(0.45);
    let v = [p[0] - c[0], p[1] - c[1]];
    let along = v[0] * d[0] + v[1] * d[1];
    let cut = along * (k - 1.0);
    [p[0] + d[0] * cut, p[1] + d[1] * cut]
}

/// The face's outline as cut (squashed by its lean).
fn outline(t: &TopLook) -> Vec<[f32; 2]> {
    let fast = t.spin.abs() > BLUR;
    let n = if fast { 26 } else { corners(t.kind) };
    let turn = if fast { 0.0 } else { t.turn };
    ellipse(t.at, [t.r, t.r], n, turn)
        .into_iter()
        .map(|p| squash(p, t.at, t.lean))
        .collect()
}

pub fn top(shot: &Shot, s: &mut Stand, t: TopLook) {
    let outline = outline(&t);
    // the shadow: further off the higher it is
    let off = 1.0 + 5.0 * t.lift;
    let shadow: Vec<[f32; 2]> = outline
        .iter()
        .map(|p| [p[0] + s.shadow[0] * off, p[1] + s.shadow[1] * off])
        .collect();
    s.flat(&shadow, t.at, 0.0, Look::plain(0.0, t.seed), 0.3);
    face(shot, s, &t, &outline);
}

/// The face: the iron's ink line, the iron, and what is cast on it (or, spinning, its blur).
fn face(shot: &Shot, s: &mut Stand, t: &TopLook, outline: &[[f32; 2]]) {
    let line = 1.4 * shot.ppp;
    let ink = ink_on(t.tone);
    s.convex(outline, Look::plain(ink, t.seed + 0.5), false);
    let inner: Vec<[f32; 2]> = outline
        .iter()
        .map(|p| {
            let v = [p[0] - t.at[0], p[1] - t.at[1]];
            let l = v[0].hypot(v[1]).max(1e-3);
            let k = (l - line) / l;
            [t.at[0] + v[0] * k, t.at[1] + v[1] * k]
        })
        .collect();
    s.convex(&inner, Look::inked(t.tone, Ink::Iron, 0.8, t.seed), false);
    if t.spin.abs() > BLUR {
        spinning_face(shot, s, t, ink);
    } else {
        character(s, t, ink, shot.ppp, t.turn, 1.0);
    }
}

/// The face swapped in while it spins, as an animator draws a thing going round too fast to see: the
/// character cast on it smeared round the way it turns (laid three times, each fainter and further back,
/// a step on every exposure), its rim's ring, and two swept strokes outside the rim chasing each other.
fn spinning_face(shot: &Shot, s: &mut Stand, t: &TopLook, ink: f32) {
    let w = 1.3 * shot.ppp;
    let way = t.spin.signum();
    ring(s, t, 0.66, w, ink);
    let a0 = shot.drawing as f32 * 1.25 * way + hash(t.seed, 1.0) * 6.0;
    for (g, alpha) in [(2.0, 0.22), (1.0, 0.45), (0.0, 0.95)] {
        character(s, t, ink, shot.ppp, a0 - way * g * 0.42, alpha);
    }
    let heso = ellipse(t.at, [t.r * 0.1, t.r * 0.1], 8, 0.0);
    s.convex(&heso, Look::plain(ink, t.seed + 2.0), false);
    // the swept strokes, cut thick at their head and thinning back along the way it came (on the sheet's
    // own ink: black on the canvas, whatever the top's tone)
    if t.lift > 0.6 {
        return;
    }
    let b0 = shot.drawing as f32 * 1.7 * way + hash(t.seed, 3.0) * 6.0;
    for k in 0..2 {
        let head = b0 + k as f32 * std::f32::consts::PI;
        let mut last: Option<[f32; 2]> = None;
        for j in 0..7 {
            let u = j as f32 / 6.0;
            let a = head - way * u * 1.3;
            let rr = t.r * (1.2 + 0.05 * u);
            let p = squash(
                [t.at[0] + a.cos() * rr, t.at[1] + a.sin() * rr],
                t.at,
                t.lean,
            );
            if let Some(q) = last {
                s.flat(
                    &bar(q, p, w * (2.4 - 2.0 * u)),
                    t.at,
                    0.0,
                    Look::plain(0.07, t.seed + 5.0),
                    0.85,
                );
            }
            last = Some(p);
        }
    }
}

fn ring(s: &mut Stand, t: &TopLook, at: f32, w: f32, ink: f32) {
    let n = 18;
    for j in 0..n {
        let a = j as f32 / n as f32 * std::f32::consts::TAU;
        let b = (j + 1) as f32 / n as f32 * std::f32::consts::TAU;
        let p = |a: f32| {
            squash(
                [t.at[0] + a.cos() * t.r * at, t.at[1] + a.sin() * t.r * at],
                t.at,
                t.lean,
            )
        };
        s.flat(
            &bar(p(a), p(b), w),
            t.at,
            0.0,
            Look::plain(ink, t.seed),
            0.8,
        );
    }
}

/// The character cast on the face, turned `turn` (rad; 0 reads upright from the screen's bottom edge).
fn character(s: &mut Stand, t: &TopLook, ink: f32, ppp: f32, turn: f32, alpha: f32) {
    let strokes = CHARACTERS[t.seat % CHARACTERS.len()];
    let (sn, cs) = turn.sin_cos();
    let size = t.r * 0.5;
    let w = (t.r * 0.13).max(1.2 * ppp);
    for stroke in strokes {
        for pair in stroke.windows(2) {
            let p = |q: [f32; 2]| {
                let x = q[0] * size;
                let y = q[1] * size;
                squash(
                    [t.at[0] + cs * x - sn * y, t.at[1] + sn * x + cs * y],
                    t.at,
                    t.lean,
                )
            };
            s.flat(
                &bar(p(pair[0]), p(pair[1]), w),
                t.at,
                0.0,
                Look::plain(ink, t.seed),
                alpha,
            );
        }
    }
}

/// The turn that sets a character upright for a reader whose way in toward the canvas is `up`.
pub fn upright(up: [f64; 2]) -> f32 {
    (up[0] as f32).atan2(-(up[1] as f32))
}

/// A top tipped over and lying on its rim, seen from above as everything on the stand is: its face
/// tilted (`t.lean`, a unit direction, toward the raised side) and squashed, and beyond its low edge the
/// iron cone of its underside running to the tip, a shade darker. A top fallen on the canvas, a top
/// knocked onto the stones, and every top in a player's heap is cut this way.
pub fn tipped(shot: &Shot, s: &mut Stand, t: TopLook) {
    let l = t.lean[0].hypot(t.lean[1]).max(1e-4);
    let d = [t.lean[0] / l, t.lean[1] / l];
    let sh = t.kind.shape();
    // the cone's height against the face's width: a tall takao shows more of its underside
    let deep = ((sh.rim / sh.radius) as f32 * 1.2 + 0.45) * t.r;
    let flat = TopLook {
        spin: 0.0,
        lean: [d[0] * 0.42, d[1] * 0.42],
        at: [t.at[0] + d[0] * t.r * 0.18, t.at[1] + d[1] * t.r * 0.18],
        ..t
    };
    let rim = outline(&flat);
    // the iron's side below the face's low edge, as a band: the face's outline again, a little smaller
    // and sunk toward the tip, the two joined round (no point: a beigoma's cone is too squat to show one)
    let sunk = [-d[0] * deep * 0.55, -d[1] * deep * 0.55];
    let mut body: Vec<[f32; 2]> = rim.clone();
    body.extend(rim.iter().map(|p| {
        let v = [p[0] - flat.at[0], p[1] - flat.at[1]];
        [
            flat.at[0] + v[0] * 0.82 + sunk[0],
            flat.at[1] + v[1] * 0.82 + sunk[1],
        ]
    }));
    let body = hull(&body);
    let off = 1.0 + 5.0 * t.lift;
    let shadow: Vec<[f32; 2]> = body
        .iter()
        .map(|p| [p[0] + s.shadow[0] * off, p[1] + s.shadow[1] * off])
        .collect();
    s.flat(&shadow, t.at, 0.0, Look::plain(0.0, t.seed), 0.3);
    let under = (t.tone * 0.62).min(0.5);
    s.inked(
        &body,
        Look::inked(under, Ink::Iron, 0.9, t.seed + 7.0),
        1.3 * shot.ppp,
        false,
    );
    face(shot, s, &flat, &rim);
}

/// The convex hull of `p` (Andrew's monotone chain), anticlockwise.
fn hull(p: &[[f32; 2]]) -> Vec<[f32; 2]> {
    let mut v: Vec<[f32; 2]> = p.to_vec();
    v.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    if v.len() < 3 {
        return v;
    }
    let cross = |o: [f32; 2], a: [f32; 2], b: [f32; 2]| {
        (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
    };
    let mut h: Vec<[f32; 2]> = Vec::with_capacity(v.len() + 1);
    let push = |h: &mut Vec<[f32; 2]>, start: usize, q: [f32; 2]| {
        while h.len() >= start + 2 && cross(h[h.len() - 2], h[h.len() - 1], q) <= 0.0 {
            h.pop();
        }
        h.push(q);
    };
    for &q in &v {
        push(&mut h, 0, q);
    }
    h.pop();
    let start = h.len();
    for &q in v.iter().rev() {
        push(&mut h, start, q);
    }
    h.pop();
    h
}

/// Where seat `seat`'s hand holds its top now (stand px): at rest by the player's edge, reaching in as
/// it throws.
pub fn hand_at(shot: &Shot, seat: usize) -> [f32; 2] {
    let t = shot.table;
    let (Some(h), Some(p)) = (t.hands.get(seat), t.places.get(seat)) else {
        return [0.0; 2];
    };
    let reach = match h.thrown {
        Some(at) => {
            let a = (t.clock - at) as f32;
            if a < 0.16 {
                a / 0.16
            } else {
                (1.0 - (a - 0.16) / 0.5).max(0.0)
            }
        }
        None => 0.0,
    };
    let gap = ((t.rim * 0.5) as f32).min(90.0);
    // a match lost, the hand drawn back empty past its player's edge, lowered into their lap
    let reach = match t.champion {
        Some((w, at)) if w != seat => {
            reach - 0.45 - 0.5 * ((t.clock - at) as f32 / 0.8).clamp(0.0, 1.0)
        }
        _ => reach,
    };
    // the call's beats: hands raised and lowered with it
    let bob = match t.m.stage() {
        Stage::Countdown { left } => (1.0 - (left.fract() as f32)).powi(3) * 6.0,
        _ => 0.0,
    };
    shot.pt([
        p.hand[0] + p.up[0] * (reach * gap + bob) as f64,
        p.hand[1] + p.up[1] * (reach * gap + bob) as f64,
    ])
}

/// A hand's own frame: `at` where it holds the top, `x` toward the player's right and `y` in toward the
/// canvas, in units of `size` px.
#[derive(Clone, Copy)]
struct Frame {
    at: [f32; 2],
    right: [f32; 2],
    up: [f32; 2],
    size: f32,
}

impl Frame {
    fn p(&self, x: f32, y: f32) -> [f32; 2] {
        [
            self.at[0] + (self.right[0] * x + self.up[0] * y) * self.size,
            self.at[1] + (self.right[1] * x + self.up[1] * y) * self.size,
        ]
    }
    /// A direction in the hand's frame, on the stand.
    fn d(&self, x: f32, y: f32) -> [f32; 2] {
        let v = [
            self.right[0] * x + self.up[0] * y,
            self.right[1] * x + self.up[1] * y,
        ];
        let l = v[0].hypot(v[1]).max(1e-6);
        [v[0] / l, v[1] / l]
    }
}

/// A seat's arm, hand, the top in it and its cord.
pub fn hand(shot: &Shot, s: &mut Stand, seat: usize) {
    let t = shot.table;
    let (h, p) = (&t.hands[seat], &t.places[seat]);
    let k = shot.ppp;
    // a hand in proportion to the tops (a child's palm is about three of them across); the toy's hand is
    // bigger the stronger it plays
    let base = ((t.scale() * 0.015 / 9.0) as f32).min(3.0);
    let up = lift(shot, seat);
    let size = if h.human {
        1.0
    } else {
        [0.82, 1.0, 1.22][h.level.min(2)]
    } * k
        * base
        * (1.0 + 0.12 * up);
    let f = Frame {
        at: hand_at(shot, seat),
        right: [p.right[0] as f32, p.right[1] as f32],
        up: [p.up[0] as f32, p.up[1] as f32],
        size,
    };
    // lifted toward the lamp, its shadow falls further off on the mat
    if up > 0.0 {
        let off = [s.shadow[0] * 5.0 * up, s.shadow[1] * 5.0 * up];
        let shade: Vec<[f32; 2]> = [
            (-16.0, -40.0),
            (16.0, -40.0),
            (17.0, -3.0),
            (12.0, 12.0),
            (-12.0, 12.0),
            (-17.0, -3.0),
        ]
        .iter()
        .map(|&(x, y)| {
            let q = f.p(x, y);
            [q[0] + off[0], q[1] + off[1]]
        })
        .collect();
        s.flat(&shade, f.at, 0.0, Look::plain(0.0, 49.0 + seat as f32), 0.3);
    }
    sleeve(shot, s, seat, &f);
    let palm = [
        f.p(-12.0, -31.0),
        f.p(12.0, -31.0),
        f.p(15.5, -16.0),
        f.p(14.5, -2.0),
        f.p(11.0, 1.5),
        f.p(-11.0, 1.5),
        f.p(-15.5, -3.0),
        f.p(-16.5, -16.0),
    ];
    let skin = Look::plain(0.82, 50.0 + seat as f32);
    s.outlined(&palm, skin, 1.3 * k);
    // the match won, the winner has picked their own top up off the canvas and holds it up
    let holding = h.holding() || crate::keep::gathered(t).is_some_and(|w| w == seat);
    if holding {
        held_top(shot, s, seat, &f);
    } else if h.thrown.is_some() {
        // the cord whipped back, hanging from the fingers
        cord(s, f.p(4.0, 8.0), f.p(16.0, -14.0), k, 60.0 + seat as f32);
    }
    // the fingers over the top's far rim (or open, the top gone), the thumb over its near rim
    let reach = if holding { 3.5 } else { 6.5 };
    for (j, x) in [-9.0f32, -3.0, 3.0, 9.0].iter().enumerate() {
        let y = reach - (x.abs() * 0.18);
        // (each finger from the knuckle, its tip curled over the top's far rim)
        let tip = oval(
            f.p(*x * 1.05, y),
            f.d(x * 0.08, 1.0),
            7.5 * size,
            3.3 * size,
            10,
        );
        s.inked(&tip, Look::plain(0.82, 55.0 + j as f32), 1.1 * k, true);
    }
    let thumb = oval(f.p(-11.0, -8.0), f.d(0.8, 0.6), 8.5 * size, 4.4 * size, 10);
    s.inked(&thumb, Look::plain(0.82, 70.0 + seat as f32), 1.2 * k, true);
    // the match won: the winner's own top held up between finger and thumb over the hand, for the table
    // to see
    if crate::keep::gathered(t).is_some_and(|w| w == seat) {
        let kind = h.kind();
        let r = kind.shape().radius as f32 * shot.k() * 1.1;
        top(
            shot,
            s,
            TopLook {
                at: f.p(-4.0, 16.0),
                r,
                kind,
                tone: tone::TOPS[seat % 4],
                spin: 0.0,
                turn: upright(p.up),
                lean: [0.0, 0.0],
                seed: 85.0 + seat as f32,
                lift: 1.0,
                seat,
            },
        );
        let pinch = oval(f.p(-1.0, 7.0), f.d(0.2, 1.0), 6.0 * size, 3.0 * size, 10);
        s.inked(&pinch, Look::plain(0.82, 75.0 + seat as f32), 1.1 * k, true);
    }
}

/// The arm in its kasuri sleeve, from beyond the player's edge to the wrist.
fn sleeve(shot: &Shot, s: &mut Stand, seat: usize, f: &Frame) {
    let p = &shot.table.places[seat];
    let k = shot.ppp;
    let wrist = f.p(0.0, -27.0);
    let shoulder = {
        let q = shot.pt(p.shoulder);
        [q[0] - f.up[0] * 60.0 * k, q[1] - f.up[1] * 60.0 * k]
    };
    let along = [wrist[0] - shoulder[0], wrist[1] - shoulder[1]];
    let l = along[0].hypot(along[1]).max(1.0);
    let n = [-along[1] / l, along[0] / l];
    let (w0, w1) = (24.0 * f.size, 13.0 * f.size);
    let arm = [
        [shoulder[0] + n[0] * w0, shoulder[1] + n[1] * w0],
        [wrist[0] + n[0] * w1, wrist[1] + n[1] * w1],
        [wrist[0] - n[0] * w1, wrist[1] - n[1] * w1],
        [shoulder[0] - n[0] * w0, shoulder[1] - n[1] * w0],
    ];
    let cloth = [0.24, 0.32, 0.28, 0.36][seat % 4];
    let look = if seat.is_multiple_of(2) {
        Look::inked(cloth, Ink::Kasuri, 0.8, 40.0 + seat as f32)
    } else {
        Look::inked(cloth, Ink::Stripes, 0.5, 40.0 + seat as f32)
    };
    s.inked(&arm, look, 1.2 * k, true);
}

fn held_top(shot: &Shot, s: &mut Stand, seat: usize, f: &Frame) {
    let t = shot.table;
    let h = &t.hands[seat];
    let kind = h.kind();
    let r = kind.shape().radius as f32 * shot.k();
    let k = shot.ppp;
    let at = f.at;
    top(
        shot,
        s,
        TopLook {
            at,
            r,
            kind,
            tone: tone::TOPS[seat % 4],
            spin: 0.0,
            turn: 0.4 * seat as f32,
            lean: [0.0, 0.0],
            seed: 80.0 + seat as f32,
            lift: 0.25,
            seat,
        },
    );
    // the wraps of cord round its rim
    let wraps = h.wraps.abs().min(6.0) as f32;
    let whole = wraps.floor() as usize;
    for w in 0..=whole {
        let part = if w == whole {
            wraps - whole as f32
        } else {
            1.0
        };
        if part <= 0.02 {
            continue;
        }
        let rr = r * (1.06 + 0.075 * w as f32);
        let segs = (20.0 * part).ceil() as usize;
        for j in 0..segs {
            let a = j as f32 / 20.0 * std::f32::consts::TAU;
            let b = ((j + 1) as f32 / 20.0).min(part) * std::f32::consts::TAU;
            let p = |a: f32| [at[0] + a.cos() * rr, at[1] + a.sin() * rr];
            s.flat(
                &bar(p(a), p(b), 2.6 * k),
                at,
                0.0,
                Look::plain(0.1, 90.0),
                1.0,
            );
            s.flat(
                &bar(p(a), p(b), 1.4 * k),
                at,
                0.0,
                Look::plain(0.95, 91.0),
                1.0,
            );
        }
    }
    // the loose end: to the finger winding it, or circling in the toy's other hand
    let end = match h.cord {
        Some(c) if h.human => shot.pt(c),
        _ if !h.human && h.circling < crate::ai::LEVELS[h.level].wraps => {
            let a = h.circling as f32 * std::f32::consts::TAU;
            let c = f.p(-30.0, -6.0);
            let tip = [
                c[0] + a.cos() * 12.0 * f.size,
                c[1] + a.sin() * 12.0 * f.size,
            ];
            let finger = ellipse(tip, [4.2 * f.size, 4.2 * f.size], 9, 0.0);
            s.inked(&finger, Look::plain(0.82, 95.0), 1.0 * k, true);
            tip
        }
        _ => f.p(14.0, -22.0),
    };
    cord(
        s,
        [at[0] - f.right[0] * r * 1.05, at[1] - f.right[1] * r * 1.05],
        end,
        k,
        92.0,
    );
}

/// A cord from `a` to `b`, sagging a little between.
pub fn cord(s: &mut Stand, a: [f32; 2], b: [f32; 2], k: f32, seed: f32) {
    let mid = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5 + 6.0 * k];
    let mut last = a;
    for j in 1..=6 {
        let u = j as f32 / 6.0;
        let p = [
            (1.0 - u) * (1.0 - u) * a[0] + 2.0 * u * (1.0 - u) * mid[0] + u * u * b[0],
            (1.0 - u) * (1.0 - u) * a[1] + 2.0 * u * (1.0 - u) * mid[1] + u * u * b[1],
        ];
        s.flat(&bar(last, p, 2.6 * k), a, 0.0, Look::plain(0.1, seed), 1.0);
        s.flat(
            &bar(last, p, 1.4 * k),
            a,
            0.0,
            Look::plain(0.95, seed + 1.0),
            1.0,
        );
        last = p;
    }
}

/// The cord paying out behind a thrown top, from the hand to it.
pub fn cord_to(shot: &Shot, s: &mut Stand, seat: usize, p: [f32; 2]) {
    let a = hand_at(shot, seat);
    cord(s, a, p, shot.ppp, 120.0 + seat as f32);
}

/// A ring of ink (a round still to be won, by a player's clogs).
pub fn mark_ring(s: &mut Stand, c: [f32; 2], r: f32, w: f32, seed: f32) {
    let o = TopLook {
        at: c,
        r,
        kind: Kind::Takao,
        tone: 0.0,
        spin: 0.0,
        turn: 0.0,
        lean: [0.0, 0.0],
        seed,
        lift: 0.0,
        seat: 0,
    };
    ring(s, &o, 1.0, w, 0.15);
}

/// How high seat `seat`'s hand is lifted (0..1): up while it is still to throw, higher the more cord is
/// wound on; down once its top is in; the match won, the winner's held high.
pub fn lift(shot: &Shot, seat: usize) -> f32 {
    let t = shot.table;
    if !t.to_throw(seat) {
        return 0.0;
    }
    if t.champion.is_some() {
        return 1.0;
    }
    let wound = t.hands[seat].wraps.abs() as f32 / 2.5;
    0.45 + 0.55 * wound.min(1.0)
}

#[cfg(test)]
mod tests {
    use super::hull;

    #[test]
    fn a_hull_keeps_the_corners_and_drops_whats_inside() {
        let pts = [
            [0.0, 0.0],
            [2.0, 0.0],
            [1.0, 1.0],
            [2.0, 2.0],
            [0.0, 2.0],
            [0.5, 1.5],
        ];
        let h = hull(&pts);
        assert_eq!(h.len(), 4);
        assert!(!h.contains(&[1.0, 1.0]) && !h.contains(&[0.5, 1.5]));
    }
}
