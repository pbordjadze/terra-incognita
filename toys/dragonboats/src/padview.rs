//! A phone's view, cut in the same hide on the same gauze. At the top, your own back flag (your dye, your
//! sign: the same your paddler carries on the big screen) and your boat's name; in the middle, your boat's
//! drum, a ring closing on it to each beat, and what your catch did shown on the drum itself (in time, a
//! burst of spray in your dye; early or late, your sign on the drum's rim before or after the top; a check,
//! the head split); below, your paddler close up, pulling as your finger does, and a big arrow down until
//! the strokes come in time. One big word at a time.

use crate::glyphs::{Glyphs, ADVANCE, TALL};
use crate::hide::{Cut, Look, Table};
use crate::marks;
use crate::pad::{Pad, FULL_PULL};
use crate::scene::{dress, hull_dye, paddler, Pose, BLACK, WATER};
use crate::screen::Pieces;
use std::f32::consts::{PI, TAU};

/// Lays `text` centred at `at` (px), its capitals `tall` px high.
pub fn words(t: &mut Table, g: &Glyphs, text: &str, at: [f32; 2], tall: f32, look: &Look) {
    let k = tall / TALL;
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

/// What the phone shows now.
pub fn lay(
    t: &mut Table,
    p: &Pieces,
    g: &Glyphs,
    pad: &Pad,
    now: f64,
    size: [f32; 2],
    role_ok: bool,
) {
    let (w, h) = (size[0], size[1]);
    let u = w.min(h * 0.55);
    t.begin(w, h, u * 0.01);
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
    paddler(
        t,
        c,
        &p.flags,
        hip,
        sp * 1.1,
        own_pose(pad, now, h as f64),
        &d,
    );
    let water = Look::new(WATER).cut(Cut::Waves, 0.32).rim(0.03);
    t.lay(
        c.wave,
        [hip[0] - 40.0 * sp, hip[1] + 0.3 * sp],
        0.0,
        sp,
        &water,
    );
    drum(t, p, pad, now, drum_at(w, h), boat, dye);
    say(t, p, g, pad, now, [w, h], role_ok, boat, dye);
}

/// Where the drum is (px: its middle and radius); its ring and spray reach `REACH` of its radius, and the
/// words stand clear of that, the boat's name above and the big word below.
pub fn drum_at(w: f32, h: f32) -> [f32; 3] {
    let u = w.min(h * 0.55);
    [w * 0.5, h * 0.43, u * 0.27]
}

/// How far out from the drum's middle its closing ring and spray reach, in its radius.
const REACH: f32 = 1.5;

/// The drum: a ring closing on it to each beat; what your catch did, on it.
#[allow(clippy::too_many_arguments)] // (what the drum depends on)
fn drum(t: &mut Table, p: &Pieces, pad: &Pad, now: f64, at: [f32; 3], boat: usize, dye: [f32; 3]) {
    let c = &p.cuts;
    let [x, y, r] = at;
    let iv = pad.interval.max(0.3);
    let ts = pad.screen_now(now);
    let since_beat = ts
        .filter(|_| pad.racing)
        .map(|ts| (ts - pad.beat_near(ts).1 + iv).rem_euclid(iv))
        .unwrap_or(iv * 0.5) as f32;
    let struck = (1.0 - since_beat / 0.14).max(0.0);
    // the drum seen end on: its shell of the boat's dye, coins cut round it, the pale head inside, the
    // cut edges as lines of hide
    let swell = 1.0 + 0.07 * struck;
    crate::course::drum_face(t, &p.more, [x, y], r * swell, hull_dye(boat));
    if pad.racing && ts.is_some() {
        // the ring closes on the drum's rim at the beat
        let u = (since_beat / iv as f32).clamp(0.0, 1.0);
        let k = r * (1.0 + (REACH - 1.12) * (1.0 - u));
        t.lay(p.more.circle, [x, y], 0.0, k, &Look::new(BLACK).rim(0.022));
    }
    let Some((q, off, at)) = pad.last else { return };
    let age = (now - at) as f32;
    if age > 1.2 || !pad.racing {
        return;
    }
    if q < 0.0 {
        let look = Look::new([0.2, 0.15, 0.1]).rim(0.0);
        t.lay(p.more.crack, [x, y], 0.3, r * 0.95, &look);
    } else if q > 0.8 {
        // in time: spray bursts from the drum in your dye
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

#[allow(clippy::too_many_arguments)] // (what the words depend on)
fn say(
    t: &mut Table,
    p: &Pieces,
    g: &Glyphs,
    pad: &Pad,
    now: f64,
    size: [f32; 2],
    role_ok: bool,
    boat: usize,
    dye: [f32; 3],
) {
    let (w, h) = (size[0], size[1]);
    let u = w.min(h * 0.55);
    let big = u * 0.105;
    let ink = ink(0.0);
    let [_, dy, dr] = drum_at(w, h);
    let y = dy + dr * REACH + big * 0.7;
    if !role_ok {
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
    let line = match (phase, pad.last) {
        ("d", _) => {
            let win = pad.world.as_ref().and_then(|w| w.win).unwrap_or(0) as usize;
            if win == boat {
                "YOU WON"
            } else if win == 0 {
                "RED WON"
            } else {
                "GREEN WON"
            }
        }
        ("l", _) => "READY",
        (_, Some((q, off, at))) if now - at < 0.9 => {
            if q > 0.8 {
                "IN TIME"
            } else if q < 0.0 {
                "CHECK"
            } else if off < 0.0 {
                "EARLY"
            } else {
                "LATE"
            }
        }
        _ if pad.good < 3 || idle => "PULL",
        _ => "",
    };
    words(t, g, line, [w / 2.0, y], big, &ink);
    if (pad.good < 3 || idle) && phase != "d" && pad.finger.is_none() {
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
