//! The landward half of the beach, seen when the camera turns round at the water's edge: the dune's dark
//! face and the thicket of sea grape along its crest, a few palms over it, and behind them the village, its
//! houses dark, their windows warm when the switch lights them, the light spilling over the dune toward us.
//! Flattened, the dune and its trees sink into the beach and the sky comes down to a low line of land.

use crate::beach::{hash, house_x, Camera, DUNE_RUN, DUNE_Y, WINDOW_EVERY, WINDOW_Y};
use crate::scene::{
    mix, shade, Pen, Rgb, LAVENDER, MIDNIGHT, MOSS, MUTED, NIGHT, NIGHT3, PAPER, PLUM, ROSE,
};

/// A window's warm light (no gold: gold is the crescent's, the stars' and the sparkles').
pub const WARM: Rgb = [0.93, 0.74, 0.62];

/// How the land stands in this drawing: `dune` 1 standing, 0 flattened; `windows` 0 dark, 1 lit.
#[derive(Clone, Copy, Debug)]
pub struct Land {
    pub dune: f32,
    pub windows: f32,
}

impl Land {
    /// The dune's sand at its crest (m): a low berm when flattened.
    fn crest(&self) -> f32 {
        0.25 + 1.35 * self.dune
    }
    /// The ground's height at `y` (m): rising up the dune's face, level past its crest.
    pub fn height(&self, y: f32) -> f32 {
        let k = ((DUNE_Y - y) / DUNE_RUN).clamp(0.0, 1.0);
        self.crest() * k * k * (3.0 - 2.0 * k)
    }
}

/// The whole landward horizon, far to near, painted over the sand's far rows.
pub fn paint(pen: &mut Pen, cam: &Camera, land: &Land) {
    if cam.face > 0.0 {
        return;
    }
    glow(pen, cam, land);
    houses(pen, cam, land);
    ground(pen, cam, land, WINDOW_Y + 0.6, DUNE_Y - DUNE_RUN, 6);
    palms(pen, cam, land);
    thicket(pen, cam, land);
    bleed(pen, cam, land);
    ground(pen, cam, land, DUNE_Y - DUNE_RUN, DUNE_Y, 10);
}

/// The lit windows' light through the thicket's leaves: a warm haze over them and a few bright chinks.
fn bleed(pen: &mut Pen, cam: &Camera, land: &Land) {
    let k = land.windows * land.dune;
    if k < 0.02 {
        return;
    }
    let half = reach(cam, WINDOW_Y);
    let k0 = ((cam.x - half) / WINDOW_EVERY).floor() as i32;
    let k1 = ((cam.x + half) / WINDOW_EVERY).ceil() as i32;
    for h in k0..=k1 {
        let x = house_x(h);
        let key = 65_000.0 + h as f32 * 29.0;
        let Some((c, depth)) = cam.project([x, WINDOW_Y, 3.1]) else {
            continue;
        };
        let m = cam.scale(depth);
        for g in 0..3 {
            let r = (1.4 - g as f32 * 0.4) * m;
            pen.dab(
                c,
                r * 2.2 / pen.ppp,
                pen.j(key, g as f32) * 0.15,
                r * 0.5 / pen.ppp,
                mix(ROSE, WARM, 0.4 + 0.25 * g as f32),
                0.09 * k * (1.0 + g as f32),
                key + g as f32,
            );
        }
        for i in 0..7 {
            let ck = key + 10.0 + i as f32;
            let p = [
                c[0] + pen.j(ck, 1.0) * 0.9 * m,
                c[1] + pen.j(ck, 2.0) * 0.35 * m,
            ];
            pen.dab(
                p,
                0.12 * m / pen.ppp,
                0.0,
                0.05 * m / pen.ppp,
                mix(WARM, PAPER, 0.4),
                0.7 * k * hash(ck, 3.0),
                ck,
            );
        }
    }
}

/// The view's reach along the beach at a distance (m either side of the camera).
fn reach(cam: &Camera, y: f32) -> f32 {
    let depth = ((y - cam.y) * cam.face).max(0.5);
    cam.w * 0.5 / cam.f * depth * 1.15 + 0.5
}

/// Rows of strokes on the land from `y0` (far) to `y1` (near), at the ground's height there: each laid
/// flat first, then broken into touches.
fn ground(pen: &mut Pen, cam: &Camera, land: &Land, y0: f32, y1: f32, n: usize) {
    let row_y = |r: f32| y0 + (y1 - y0) * (r + 0.5) / n as f32;
    let screen = |y: f32| cam.project([cam.x, y, land.height(y)]);
    for r in 0..n {
        let y = row_y(r as f32);
        let z = land.height(y);
        let half = reach(cam, y);
        let (Some((p, depth)), Some((q, _))) = (screen(y), screen(row_y(r as f32 + 1.0))) else {
            continue;
        };
        let step = ((p[1] - q[1]).abs() * 1.4).max(3.0 * pen.ppp);
        // the face is dark under the dune's own shadow; the land past it darker still
        let face = ((DUNE_Y - y) / DUNE_RUN).clamp(0.0, 1.0);
        let lit = 0.68 + 0.27 * (1.0 - face);
        let warm = land.windows * 0.35 * face;
        let under = mix(
            shade(mix(NIGHT3, PLUM, 0.3), lit),
            mix(ROSE, WARM, 0.3),
            warm * 0.4,
        );
        let (Some((ua, _)), Some((uc, _))) = (
            cam.project([cam.x - half, y, z]),
            cam.project([cam.x + half, y, z]),
        ) else {
            continue;
        };
        pen.line(
            ua,
            uc,
            step * 0.6 / pen.ppp,
            under,
            1.0,
            0.0,
            59_000.0 + r as f32 + y0,
        );
        let dx = (0.5 * depth / 6.0).max(0.25);
        let count = (2.0 * half / dx).ceil() as i32;
        for i in 0..count {
            let key = 60_000.0 + r as f32 * 101.0 + i as f32 + y0 * 7.0;
            let x = cam.x - half + (i as f32 + 0.5 * hash(key, 1.0)) * dx;
            let tint = hash(key, 2.0);
            let col = mix(
                shade(
                    mix(NIGHT3, PLUM, 0.25 + 0.3 * tint),
                    lit * (0.85 + 0.3 * hash(key, 6.0)),
                ),
                MIDNIGHT,
                0.25 * hash(key, 3.0),
            );
            let col = mix(col, mix(ROSE, WARM, 0.3), warm * 0.5 * hash(key, 7.0));
            let a = cam.project([x - dx * 0.8, y + pen.j(key, 4.0) * 0.05, z]);
            let c = cam.project([x + dx * 0.8, y - pen.j(key, 5.0) * 0.05, z]);
            if let (Some((a, _)), Some((c, _))) = (a, c) {
                let b = [(a[0] + c[0]) * 0.5, (a[1] + c[1]) * 0.5 - step * 0.2];
                pen.lay(
                    a,
                    b,
                    c,
                    (step * 0.45 / pen.ppp).max(1.0),
                    col,
                    0.95,
                    0.4,
                    key,
                );
            }
        }
    }
}

/// The village behind the dune: dark houses on stilts among the trees, and their windows.
fn houses(pen: &mut Pen, cam: &Camera, land: &Land) {
    let half = reach(cam, WINDOW_Y);
    let k0 = ((cam.x - half) / WINDOW_EVERY).floor() as i32;
    let k1 = ((cam.x + half) / WINDOW_EVERY).ceil() as i32;
    for k in k0..=k1 {
        let x = house_x(k);
        let key = 61_000.0 + k as f32 * 17.0;
        let wide = 1.6 + 0.8 * hash(key, 1.0);
        let at = |dx: f32, z: f32| cam.project([x + dx, WINDOW_Y, z]).map(|p| p.0);
        // the houses face the sea and the crescent behind us: their fronts a little lit, tin roofs paler
        let wall = shade(mix(NIGHT3, PLUM, 0.3), 0.8 + 0.2 * hash(key, 5.0));
        // short stilts, the walls laid in broad overlapping strokes, the roof's two slopes
        for s in [-0.42f32, 0.42] {
            if let (Some(a), Some(c)) = (at(s * wide, 0.0), at(s * wide, 2.2)) {
                pen.line(a, c, 1.4, wall, 0.9, 0.3, key + s);
            }
        }
        let rows = 5;
        for r in 0..rows {
            let z = 2.2 + (r as f32 + 0.5) * 1.8 / rows as f32;
            if let (Some(a), Some(c), Some(t)) = (
                at(-wide * 0.5, z),
                at(wide * 0.5, z),
                at(0.0, z + 1.8 / rows as f32),
            ) {
                let w = (t[1] - a[1]).abs() * 0.75 / pen.ppp;
                pen.line(a, c, w.max(1.0), wall, 0.97, 0.08, key + 2.0 + r as f32);
            }
        }
        // the roof: two slopes of corrugated tin catching the moon
        let roof = mix(shade(LAVENDER, 0.5), MUTED, 0.2);
        let ridge = at(pen.j(key, 1.0) * 0.04, 4.7);
        for s in [-1.0f32, 1.0] {
            if let (Some(e), Some(r), Some(t)) = (at(s * wide * 0.62, 3.95), ridge, at(0.0, 4.15)) {
                let w = (t[1] - e[1]).abs() * 0.5 / pen.ppp;
                pen.line(
                    e,
                    r,
                    w.max(1.0),
                    shade(roof, 1.0 + 0.12 * s),
                    0.95,
                    0.45,
                    key + 7.0 + s,
                );
            }
        }
        if land.windows > 0.01 {
            windows(pen, cam, land, x, wide, key);
        }
    }
}

/// A house's lit windows, and their glow round them.
fn windows(pen: &mut Pen, cam: &Camera, land: &Land, x: f32, wide: f32, key: f32) {
    let k = land.windows;
    let n = if hash(key, 2.0) < 0.5 { 2 } else { 3 };
    for i in 0..n {
        let wx = x + (i as f32 + 0.5 - n as f32 * 0.5) * wide / n as f32;
        let Some((c, depth)) = cam.project([wx, WINDOW_Y + 0.05, 3.1]) else {
            continue;
        };
        let m = cam.scale(depth);
        // the glow first, wide and thin, then the pane
        for g in 0..3 {
            let r = (0.55 - g as f32 * 0.15) * m;
            pen.dab(
                c,
                r * 2.0 / pen.ppp,
                pen.j(key + i as f32, g as f32) * 0.2,
                r / pen.ppp,
                mix(ROSE, WARM, 0.3 + 0.3 * g as f32),
                0.1 * k * (1.0 + g as f32),
                key + 30.0 + i as f32 * 3.0 + g as f32,
            );
        }
        let h = 0.3 * m;
        pen.line(
            [c[0], c[1] - h],
            [c[0] + pen.j(key, 9.0) * h * 0.1, c[1] + h],
            0.19 * m / pen.ppp,
            mix(WARM, PAPER, 0.35),
            0.95 * k,
            0.15,
            key + 40.0 + i as f32,
        );
    }
}

/// A few coconut palms over the thicket: a leaning trunk and a head of fronds, sinking with the dune.
fn palms(pen: &mut Pen, cam: &Camera, land: &Land) {
    if land.dune < 0.05 {
        return;
    }
    let y = DUNE_Y - DUNE_RUN - 0.9;
    let half = reach(cam, y);
    let cell = 2.3;
    for i in ((cam.x - half) / cell).floor() as i32..=((cam.x + half) / cell).ceil() as i32 {
        let key = 62_000.0 + i as f32 * 5.0;
        if hash(key, 1.0) < 0.45 {
            continue;
        }
        let x = (i as f32 + hash(key, 2.0)) * cell;
        let base = land.height(y);
        let tall = (3.4 + 1.6 * hash(key, 3.0)) * land.dune;
        let lean = (hash(key, 4.0) - 0.5) * 1.6 * land.dune;
        let p = |f: f32| {
            cam.project([x + lean * f * f, y, base + tall * f])
                .map(|q| q.0)
        };
        let (Some(a), Some(b), Some(top)) = (p(0.0), p(0.5), p(1.0)) else {
            continue;
        };
        let depth = cam.project([x, y, base]).map_or(8.0, |q| q.1);
        let m = cam.scale(depth);
        let col = mix(NIGHT, PLUM, 0.08);
        pen.lay(
            a,
            b,
            top,
            (0.09 * m / pen.ppp).max(1.0),
            col,
            0.97,
            0.3,
            key,
        );
        for f in 0..7 {
            let fk = key + 10.0 + f as f32;
            let ang = f as f32 / 7.0 * std::f32::consts::TAU + pen.j(fk, 1.0) * 0.12;
            let len = (1.3 + 0.5 * hash(fk, 2.0)) * m * land.dune;
            let tip = [
                top[0] + ang.cos() * len,
                top[1] - ang.sin().abs() * len * 0.2 + len * 0.45,
            ];
            let mid = [
                top[0] + ang.cos() * len * 0.55,
                top[1] - len * 0.25 * ang.sin().abs() - len * 0.1,
            ];
            pen.lay(
                top,
                mid,
                tip,
                (0.1 * m / pen.ppp).max(1.0),
                col,
                0.95,
                0.55,
                fk,
            );
        }
    }
}

/// The thicket of sea grape along the crest: round dark leaves, layered, ragged against the sky.
fn thicket(pen: &mut Pen, cam: &Camera, land: &Land) {
    let tall = 1.4 * land.dune;
    if tall < 0.03 {
        return;
    }
    let crest = DUNE_Y - DUNE_RUN;
    for layer in 0..4 {
        let y = crest - 1.4 + layer as f32 * 0.4;
        let half = reach(cam, y);
        let base = land.height(y);
        let Some((_, depth)) = cam.project([cam.x, y, base]) else {
            continue;
        };
        let m = cam.scale(depth);
        let leaf = 0.2;
        let count = (2.0 * half / (leaf * 0.6)).ceil() as i32;
        for i in 0..count {
            let key = 63_000.0 + layer as f32 * 997.0 + i as f32;
            let x = cam.x - half + (i as f32 + hash(key, 1.0)) * leaf * 0.6;
            let lump = 0.55 + 0.45 * (x * 0.9 + layer as f32).sin() * (x * 2.3).cos();
            // thin where the paths come through to the beach, in front of the houses
            let k = ((x - 1.3) / WINDOW_EVERY).round() as i32;
            let path = ((x - house_x(k)).abs() / 1.5).clamp(0.0, 1.0);
            let lump = lump * (0.02 + 0.98 * path * path);
            let top = base + tall * lump * (0.8 + 0.3 * hash(key, 2.0));
            let col = mix(
                mix(NIGHT, PLUM, 0.1 + 0.05 * layer as f32),
                shade(MOSS, 0.25),
                0.25 * hash(key, 3.0),
            );
            // a column of round leaves from the sand up to the thicket's top
            let rows = ((top - base) / 0.22).ceil().max(1.0) as i32;
            for r in 0..rows {
                let z = base + (r as f32 + 0.5) * (top - base) / rows as f32;
                let Some((c, _)) = cam.project([x + pen.j(key, r as f32) * 0.03, y, z]) else {
                    continue;
                };
                let rr = leaf * 0.55 * m;
                pen.dab(
                    c,
                    rr * 1.4 / pen.ppp,
                    pen.j(key, 9.0 + r as f32) * 0.8,
                    rr * 0.7 / pen.ppp,
                    col,
                    0.96,
                    key + r as f32 * 0.1,
                );
            }
            // the moon behind us lights the leaves' tops a little, the windows behind them their rims
            if let Some((c, _)) = cam.project([x, y, top]) {
                let rim = mix(shade(LAVENDER, 0.45), mix(ROSE, WARM, 0.5), land.windows);
                let a = 0.15 + 0.35 * land.windows;
                pen.dab(
                    c,
                    leaf * 0.9 * m / pen.ppp,
                    pen.j(key, 20.0) * 0.6,
                    leaf * 0.18 * m / pen.ppp,
                    rim,
                    a * hash(key, 4.0),
                    key + 0.77,
                );
            }
        }
    }
}

/// The windows' light in the haze over the village: a warm glow low in the sky behind the dune, the
/// brightest thing landward when they are lit.
fn glow(pen: &mut Pen, cam: &Camera, land: &Land) {
    let k = land.windows;
    if k < 0.02 {
        return;
    }
    let y = WINDOW_Y - 1.5;
    let half = reach(cam, y);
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
