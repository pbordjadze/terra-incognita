//! Tortuguero's houses behind the dune, as the camera sees them turned round to the land: wooden houses on
//! stilts, their fronts catching the crescent behind us, tin roofs paler; and when the switch lights the
//! village, their windows warm, the haze over them glowing, the light coming through the paths in the
//! thicket and lying in long pools down the dune and out on the sand: the light the hatchlings turn to.

use crate::beach::{hash, house_x, Camera, DUNE_RUN, DUNE_Y, WINDOW_EVERY, WINDOW_Y};
use crate::land::Land;
use crate::scene::{mix, shade, Pen, Rgb, LAVENDER, MUTED, NIGHT3, PAPER, PLUM, ROSE};

/// A lamp's warm light: amber, from rose and paper (no gold: gold is the crescent's, the stars' and the
/// sparkles').
pub const WARM: Rgb = [0.97, 0.72, 0.5];
/// The house's floor, its windows' middle and its eaves (m up).
const FLOOR: f32 = 2.2;
const SILL: f32 = 3.05;
const EAVES: f32 = 3.95;

/// The houses in view, by number along the beach.
fn in_view(cam: &Camera) -> std::ops::RangeInclusive<i32> {
    let half = crate::land::reach(cam, WINDOW_Y);
    ((cam.x - half) / WINDOW_EVERY).floor() as i32..=((cam.x + half) / WINDOW_EVERY).ceil() as i32
}

/// The houses, far behind the dune (painted before it).
pub fn houses(pen: &mut Pen, cam: &Camera, land: &Land) {
    glow(pen, cam, land);
    for k in in_view(cam) {
        house(pen, cam, land, k);
    }
}

/// One house: stilts, a planked front, a door, the roof's two slopes, its windows.
fn house(pen: &mut Pen, cam: &Camera, land: &Land, k: i32) {
    let x = house_x(k);
    let key = 61_000.0 + k as f32 * 17.0;
    let wide = 1.8 + 0.8 * hash(key, 1.0);
    let at = |dx: f32, z: f32| cam.project([x + dx, WINDOW_Y, z]).map(|p| p.0);
    let px = |z: f32| match (at(0.0, z), at(0.0, z + 0.1)) {
        (Some(a), Some(b)) => (a[1] - b[1]).abs() * 10.0,
        _ => 10.0,
    };
    let m = px(FLOOR);
    let front = shade(mix(MUTED, PLUM, 0.45), 0.62 + 0.12 * hash(key, 5.0));
    let dark = shade(NIGHT3, 0.8);
    for s in [-0.44f32, -0.1, 0.44] {
        if let (Some(a), Some(c)) = (at(s * wide, 0.0), at(s * wide, FLOOR)) {
            pen.line(
                a,
                c,
                (0.035 * m / pen.ppp).max(0.7),
                dark,
                0.9,
                0.3,
                key + s,
            );
        }
    }
    // the front, plank by plank
    let planks = 6;
    for r in 0..planks {
        let z = FLOOR + (r as f32 + 0.5) * (EAVES - FLOOR) / planks as f32;
        if let (Some(a), Some(c)) = (at(-wide * 0.5, z), at(wide * 0.5, z)) {
            let w = (EAVES - FLOOR) / planks as f32 * m * 0.62 / pen.ppp;
            let tint = 0.9 + 0.2 * hash(key, r as f32 + 10.0);
            pen.line(
                a,
                c,
                w.max(1.0),
                shade(front, tint),
                0.98,
                0.12,
                key + 2.0 + r as f32,
            );
        }
    }
    // the door, dark (or lit)
    if let (Some(a), Some(c)) = (at(wide * 0.3, FLOOR + 0.05), at(wide * 0.3, FLOOR + 1.6)) {
        let col = mix(dark, WARM, land.windows * 0.6);
        pen.line(
            a,
            c,
            (0.14 * m / pen.ppp).max(1.0),
            col,
            0.95,
            0.15,
            key + 9.0,
        );
    }
    // the roof: two slopes of tin catching the moon, over the eaves
    let roof = mix(shade(LAVENDER, 0.55), MUTED, 0.25);
    // laid as courses from the eaves up, each shorter, so the gable fills
    for c in 0..4 {
        let z = EAVES + c as f32 * 0.19;
        let span = wide * 0.66 * (1.0 - c as f32 / 4.2);
        if let (Some(a), Some(b), Some(e)) = (at(-span, z), at(0.0, z + 0.22), at(span, z)) {
            let w = 0.11 * m / pen.ppp;
            let tint = 1.0 + 0.1 * (c as f32 - 1.5) * 0.5;
            pen.lay(
                a,
                b,
                e,
                w.max(1.0),
                shade(roof, tint),
                0.97,
                0.35,
                key + 7.0 + c as f32,
            );
        }
    }
    if land.windows > 0.01 {
        windows(pen, cam, land, x, wide, key);
    }
}

/// A house's lit windows: the glow round each, then the pane.
fn windows(pen: &mut Pen, cam: &Camera, land: &Land, x: f32, wide: f32, key: f32) {
    let k = land.windows;
    let n = if hash(key, 2.0) < 0.5 { 1 } else { 2 };
    for i in 0..n {
        let wx = x - wide * 0.22 + i as f32 * wide * 0.28;
        let Some((c, depth)) = cam.project([wx, WINDOW_Y + 0.05, SILL]) else {
            continue;
        };
        let m = cam.scale(depth);
        for g in 0..3 {
            let r = (0.8 - g as f32 * 0.22) * m;
            pen.dab(
                c,
                r * 2.0 / pen.ppp,
                pen.j(key + i as f32, g as f32) * 0.2,
                r * 0.9 / pen.ppp,
                mix(ROSE, WARM, 0.4 + 0.3 * g as f32),
                0.12 * k * (1.0 + g as f32),
                key + 30.0 + i as f32 * 3.0 + g as f32,
            );
        }
        let h = 0.28 * m;
        pen.line(
            [c[0], c[1] - h],
            [c[0] + pen.j(key, 9.0) * h * 0.1, c[1] + h],
            0.2 * m / pen.ppp,
            mix(WARM, PAPER, 0.25),
            0.97 * k,
            0.1,
            key + 40.0 + i as f32,
        );
    }
}

/// The windows' light in the haze over the village: a warm glow low in the sky behind the dune.
fn glow(pen: &mut Pen, cam: &Camera, land: &Land) {
    let k = land.windows;
    if k < 0.02 {
        return;
    }
    let y = WINDOW_Y - 1.5;
    let half = crate::land::reach(cam, y);
    for r in 0..6 {
        let z = 1.5 + r as f32 * 0.9;
        let fade = (1.0 - r as f32 / 6.0).powf(1.3) * k;
        for i in 0..5 {
            let key = 64_000.0 + r as f32 * 13.0 + i as f32;
            let x = cam.x - half + 2.0 * half * (i as f32 - 0.2 + 0.3 * hash(key, 1.0)) / 4.0;
            let a = cam.project([x - half * 0.35, y, z + pen.j(key, 2.0) * 0.2]);
            let c = cam.project([x + half * 0.35, y, z - pen.j(key, 3.0) * 0.2]);
            if let (Some((a, da)), Some((c, _))) = (a, c) {
                let b = [
                    (a[0] + c[0]) * 0.5,
                    (a[1] + c[1]) * 0.5 - 0.3 * cam.scale(da),
                ];
                let w = 0.6 * cam.scale(da) / pen.ppp;
                pen.lay(
                    a,
                    b,
                    c,
                    w,
                    mix(ROSE, WARM, 0.35 + 0.3 * fade),
                    0.45 * fade,
                    0.6,
                    key,
                );
            }
        }
    }
}

/// The lit windows' light through the thicket and down the paths: a warm haze where the leaves are, and
/// a long pool down the dune's face and out on the sand in front of each house (painted after the dune).
pub fn spill(pen: &mut Pen, cam: &Camera, land: &Land) {
    let k = land.windows;
    if k < 0.02 {
        return;
    }
    for h in in_view(cam) {
        let x = house_x(h);
        let key = 65_000.0 + h as f32 * 29.0;
        if let Some((c, depth)) = cam.project([x, WINDOW_Y, SILL]) {
            let m = cam.scale(depth);
            for g in 0..3 {
                let r = (1.4 - g as f32 * 0.4) * m;
                let col = mix(ROSE, WARM, 0.4 + 0.25 * g as f32);
                let a = 0.08 * k * land.dune * (1.0 + g as f32);
                pen.dab(
                    c,
                    r * 2.2 / pen.ppp,
                    pen.j(key, g as f32) * 0.15,
                    r * 0.5 / pen.ppp,
                    col,
                    a,
                    key + g as f32,
                );
            }
        }
        pool(pen, cam, land, x, key);
    }
}

/// A house's light lying on the ground in front of it: down the path through the thicket and the dune's
/// face, and out across the sand in a widening fan, fading as it comes.
fn pool(pen: &mut Pen, cam: &Camera, land: &Land, x: f32, key: f32) {
    let k = land.windows;
    let top = DUNE_Y - DUNE_RUN - 0.2;
    let ground = |gx: f32, gy: f32| cam.project([gx, gy, land.height(gx, gy) + 0.02]);
    for s in 0..9 {
        let sk = key + 100.0 + s as f32;
        let spread = (s as f32 / 8.0 - 0.5) * 2.0;
        let reach = DUNE_RUN + 1.2 + 1.8 * hash(sk, 1.0);
        let end = [x + spread * 1.3 + pen.j(sk, 2.0) * 0.1, top + reach];
        let mid = [x + spread * 0.5, top + reach * 0.5];
        if let (Some((a, d)), Some((b, _)), Some((c, _))) = (
            ground(x + spread * 0.25, top),
            ground(mid[0], mid[1]),
            ground(end[0], end[1]),
        ) {
            let w = 0.22 * cam.scale(d) / pen.ppp;
            let fade = (1.0 - spread.abs() * 0.6) * k;
            let col = mix(ROSE, WARM, 0.35 + 0.4 * fade);
            pen.lay(a, b, c, w.max(1.5), col, 0.16 * fade, 0.7, sk);
        }
    }
}
