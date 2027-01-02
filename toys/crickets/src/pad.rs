//! What a phone round a big screen shows: its own cricket, big, in its colour with its mark, and the mark
//! and its name across the top, so the phone and the cricket on the big screen are plainly the same one; a
//! ring of its colour closing on the cricket for each beat (tap as it closes); a few of the field above,
//! chirping on the screen's beat. Drawn on the same cel, over the same set, as the screen.

use crate::cel::{self, Cel, Pose};
use crate::chorus::SLOT_ORDER;
use crate::letters;
use crate::stage::{self, buzz, coat_of, lamp, Layout, Slot};
use toy_kit::paint::Painter;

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
    /// its name ("red star"), shown once it has a leaf, and the word at the bottom
    pub name: Option<&'a str>,
    pub bottom: &'a str,
    pub line: f32,
}

/// The one word a phone shows before its player is in time, big, struck on each beat as the rings meet.
pub const TAP: &str = "Tap";

const WHITE: [f32; 4] = [0.98, 0.96, 0.88, 1.0];
const INK: [f32; 4] = [0.06, 0.05, 0.05, 1.0];

pub fn draw_pad(p: &mut Painter, l: &Layout, m: &PadMoment) {
    let lamp = lamp(m.night);
    let mut c = Cel::new(m.line, lamp);
    for v in &l.hanging {
        cel::vine(&mut c, v, (0.006 * l.w).max(1.5));
    }
    stage::hanging_leaves(&mut c, l, 0.0);
    let slot = m.slot.unwrap_or(SLOT_ORDER[0]);
    let sl = l.slots[slot];
    cel::leaf(
        &mut c,
        [sl.leaf[0], sl.leaf[1] + sl.len * 0.05],
        sl.len * 1.2,
        1.0,
        0.0,
    );
    c.flush(p);
    // three of the field, chirping and bouncing on the beat the screen keeps
    for (i, pr) in l.perches.iter().enumerate() {
        let mut k = Pose::new(pr.at, pr.len, pr.face, m.t as f32 + i as f32);
        k.wing = 0.72;
        if let Some(ph) = m.beat {
            let since = (ph * m.period) as f64 - 0.01 * i as f64;
            k.buzz = buzz(since, m.dur);
            k.wing += 0.28 * k.buzz;
            k.since = since as f32;
            k.bounce = Some(ph);
            // the field dances big with a phone in time, small without, and the lamps catch it gold
            let with = m.in_time && m.ago < 2.0;
            k.swing = if with { 1.0 } else { 0.3 };
            k.glow = if with { 0.8 } else { 0.0 };
        }
        cel::cricket(&mut c, &k);
        c.flush(p);
    }
    own(p, l, m, &mut c, sl, slot);
}

/// The whole instruction: a ring of its colour closes on the cricket each beat onto the ring that stays
/// round it, and the moment they meet is the moment to tap.
fn rings(p: &mut Painter, m: &PadMoment, sl: Slot, at: [f32; 2], colour: [f32; 3], ph: f32) {
    let home = sl.len * 0.55;
    let r = home + sl.len * 0.75 * (1.0 - ph);
    let w = sl.len * 0.045;
    let ink = [INK[0], INK[1], INK[2], 0.85];
    let col = [colour[0], colour[1], colour[2], 0.35 + 0.6 * ph * ph];
    p.ring(at, home, sl.len * 0.012 + m.line * 2.0, 0.8, ink);
    p.ring(
        at,
        home,
        sl.len * 0.012,
        0.8,
        [WHITE[0], WHITE[1], WHITE[2], 0.8],
    );
    p.ring(
        at,
        r,
        w + m.line * 2.0,
        0.8,
        [ink[0], ink[1], ink[2], col[3] * 0.8],
    );
    p.ring(at, r, w, 0.8, col);
    // as they meet, the ring flashes
    let near = ph.min(1.0 - ph);
    if near < 0.08 {
        let a = 1.0 - near / 0.08;
        p.glow_ring(
            at,
            home,
            w * 1.5,
            w * 2.0,
            [colour[0], colour[1], colour[2], 0.7 * a],
        );
    }
}

/// The phone's own cricket, its beat's ring, its mark and name and its line.
fn own(p: &mut Painter, l: &Layout, m: &PadMoment, c: &mut Cel, sl: Slot, slot: usize) {
    let at = [sl.leaf[0], sl.leaf[1] - sl.len * 0.17];
    let (colour, _, mk) = coat_of(slot);
    let known = m.slot.is_some();
    if let (Some(ph), true) = (m.beat, known) {
        rings(p, m, sl, at, colour, ph);
    }
    if m.in_time && (0.0..0.7).contains(&m.ago) {
        let s = (m.ago / 0.7) as f32;
        let col = [colour[0], colour[1], colour[2], 0.3 * (1.0 - s)];
        p.glow(at, at, sl.len * (0.45 + 0.3 * s), sl.len * 0.35, col);
    }
    let b = buzz(m.ago, m.dur);
    let resting = m.ago > 8.0 || !known;
    let mut k = Pose::new(at, sl.len, 1.0, m.t as f32);
    k.coat = known.then_some(colour);
    k.asleep = !known;
    if !resting {
        k.buzz = b;
        k.wing = 0.72 + 0.28 * b;
        k.since = m.ago as f32;
    }
    if m.in_time && m.ago < 2.0 {
        k.bounce = m.beat;
        k.glow = 1.0 - (m.ago as f32 / 2.0);
    }
    let spot = cel::cricket(c, &k);
    c.flush(p);
    if known {
        cel::mark(p, spot, sl.len * 0.115, mk, [1.0, 1.0, 1.0], m.line, 1.0);
        // its mark and its name across the top, in its colour: what to look for on the big screen
        cel::mark(
            p,
            [l.w / 2.0, l.h * 0.085],
            l.w * 0.085,
            mk,
            colour,
            m.line * 2.0,
            1.0,
        );
    }
    let size = l.w * 0.085;
    if !known {
        snores(p, l, at, sl.len, m.t);
    }
    if let Some(name) = m.name {
        let fill = [colour[0], colour[1], colour[2], 1.0];
        letters::centred(
            p,
            &name.to_uppercase(),
            l.w / 2.0,
            l.h * 0.135,
            size,
            fill,
            INK,
        );
    }
    if m.bottom == TAP {
        let ph = m.beat.unwrap_or(0.5);
        let near = ph.min(1.0 - ph);
        let k = 1.0 + 0.25 * (1.0 - near / 0.12).max(0.0);
        let s3 = size * 1.5 * k;
        letters::centred(
            p,
            "TAP",
            l.w / 2.0,
            l.h * 0.885 - (s3 - size * 1.5) / 2.0,
            s3,
            WHITE,
            INK,
        );
        return;
    }
    if m.bottom.is_empty() {
        return;
    }
    let s2 = size * 0.8;
    for (i, line) in letters::wrap(m.bottom, s2, l.w * 0.88).iter().enumerate() {
        letters::centred(
            p,
            line,
            l.w / 2.0,
            l.h * 0.89 + i as f32 * s2 * 1.45,
            s2,
            WHITE,
            INK,
        );
    }
}

/// A sleeping cricket's snores: Z after Z drifting up from its head and growing as each fades, the
/// cartoon's own way of saying "waiting".
fn snores(p: &mut Painter, l: &Layout, at: [f32; 2], len: f32, t: f64) {
    const EVERY: f64 = 1.1;
    for k in 0..3 {
        let s = (t / EVERY + k as f64 / 3.0).fract() as f32;
        let size = l.w * (0.06 + 0.08 * s);
        let x = at[0] + len * (0.42 + 0.3 * s) + len * 0.05 * (s * 6.0).sin();
        let y = at[1] - len * (0.42 + 0.7 * s);
        let a = (s / 0.15).min(1.0) * (1.0 - s);
        let fill = [WHITE[0], WHITE[1], WHITE[2], a];
        let ink = [INK[0], INK[1], INK[2], a];
        letters::centred(p, "Z", x, y, size, fill, ink);
    }
}
