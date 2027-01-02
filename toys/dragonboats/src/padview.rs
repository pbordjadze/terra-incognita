//! A phone's view, cut in the same hide on the same gauze. At the top, your own back flag (your dye, your
//! sign: the same your paddler carries on the big screen) and your boat's name; in the middle, your boat's
//! drum, a ring closing on it to each beat, and what your catch did shown on the drum itself (in time, a
//! burst of spray in your dye; early or late, your sign on the drum's rim before or after the top; a check,
//! the head split); below, your paddler close up, pulling as your finger does, and a big arrow down until
//! the strokes come in time. The drum carries the judgement (its head flashing your dye, a check's split
//! and shake), and the win lands on it; one big word at most, and none while you pull well.

use crate::glyphs::{Glyphs, ADVANCE, TALL};
use crate::hide::{Cut, Look, Table};
use crate::marks;
use crate::pad::{Pad, FULL_PULL};
use crate::scene::{dress, hull_dye, paddler, Pose, BLACK, WATER};
use crate::screen::Pieces;
use std::f32::consts::{PI, TAU};

/// Lays `text` centred at `at` (px), its capitals `tall` px high.
pub fn words(t: &mut Table, g: &Glyphs, text: &str, at: [f32; 2], tall: f32, look: &Look) {
    // (centred words kept within the glass: no wider than 0.82 of it)
    let k = (tall / TALL).min(1.64 * at[0] / Glyphs::width(text).max(1.0));
    let w = Glyphs::width(text) * k;
    let mut x = at[0] - w / 2.0;
    for c in text.chars() {
        if let Some(s) = g.get(c) {
            t.lay(s, [x, at[1] + tall / 2.0], 0.0, k, look);
        }
        x += ADVANCE * k;
    }
}

/// The words' cut: dark hide strips, a little thick so they read at arm's length.
pub fn ink(back: f32) -> Look {
    Look::new(BLACK).rim(0.42).back(back)
}

/// The boat's name, as the phone says it.
pub fn boat_name(i: usize) -> &'static str {
    if i == 0 {
        "RED BOAT"
    } else {
        "GREEN BOAT"
    }
}

/// The pose of the phone's own paddler: following the finger while it pulls, then the recovery.
fn own_pose(pad: &Pad, now: f64, h: f64) -> Pose {
    if let Some(f) = pad.finger {
        let u = (f.pull / (FULL_PULL * h)).clamp(0.0, 1.0) as f32;
        let e = u * u * (3.0 - 2.0 * u);
        return Pose {
            lean: 0.72 - 0.36 * e,
            swing: 0.7 - 1.65 * e,
            tip: -0.45,
        };
    }
    let s = (now - pad.bench.caught) as f32;
    let len = pad.bench.len.clamp(0.25, 1.0);
    let behind = 0.7 - 1.65 * len;
    // the paddle comes forward over the water to wait at the catch
    let r = ((s - 0.05) / 0.55).clamp(0.0, 1.0);
    let e = r * r * (3.0 - 2.0 * r);
    if s > 4.0 {
        return Pose {
            lean: 0.15,
            swing: 0.25,
            tip: 0.15,
        };
    }
    Pose {
        lean: 0.36 + 0.3 * e,
        swing: behind + (0.62 - behind) * e,
        tip: -0.42 + 0.55 * (PI * r).sin() + 0.12 * e,
    }
}

/// Where the phone stands in the room.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Line {
    /// asked to join, no bench yet
    Joining,
    /// on a bench (the screen heard lately or waited for)
    Seated,
    /// the room ended for this phone: on the bank
    Bank,
}

/// What the phone shows now.
pub fn lay(t: &mut Table, p: &Pieces, g: &Glyphs, pad: &Pad, now: f64, size: [f32; 2], line: Line) {
    let (w, h) = (size[0], size[1]);
    let u = w.min(h * 0.55);
    t.begin(w, h, u * 0.01);
    if line == Line::Bank {
        bank(t, p, g, pad, now, size);
        return;
    }
    let c = &p.cuts;
    let boat = pad.part.map(|p| p.0).unwrap_or(0);
    let mark = pad.mark;
    let dye = mark.map(marks::dye).unwrap_or([0.9, 0.85, 0.7]);
    // your flag and your boat
    if let Some(m) = mark {
        let fk = h * 0.12 / 1.3;
        let sway = 0.04 * (now as f32 * 1.9).sin();
        t.lay(
            p.flags.of(m),
            [w * 0.5 + 0.31 * fk, h * 0.17],
            sway,
            fk,
            &Look::new(dye).rim(0.02),
        );
    }
    let big = u * 0.1;
    let [_, dy, dr] = drum_at(w, h);
    words(
        t,
        g,
        boat_name(boat),
        [w / 2.0, dy - dr * REACH - big * 0.75],
        big * 0.8,
        &Look::new(hull_dye(boat)).rim(0.5),
    );
    // your paddler, close up, in his boat over the water
    let sp = u / 3.3;
    let hip = [w * 0.36, h * 0.925];
    let hull = Look::new(hull_dye(boat)).cut(Cut::Scales, 0.3).rim(0.04);
    t.lay(
        c.hull,
        [hip[0] - 2.0 * sp, hip[1] + 0.35 * sp],
        0.0,
        sp,
        &hull,
    );
    let mut d = dress(boat, Some(mark.unwrap_or(5)), 0.0);
    // (the flag is at the top, large: none on his back here)
    d.flag = false;
    let pose = match pad.done {
        // the winners hold their paddles up, shaking them
        Some((true, at, _)) => {
            let s = (now - at) as f32;
            Pose {
                lean: 0.05,
                swing: -0.2 + 0.25 * (s * 9.0).sin().max(0.0),
                tip: 0.9,
            }
        }
        _ => own_pose(pad, now, h as f64),
    };
    paddler(t, c, &p.flags, hip, sp * 1.1, pose, &d);
    let water = Look::new(WATER).cut(Cut::Waves, 0.32).rim(0.03);
    t.lay(
        c.wave,
        [hip[0] - 40.0 * sp, hip[1] + 0.3 * sp],
        0.0,
        sp,
        &water,
    );
    drum(t, p, pad, now, drum_at(w, h), boat, dye);
    say(t, p, g, pad, now, [w, h], line, dye);
}

/// On the bank: the phone's flag still, the drum quiet, the paddler at rest, and a plain word.
fn bank(t: &mut Table, p: &Pieces, g: &Glyphs, pad: &Pad, now: f64, size: [f32; 2]) {
    let (w, h) = (size[0], size[1]);
    let u = w.min(h * 0.55);
    let boat = pad.part.map(|p| p.0).unwrap_or(0);
    if let Some(m) = pad.mark {
        let fk = h * 0.12 / 1.3;
        let sway = 0.02 * (now as f32 * 0.9).sin();
        let look = Look::new(marks::dye(m)).rim(0.02).back(0.3);
        t.lay(
            p.flags.of(m),
            [w * 0.5 + 0.31 * fk, h * 0.17],
            sway,
            fk,
            &look,
        );
    }
    let [x, y, r] = drum_at(w, h);
    crate::course::drum_face(t, &p.more, [x, y], r, hull_dye(boat));
    let big = u * 0.105;
    let ink = ink(0.0);
    words(
        t,
        g,
        "ON THE BANK",
        [w / 2.0, y + r * REACH + big * 0.7],
        big,
        &ink,
    );
    let sp = u / 3.3;
    let hip = [w * 0.36, h * 0.925];
    let rest = Pose {
        lean: 0.15,
        swing: 0.25,
        tip: 0.15,
    };
    let mut d = dress(boat, Some(pad.mark.unwrap_or(5)), 0.2);
    d.flag = false;
    paddler(t, &p.cuts, &p.flags, hip, sp * 1.1, rest, &d);
    let ground = Look::new([0.62, 0.5, 0.34]).cut(Cut::Dots, 0.2).rim(0.03);
    t.lay(
        p.cuts.wave,
        [hip[0] - 40.0 * sp, hip[1] + 0.3 * sp],
        0.0,
        sp,
        &ground,
    );
}

/// Where the drum is (px: its middle and radius); its ring and spray reach `REACH` of its radius, and the
/// words stand clear of that, the boat's name above and the big word below.
pub fn drum_at(w: f32, h: f32) -> [f32; 3] {
    let u = w.min(h * 0.55);
    [w * 0.5, h * 0.43, u * 0.27]
}

/// How far out from the drum's middle its closing ring and spray reach, in its radius.
const REACH: f32 = 1.5;

/// A colour `k` of the way from `a` to `b`.
fn mix(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] {
    let k = k.clamp(0.0, 1.0);
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * k)
}

/// A check's bruise on the drum's head.
const BRUISE: [f32; 3] = [0.36, 0.22, 0.14];

/// The drum: a ring closing on it to each beat; what your catch did, on it: in time its head flashes your
/// dye and spray bursts from it; early or late your sign on the rim where you struck, the head dulled and a
/// small shake; a check splits the head, bruises it and shakes the drum hard. When your boat wins, the drum
/// rolls in your dye, spray bursting from it.
#[allow(clippy::too_many_arguments)] // (what the drum depends on)
fn drum(t: &mut Table, p: &Pieces, pad: &Pad, now: f64, at: [f32; 3], boat: usize, dye: [f32; 3]) {
    let c = &p.cuts;
    let [x, y, r] = at;
    let iv = pad.interval.max(0.3);
    let ts = pad.screen_now(now);
    if let Some((won, at, _)) = pad.done {
        drum_done(t, p, now, [x, y, r], boat, dye, (won, at));
        return;
    }
    let since_beat = ts
        .filter(|_| pad.racing)
        .map(|ts| (ts - pad.beat_near(ts).1 + iv).rem_euclid(iv))
        .unwrap_or(iv * 0.5) as f32;
    let struck = (1.0 - since_beat / 0.14).max(0.0);
    // what the last catch did, while it shows
    let judged = pad
        .last
        .filter(|l| pad.racing && (0.0..1.2).contains(&(now - l.2)));
    let (head, shake) = match judged {
        Some((q, _, at)) => {
            let age = (now - at) as f32;
            if q > 0.8 {
                (mix(crate::course::HEAD, dye, 0.85 * (1.0 - age / 0.4)), 0.0)
            } else if q < 0.0 {
                let fade = (1.0 - age / 0.5).max(0.0);
                (
                    mix(crate::course::HEAD, BRUISE, 0.8 * (1.0 - age / 1.0)),
                    0.1 * fade * fade,
                )
            } else {
                let fade = (1.0 - age / 0.3).max(0.0);
                (
                    mix(
                        crate::course::HEAD,
                        [0.72, 0.64, 0.5],
                        0.5 * (1.0 - age / 0.6),
                    ),
                    0.03 * fade,
                )
            }
        }
        None => (crate::course::HEAD, 0.0),
    };
    let x = x + r * shake * (now as f32 * 70.0).sin();
    // the drum seen end on: its shell of the boat's dye, coins cut round it, the head inside, the cut edges
    // as lines of hide
    let swell = 1.0 + 0.07 * struck;
    crate::course::drum_lit(t, &p.more, [x, y], r * swell, hull_dye(boat), head);
    if pad.racing && ts.is_some() {
        // the ring closes on the drum's rim at the beat
        let u = (since_beat / iv as f32).clamp(0.0, 1.0);
        let k = r * (1.0 + (REACH - 1.12) * (1.0 - u));
        t.lay(p.more.circle, [x, y], 0.0, k, &Look::new(BLACK).rim(0.022));
    }
    let Some((q, off, at)) = judged else { return };
    let age = (now - at) as f32;
    if q < 0.0 {
        let look = Look::new([0.2, 0.15, 0.1]).rim(0.0);
        t.lay(p.more.crack, [x, y], 0.3, r * 0.95, &look);
    } else if q > 0.8 {
        // in time: the ring flashes your dye on the rim and spray bursts from the drum
        let flash = (1.0 - age / 0.3).max(0.0);
        if flash > 0.0 {
            let ring = Look::new(dye).rim(0.05 * flash);
            t.lay(p.more.circle, [x, y], 0.0, r * 1.08, &ring);
        }
        let grow = (age / 0.25).min(1.0);
        for k in 0..8 {
            let a = k as f32 * TAU / 8.0;
            let d = r * (1.05 + 0.22 * grow);
            let look = Look::new(dye).rim(0.06);
            let at = [x + d * a.sin(), y - d * a.cos()];
            t.lay(c.coin, at, a, r * 0.32 * (1.0 - age / 1.2), &look);
        }
    } else if let Some(m) = pad.mark {
        // early or late: your sign on the rim, before (left of) or after the top as far as you missed
        let a = (off / iv).clamp(-0.45, 0.45) as f32 * TAU;
        let d = r * 1.18;
        let fk = r * 0.42;
        let look = Look::new(dye).rim(0.025);
        t.lay(
            p.flags.of(m),
            [x + d * a.sin() + 0.31 * fk, y - d * a.cos() + 0.6 * fk],
            0.0,
            fk,
            &look,
        );
    }
}

/// The drum when the race is over: the winners' rolling in your dye, spray thrown off again and again; the
/// others' dulled.
fn drum_done(
    t: &mut Table,
    p: &Pieces,
    now: f64,
    [x, y, r]: [f32; 3],
    boat: usize,
    dye: [f32; 3],
    (won, at): (bool, f64),
) {
    let c = &p.cuts;
    let s = (now - at) as f32;
    if won {
        // the roll: the head beating in your dye, spray thrown off again and again
        let beat = (s / 0.25).fract();
        let head = mix(crate::course::HEAD, dye, 0.75 * (1.0 - beat));
        let swell = 1.0 + 0.09 * (1.0 - beat) * (1.0 - (s / 6.0).min(1.0));
        crate::course::drum_lit(t, &p.more, [x, y], r * swell, hull_dye(boat), head);
        for k in 0..12 {
            let a = k as f32 * TAU / 12.0 + (s / 0.5).floor() * 0.26;
            let grow = (s / 0.5).fract();
            let d = r * (1.05 + 0.5 * grow);
            let look = Look::new(dye).rim(0.06);
            t.lay(
                c.coin,
                [x + d * a.sin(), y - d * a.cos()],
                a,
                r * 0.3 * (1.0 - grow),
                &look,
            );
        }
    } else {
        let head = mix(crate::course::HEAD, [0.7, 0.62, 0.5], 0.6);
        crate::course::drum_lit(t, &p.more, [x, y], r, hull_dye(boat), head);
    }
}

/// The one big word below the drum, if any: joining, waiting, ready, pull, or the race's end.
#[allow(clippy::too_many_arguments)] // (what the words depend on)
fn say(
    t: &mut Table,
    p: &Pieces,
    g: &Glyphs,
    pad: &Pad,
    now: f64,
    size: [f32; 2],
    line: Line,
    dye: [f32; 3],
) {
    let (w, h) = (size[0], size[1]);
    let u = w.min(h * 0.55);
    let big = u * 0.105;
    let ink = ink(0.0);
    let [_, dy, dr] = drum_at(w, h);
    let y = dy + dr * REACH + big * 0.7;
    if line == Line::Joining {
        words(t, g, "JOINING", [w / 2.0, y], big, &ink);
        return;
    }
    if !pad.connected(now) {
        words(t, g, "WAITING", [w / 2.0, y], big, &ink);
        return;
    }
    let phase = pad.world.as_ref().map(|w| w.ph.as_str()).unwrap_or("");
    // a phone left still: its bench pulls nothing, so it asks again
    let idle = pad.last.is_none_or(|l| now - l.2 > 2.5);
    let asks = (pad.good < 3 || idle) && phase == "r";
    let line = match (phase, pad.done) {
        (_, Some((true, ..))) => "WON",
        (_, Some((false, ..))) => "SECOND",
        ("l", _) => "READY",
        _ if asks => "PULL",
        _ => "",
    };
    let look = if pad.done.is_some_and(|d| d.0) {
        Look::new(hull_dye(pad.part.map_or(0, |p| p.0))).rim(0.5)
    } else {
        ink
    };
    words(t, g, line, [w / 2.0, y], big, &look);
    if asks && pad.finger.is_none() {
        // the gesture: a big arrow down, falling to the drum's beat
        let iv = pad.interval.max(0.3) as f32;
        let bob = ((now as f32 % iv) / iv * PI).sin() * u * 0.05;
        let look = Look::new(dye).rim(0.03);
        t.lay(
            p.more.arrow,
            [w * 0.84, h * 0.71 + bob],
            0.0,
            h * 0.16,
            &look,
        );
    }
}
