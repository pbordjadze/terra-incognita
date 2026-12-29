//! A phone's view, cut in the same hide on the same gauze: your paddler close up in his place in the boat,
//! his neighbours either side pulling to the drum, the water under the blade; above him the drum's beats
//! coming along a strip to the catch, and a mark where your own catch fell; a few big plain words.

use crate::figures::{bench_x, Cuts};
use crate::glyphs::{Glyphs, ADVANCE, TALL};
use crate::hide::{Cut, Look, Table};
use crate::pad::{Pad, FULL_PULL};
use crate::race::Bench;
use crate::scene::{self, dress, hull_dye, paddler, Pose, BLACK, WATER, YELLOW};
use std::f32::consts::PI;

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
    c: &Cuts,
    g: &Glyphs,
    pad: &Pad,
    now: f64,
    size: [f32; 2],
    role_ok: bool,
) {
    let (w, h) = (size[0], size[1]);
    let portrait = h >= w;
    let s = if portrait { w / 2.5 } else { h / 4.0 };
    t.begin(w, h, s * 0.05);
    let boat = pad.part.map(|p| p.0).unwrap_or(0);
    let bench = pad.part.map(|p| p.1).unwrap_or(0);
    let hip = [
        w * if portrait { 0.47 } else { 0.5 },
        h * if portrait { 0.67 } else { 0.7 },
    ];
    let at = |m: [f32; 2]| [hip[0] + m[0] * s, hip[1] - m[1] * s];
    // the boat, its scales, this bench's place in it
    let hull = Look::new(hull_dye(boat)).cut(Cut::Scales, 0.3).rim(0.04);
    t.lay(
        c.hull,
        at([-bench_x(bench) * 1.3, -0.3 * 1.3]),
        0.0,
        s * 1.3,
        &hull,
    );
    // the neighbours, in front and behind, to the drum as the phone keeps it
    let iv = pad.interval.max(0.3);
    let local_beat = pad.clock.offset.map(|o| pad.next - o).unwrap_or(now);
    let last_beat = local_beat - ((local_beat - now) / iv).ceil() * iv;
    for d in [-1i32, 1] {
        let k = bench as i32 + d;
        if !(0..10).contains(&k) {
            continue;
        }
        let nb = Bench {
            caught: if pad.racing { last_beat } else { -10.0 },
            len: 0.9,
            quality: 1.0,
            ..Bench::default()
        };
        let p = scene::pose(&nb, now, iv, crate::race::drive_time(60.0 / iv));
        let dx = (bench_x(k as usize) - bench_x(bench)) * 1.3;
        paddler(t, c, at([dx, 0.0]), s * 1.3, p, &dress(boat, false, 0.6));
    }
    // your own paddler, close up: a gold coat, so he is plainly yours
    let mut own = dress(boat, false, 0.0);
    own.tunic = Look::new(YELLOW).cut(Cut::Cloth, 0.06).rim(0.025);
    own.face = own.face.rim(0.03);
    paddler(t, c, hip, s * 1.3, own_pose(pad, now, h as f64), &own);
    let water = Look::new(WATER).cut(Cut::Waves, 0.32).rim(0.03);
    t.lay(
        c.wave,
        [hip[0] - 40.0 * s, hip[1] + 0.15 * s],
        0.0,
        s,
        &water,
    );
    strip(t, c, pad, now, [w, h], portrait, boat);
    say(t, g, pad, now, [w, h], role_ok, boat, bench);
}

/// The drum's beats coming along a strip to the catch line, and where your catches fell.
#[allow(clippy::too_many_arguments)] // (what the strip depends on)
fn strip(
    t: &mut Table,
    c: &Cuts,
    pad: &Pad,
    now: f64,
    size: [f32; 2],
    portrait: bool,
    boat: usize,
) {
    let (w, h) = (size[0], size[1]);
    let y = h * if portrait { 0.3 } else { 0.28 };
    let line_x = w * 0.28;
    let speed = w * 0.32;
    let r = (w.min(h) * 0.055).max(8.0);
    let band = Look::new([0.75, 0.6, 0.42]).rim(0.03);
    t.lay(c.band, [w * 0.5, y], 0.0, w * 0.47, &band);
    t.lay(
        c.pole,
        [line_x, y + r * 1.8],
        PI / 2.0,
        r * 1.6,
        &Look::new(BLACK).rim(0.0),
    );
    let Some(off) = pad.clock.offset else { return };
    let ts = now + off;
    let iv = pad.interval.max(0.3) as f32;
    if pad.racing {
        let first = pad.next - ((pad.next - ts) / iv as f64).ceil() * iv as f64 - iv as f64;
        for k in 0..8 {
            let bt = first + k as f64 * iv as f64;
            let x = line_x + (bt - ts) as f32 * speed;
            if x < -r || x > w + r {
                continue;
            }
            // a beat swells as it is struck
            let near = 1.0 + 0.35 * (1.0 - ((bt - ts).abs() as f32 / 0.12)).max(0.0);
            let coin = Look::new(hull_dye(boat)).cut(Cut::Coins, 0.5).rim(0.05);
            t.lay(c.coin, [x, y], 0.0, r * 2.0 * near, &coin);
        }
    }
    if let Some((q, _, at)) = pad.last {
        let age = (now - at) as f32;
        if age < 2.0 {
            let x = line_x + (at - now) as f32 * speed;
            let dye = if q > 0.8 {
                [0.98, 0.85, 0.45]
            } else {
                [0.3, 0.25, 0.2]
            };
            t.lay(
                c.pole,
                [x, y + r * 1.2],
                PI / 2.0,
                r * 1.2,
                &Look::new(dye).rim(0.06),
            );
        }
    }
}

#[allow(clippy::too_many_arguments)] // (what the words depend on)
fn say(
    t: &mut Table,
    g: &Glyphs,
    pad: &Pad,
    now: f64,
    size: [f32; 2],
    role_ok: bool,
    boat: usize,
    bench: usize,
) {
    let (w, h) = (size[0], size[1]);
    let big = (w * 0.075).min(h * 0.05);
    let ink = ink(0.0);
    let top = h * 0.1;
    if !role_ok {
        words(t, g, "JOINING", [w / 2.0, top], big, &ink);
        return;
    }
    if !pad.connected(now) {
        words(t, g, "WAITING FOR", [w / 2.0, top], big * 0.8, &ink);
        words(
            t,
            g,
            "THE SCREEN",
            [w / 2.0, top + big * 1.5],
            big * 0.8,
            &ink,
        );
    } else {
        let name = boat_name(boat);
        words(
            t,
            g,
            name,
            [w / 2.0, top],
            big,
            &Look::new(hull_dye(boat)).rim(0.5),
        );
        let seat = format!("BENCH {} OF 10", bench + 1);
        words(t, g, &seat, [w / 2.0, top + big * 1.6], big * 0.6, &ink);
    }
    let low = h * 0.9;
    let phase = pad.world.as_ref().map(|w| w.ph.as_str()).unwrap_or("");
    let line = match (phase, pad.last) {
        ("d", _) => {
            let win = pad.world.as_ref().and_then(|w| w.win).unwrap_or(0) as usize;
            if win == boat {
                "YOUR BOAT WON".to_string()
            } else {
                format!("{} WON", boat_name(win.min(1)))
            }
        }
        ("l", _) => "READY".to_string(),
        (_, Some((q, off, at))) if now - at < 0.9 => (if q > 0.8 {
            "IN TIME"
        } else if q < 0.0 {
            "CHECK"
        } else if off < 0.0 {
            "EARLY"
        } else {
            "LATE"
        })
        .to_string(),
        _ if pad.good < 3 => "PULL DOWN ON THE DRUM".to_string(),
        _ => String::new(),
    };
    let size = if line.len() > 14 {
        big * 0.55
    } else {
        big * 0.85
    };
    words(t, g, &line, [w / 2.0, low], size, &ink);
}
