//! Where everything stands in front of the set, for each way the toy is seen: the big screen (or a tablet,
//! or a laptop alone: `Wide`), a phone alone (`Tall`) and a phone round a big screen (`Pad`); and the cel
//! drawn there each drawing.

use crate::cel::{self, Cel, Mark, Pose, Rgb, V2};
use crate::chorus::{Chorus, Player, DAY_SHARE, PLAYERS, SLOT_ORDER};
use crate::letters;
use toy_kit::paint::Painter;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Framing {
    Wide,
    Tall,
    Pad,
}

/// A player's leaf: where its cricket stands, how long it is (px) and which way it faces.
#[derive(Clone, Copy, Debug)]
pub struct Slot {
    pub leaf: V2,
    pub len: f32,
    pub face: f32,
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
    /// the set's camera: the lens (frame heights), its height over the turntable, its place sideways, the
    /// horizon (a share of the frame from the top)
    pub cam: [f32; 4],
}

/// The colour and mark of the cricket on a leaf, and the colour's name.
pub fn coat_of(slot: usize) -> (Rgb, &'static str, Mark) {
    cel::coat(SLOT_ORDER.iter().position(|s| *s == slot).unwrap_or(0))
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

/// A field cricket standing on the hanging vine `v` at its point `i`, its feet on the stem (`r` its radius),
/// `len` long: each its own size, as nearer and farther.
fn perch(v: &[V2], i: usize, face: f32, len: f32, r: f32) -> Perch {
    Perch {
        at: [v[i][0], v[i][1] - 0.2 * len - r * 0.8],
        len,
        face,
    }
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
        let right = hw - 0.22;
        let s = (right - left) / 8.0;
        let len = (1.3 * s).min(0.21) * k;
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
            });
        }
        let creeping = vec![
            creep(0.925 * k, w, 0.012 * k, 0.4),
            creep(0.755 * k, w, 0.012 * k, 2.2),
        ];
        let fl = 0.10 * k;
        // two hanging vines, either side of the screen's words at the top
        let a = hang(
            [x(-hw - 0.02), 0.01 * k],
            [x(-0.30), 0.09 * k],
            0.17 * k,
            14,
        );
        let b = hang([x(0.30), 0.03 * k], [x(hw + 0.02), 0.02 * k], 0.15 * k, 10);
        let vr = 0.006 * k;
        let perches = vec![
            perch(&a, 3, 1.0, fl * 1.05, vr),
            perch(&a, 6, -1.0, fl * 0.82, vr),
            perch(&a, 9, 1.0, fl * 0.95, vr),
            perch(&a, 12, 1.0, fl * 0.78, vr),
            perch(&b, 2, -1.0, fl * 0.86, vr),
            perch(&b, 5, 1.0, fl * 1.08, vr),
            perch(&b, 8, -1.0, fl * 0.9, vr),
        ];
        let tw = 0.042 * k;
        Layout {
            framing: Framing::Wide,
            w,
            h,
            slots,
            perches,
            hanging: vec![a, b],
            creeping,
            thermo: Some([x(hw - 0.12) - tw / 2.0, 0.56 * k, tw, 0.17 * k]),
            cam: [1.15, 0.05, 0.0, 0.57],
        }
    }

    fn tall(w: f32, h: f32) -> Layout {
        let len = 0.40 * w;
        let me = Slot {
            leaf: [0.50 * w, 0.79 * h],
            len,
            face: 1.0,
        };
        let slots = vec![me; PLAYERS];
        let a = hang([-0.06 * w, 0.05 * h], [1.06 * w, 0.10 * h], 0.20 * h, 12);
        let fl = 0.19 * w;
        let vr = (0.006 * h.min(w * 1.8)).max(1.5);
        let perches = vec![
            perch(&a, 2, 1.0, fl, vr),
            perch(&a, 5, 1.0, fl * 0.84, vr),
            perch(&a, 8, -1.0, fl * 1.06, vr),
            perch(&a, 10, -1.0, fl * 0.88, vr),
        ];
        let tw = 0.09 * w;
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
            thermo: Some([0.88 * w - tw / 2.0, 0.53 * h, tw, 0.13 * h]),
            cam: [0.85, 0.05, 0.0, 0.50],
        }
    }

    fn pad(w: f32, h: f32, slot: usize) -> Layout {
        let me = Slot {
            leaf: [0.52 * w, 0.72 * h],
            len: 0.60 * w,
            face: 1.0,
        };
        let mut slots = vec![me; PLAYERS];
        slots[slot.min(PLAYERS - 1)] = me;
        let a = hang([-0.05 * w, 0.27 * h], [1.05 * w, 0.29 * h], 0.08 * h, 12);
        let fl = 0.2 * w;
        let vr = (0.006 * w).max(1.5);
        Layout {
            framing: Framing::Pad,
            w,
            h,
            slots,
            perches: vec![
                perch(&a, 3, 1.0, fl, vr),
                perch(&a, 6, -1.0, fl * 0.86, vr),
                perch(&a, 9, -1.0, fl * 1.05, vr),
            ],
            hanging: vec![a],
            creeping: vec![
                creep(0.80 * h, w, 0.01 * h, 0.3),
                creep(0.95 * h, w, 0.01 * h, 2.0),
            ],
            thermo: None,
            cam: [0.85, 0.05, 0.0, 0.47],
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
        let k = ((n - 1.0) / DAY_SHARE).clamp(0.0, 1.0);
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
    /// the slot this device plays, if any
    pub mine: Option<usize>,
    pub line: f32,
}

/// How long a cricket whose phone has gone takes to hop off its leaf (s).
const HOP_S: f64 = 0.9;

fn vines(c: &mut Cel, l: &Layout, bob: f32) {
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
            let dip = bob * sz * if up { 1.0 } else { 0.7 };
            cel::leaf_dark(c, [q[0] + wob * sz * 0.2, q[1] + off + dip], sz, face, tilt);
        }
    }
}

/// How much of the room is in time (0..1); with no one playing, how together the field is, held small.
pub fn in_step(m: &Moment) -> f32 {
    let (here, keeping) = m.chorus.room(m.t);
    if m.chorus.day() {
        0.0
    } else if here == 0 {
        0.4 * ((m.chorus.together - 0.7) / 0.25).clamp(0.0, 1.0)
    } else {
        keeping as f32 / here as f32
    }
}

/// The hanging vines' leaves, each drooping from its node, dipping on the beat (`dip`, in lengths).
pub fn hanging_leaves(c: &mut Cel, l: &Layout, dip: f32) {
    let size = l.perches.first().map_or(0.1 * l.h, |p| p.len) * 0.62;
    for (j, v) in l.hanging.iter().enumerate() {
        for (i, q) in v.iter().enumerate().skip(1).take(v.len().saturating_sub(2)) {
            let face = if (i + j) % 2 == 0 { 1.0 } else { -1.0 };
            let wob = ((i * 5 + j * 3) as f32 * 1.9).sin();
            let tilt = face * (1.15 + 0.3 * wob);
            let len = size * (0.8 + 0.3 * ((i * 11 + j) as f32 * 0.7).cos());
            let (sn, cs) = tilt.sin_cos();
            let at = [
                q[0] + 0.4 * len * face * cs,
                q[1] + 0.4 * len * face * sn + dip * len,
            ];
            if i % 3 == 1 {
                cel::leaf_dark(c, at, len, face, tilt);
            } else {
                cel::leaf(c, at, len, face, tilt);
            }
        }
    }
}

/// How much of the players are in time (0..1), and nothing with no one playing or by day.
pub fn players_in_step(m: &Moment) -> f32 {
    let (here, keeping) = m.chorus.room(m.t);
    if m.chorus.day() || here == 0 {
        0.0
    } else {
        keeping as f32 / here as f32
    }
}

/// The moon-gold the lamps put on the field's crickets as the room keeps time with them.
const FIELD_GLOW: Rgb = [1.0, 0.86, 0.48];

/// The field's crickets standing on the hanging vines, dancing on the chorus's one beat, all on the same
/// drawing as a Fleischer crowd, and the bigger the more of the room is in time; with the players in time
/// the lamps catch them too, pulsing on the beat, and each chirp rings out gold: the whole field joins in.
fn field(p: &mut Painter, l: &Layout, m: &Moment, lamp: Rgb) {
    let share = in_step(m);
    let joined = players_in_step(m);
    let mut c = Cel::new(m.line, lamp);
    hanging_leaves(&mut c, l, beat_bob(m, share));
    c.flush(p);
    let pulse = (1.0 - m.chorus.beat).powi(2);
    for (i, pr) in l.perches.iter().enumerate() {
        let Some(f) = m.chorus.field.get(i) else {
            continue;
        };
        let resting = m.t < f.rest_until || m.chorus.day();
        let ago = m.t - f.last;
        if !resting && joined > 0.01 {
            let g = FIELD_GLOW;
            let a = joined * (0.12 + 0.3 * pulse);
            p.glow(
                pr.at,
                pr.at,
                pr.len * 0.7,
                pr.len * 0.55,
                [g[0], g[1], g[2], a],
            );
            if (0.0..0.6).contains(&ago) {
                let s = (ago / 0.6) as f32;
                let w = (pr.len * 0.03).max(1.2);
                let col = [g[0], g[1], g[2], 0.7 * joined * (1.0 - s)];
                p.glow_ring(pr.at, pr.len * (0.3 + 0.55 * s), w, w, col);
            }
        }
        let mut k = Pose::new(pr.at, pr.len, pr.face, m.t as f32 + i as f32);
        if !resting {
            k.buzz = buzz(ago, m.dur);
            k.wing = 0.72 + 0.28 * k.buzz;
            k.since = ago as f32;
            k.bounce = Some(m.chorus.beat);
            k.swing = 0.3 + 0.7 * share;
            k.glow = joined.max(share * share);
        }
        cel::cricket(&mut c, &k);
        c.flush(p);
    }
}

/// How far the leaves and vines dip on the beat (in their own lengths), as the whole of a Fleischer scene
/// bounced with the band: by drawings, down on the beat, only as the room keeps it.
pub fn beat_bob(m: &Moment, share: f32) -> f32 {
    let d = (m.chorus.beat.rem_euclid(1.0) * 6.0) as usize;
    let dip = [0.10, 0.04, -0.03, -0.05, -0.02, 0.03];
    dip[d.min(5)] * share
}

/// A player's cricket on its leaf, in its colour with its mark; lit and ringing when in time; hopping off
/// when its phone has gone.
fn player(p: &mut Painter, sl: &Slot, q: &Player, m: &Moment, lamp: Rgb, slot: usize) {
    let (colour, _, mk) = coat_of(slot);
    let mut at = [sl.leaf[0], sl.leaf[1] - sl.len * 0.17];
    let mut alpha = 1.0;
    if let Some(g) = q.gone_at {
        let s = ((m.t - g) / HOP_S) as f32;
        if s >= 1.0 {
            return;
        }
        // a hop up and away, off the leaf, fading as it goes into the grass
        at[0] += sl.face * s * sl.len * 1.4;
        at[1] -= sl.len * (2.4 * s - 1.4 * s * s);
        alpha = 1.0 - s * s;
    }
    let present = q.gone_at.is_none();
    let singing = present && (q.singing(m.t) || m.mine == Some(slot));
    let keeping = present && q.keeping(m.t, m.chorus.period);
    let ago = m.t - q.last;
    if keeping {
        // the lamps catch a cricket in time: a pool of its colour, brightest on the beat, so the room's
        // crickets in time light up together
        let pulse = 1.0 - m.chorus.beat;
        let g = [colour[0], colour[1], colour[2], 0.06 + 0.2 * pulse * pulse];
        p.glow(at, at, sl.len * 0.62, sl.len * 0.5, g);
    }
    if present && (0.0..0.7).contains(&ago) && q.in_time {
        // its chirp ringing out in its colour
        let s = (ago / 0.7) as f32;
        let w = (sl.len * 0.035).max(1.5);
        let col = [colour[0], colour[1], colour[2], 0.75 * (1.0 - s)];
        p.glow_ring(at, sl.len * (0.35 + 0.6 * s), w, w, col);
    }
    let mut cc = Cel::new(m.line, lamp);
    cc.alpha = alpha;
    let mut k = Pose::new(at, sl.len, sl.face, m.t as f32 + slot as f32 * 0.7);
    k.coat = Some(colour);
    if singing {
        k.buzz = buzz(ago, m.dur);
        k.wing = 0.72 + 0.28 * k.buzz;
        k.since = ago as f32;
    }
    if keeping {
        k.bounce = Some(m.chorus.beat);
        k.glow = 1.0;
    }
    let spot = cel::cricket(&mut cc, &k);
    cc.flush(p);
    cel::mark(p, spot, sl.len * 0.115, mk, [1.0, 1.0, 1.0], m.line, alpha);
}

/// The cel for the big screen and for a device alone.
pub fn draw(p: &mut Painter, l: &Layout, m: &Moment) {
    let lamp = lamp(m.night);
    let mut c = Cel::new(m.line, lamp);
    vines(&mut c, l, beat_bob(m, in_step(m)));
    c.flush(p);
    field(p, l, m, lamp);
    // the leaves along the bottom, each free for a phone that joins; a player's cricket on each that has one
    let shown: Vec<usize> = match l.framing {
        Framing::Wide => (0..PLAYERS).collect(),
        _ => vec![m.mine.unwrap_or(SLOT_ORDER[0])],
    };
    for &s in &shown {
        let sl = l.slots[s];
        cel::leaf(
            &mut c,
            [sl.leaf[0], sl.leaf[1] + sl.len * 0.05],
            sl.len * 0.78,
            sl.face,
            0.12 * ((s * 5) as f32).sin(),
        );
    }
    c.flush(p);
    for &s in &shown {
        let sl = l.slots[s];
        match m.chorus.players.iter().find(|q| q.slot == s) {
            Some(q) => player(p, &sl, q, m, lamp, s),
            None if l.framing != Framing::Wide => {
                // alone, before the first tap: its cricket waits on its leaf, wings folded
                let mut cc = Cel::new(m.line, lamp);
                let at = [sl.leaf[0], sl.leaf[1] - sl.len * 0.17];
                let mut k = Pose::new(at, sl.len, sl.face, m.t as f32);
                k.coat = Some(coat_of(s).0);
                let spot = cel::cricket(&mut cc, &k);
                cc.flush(p);
                let (_, _, mk) = coat_of(s);
                cel::mark(p, spot, sl.len * 0.115, mk, [1.0, 1.0, 1.0], m.line, 1.0);
            }
            None => {}
        }
    }
    if let Some(r) = l.thermo {
        thermometer(p, r, l.h, m.chorus.says, m.chorus.air, lamp, m.line);
    }
}

/// Dolbear's thermometer as a prop nailed to a fence post among the vines: a painted tin board, its glass
/// and the red column standing at the temperature the chorus says by his rule; a brass pointer marks the
/// air's.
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
    let yof = |f: f32| bot - (f.clamp(48.0, 82.0) - 50.0) / 30.0 * (bot - top);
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

/// The thermometer's fence post, a rail of the fence row run into it, and the tin board nailed on.
fn board(p: &mut Painter, r: [f32; 4], ground: f32, lamp: Rgb, line: f32) {
    let [x, y, w, h] = r;
    let mut c = Cel::new(line, lamp);
    let cx = x + w / 2.0;
    let wood = [0.40, 0.30, 0.21];
    // the post, weathered, its top cut at a slant, and the rail through it
    c.part([cx, y - w * 0.5], [cx, ground + w], w * 0.48, wood);
    c.part(
        [cx - w * 3.5, y + h * 0.62],
        [cx + w * 0.4, y + h * 0.55],
        w * 0.22,
        wood,
    );
    c.touch(
        [cx - w * 0.3, y - w * 0.2],
        [cx - w * 0.3, ground],
        w * 0.06,
        [0.52, 0.42, 0.30],
        0.7,
    );
    let (a, b) = ([cx, y + w * 0.4], [cx, y + h - w * 0.4]);
    c.part(a, b, w * 0.5, [0.80, 0.18, 0.16]);
    c.part(a, b, w * 0.43, [0.94, 0.89, 0.75]);
    c.flush(p);
    // two nails
    for ny in [y + w * 0.25, y + h - w * 0.25] {
        p.disc([cx, ny], w * 0.05, 0.8, INK);
    }
}

/// The scale, 50 to 80 °F (an August night's range): a tick each two degrees, a figure each ten.
fn scale(p: &mut Painter, tube: f32, w: f32, line: f32, yof: &dyn Fn(f32) -> f32) {
    for d in (50..=80).step_by(2) {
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
