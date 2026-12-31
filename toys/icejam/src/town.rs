//! What stands up off the map in elevation, as in a picture book, laid over the land and the river: the
//! gauge posts on the bank, the larches, the log houses (each its front, its side going back on the
//! diagonal and its roof, three or four papers overlapping), the sappers' dynamite on its plank by the
//! narrows, the flood standing round the houses, and the steamer once the river is clear.

use crate::go::{Go, Phase, CHARGES};
use crate::river::House;
use crate::scene::{rect, Scratch, View};
use crate::stand::{bar, blob, hash, Dye, Ink, Look, Stand};

/// The water's look: the river's own sheet, wherever it stands.
pub fn water_look(seed: f32) -> Look {
    Look::new(0.42, Ink::Ripple, Dye::River, seed).wet(1.0)
}

/// How deep the flood stands at `p`, 0 (dry) to 1 (as deep as it gets), from how long ago it got there.
fn under(go: &Go, p: [f32; 2]) -> f32 {
    let r = &go.river;
    if go.flood_r <= 0.0 || !r.on_terrace(p) {
        return 0.0;
    }
    let b = r.breach;
    let d = (p[0] - b[0]).hypot((p[1] - b[1]) / 1.3);
    ((go.flood_r * 0.92 - d) / 0.12).clamp(0.0, 1.0)
}

/// What stands up off the map, nearest the bottom of the screen laid last.
pub fn standing(stand: &mut Stand, go: &Go, v: View, s: &mut Scratch) {
    let r = &go.river;
    let (mut ti, mut hi) = (0, 0);
    for (k, st) in r.stakes.iter().enumerate() {
        post(stand, go, v, *st, k);
    }
    // trees and houses merged in order down the screen
    while ti < r.trees.len() || hi < r.houses.len() {
        let tree_next =
            hi >= r.houses.len() || (ti < r.trees.len() && r.trees[ti].at[1] < r.houses[hi].at[1]);
        if tree_next {
            let tr = r.trees[ti];
            ti += 1;
            larch(stand, v, tr.at, tr.h, tr.seed, s);
            let wet = under(go, tr.at);
            if wet > 0.0 {
                wet_foot(stand, v, tr.at, [0.016, 0.016], tr.h * 0.3 * wet, tr.seed);
            }
        } else {
            let ho = r.houses[hi];
            hi += 1;
            let (side, tall) = house(stand, v, &ho, s);
            let wet = under(go, ho.at);
            if wet > 0.0 {
                let half = [ho.w * 0.56, ho.w * 0.56 + side];
                wet_foot(stand, v, ho.at, half, tall * 0.5 * wet, ho.seed);
            }
        }
    }
    for isle in &r.islands {
        for k in 0..3 {
            let p = [
                isle.c[0] + (k as f32 - 1.0) * 0.022,
                isle.c[1] + 0.02 + 0.03 * k as f32,
            ];
            larch(stand, v, p, 0.05, isle.seed * 10.0 + k as f32, s);
        }
    }
    depot(stand, go, v, s);
    if let Phase::Clear { .. } = go.phase {
        steamer(stand, go, v, s);
    }
}

/// A roof's paper: vermilion, larch green, black or ochre.
fn roof_look(seed: f32, dark: f32) -> Look {
    let k = hash(seed, 3.0);
    let (tone, dye) = if k < 0.34 {
        (0.5, Dye::Red)
    } else if k < 0.6 {
        (0.46, Dye::Larch)
    } else if k < 0.82 {
        (0.13, Dye::None)
    } else {
        (0.66, Dye::Earth)
    };
    Look::new(tone * dark, Ink::None, dye, seed + 1.0)
}

/// A log house: its side going back on the diagonal, then its front, its roof and the roof's far slope,
/// windows, a chimney. Returns how far the side reaches right (world) and how tall the walls stand.
fn house(stand: &mut Stand, v: View, ho: &House, s: &mut Scratch) -> (f32, f32) {
    let two = hash(ho.seed, 5.0) > 0.74;
    let tall = if two { ho.h * 1.5 } else { ho.h };
    let foot = v.px(ho.at);
    let (w, h) = (ho.w * v.u, tall * v.u);
    let x0 = foot[0] - w * 0.5;
    let fy = foot[1];
    // the side, receding up and to the right
    let o = [w * 0.3, -w * 0.2];
    let side = [
        [x0 + w, fy],
        [x0 + w + o[0], fy + o[1]],
        [x0 + w + o[0], fy - h + o[1]],
        [x0 + w, fy - h],
    ];
    let wall = Look::new(0.34, Ink::Planks, Dye::Wood, ho.seed + 0.3);
    stand.piece(&side, [x0 + w, fy], 0.0, wall, 0.8);
    let eave = w * 0.08;
    let top = fy - h;
    s.a.clear();
    match ho.roof {
        0 => s.a.extend([
            [x0 - eave, top],
            [x0 + w * 0.5, top - w * 0.42],
            [x0 + w + eave, top],
        ]),
        1 => s.a.extend([
            [x0 - eave, top],
            [x0 + w * 0.2, top - w * 0.3],
            [x0 + w * 0.8, top - w * 0.3],
            [x0 + w + eave, top],
        ]),
        _ => s.a.extend([
            [x0 - eave, top],
            [x0 + w * 0.35, top - w * 0.36],
            [x0 + w + eave, top],
        ]),
    }
    // the roof's far slope, going back along the side
    let (pa, pb) = (s.a[s.a.len() - 2], s.a[s.a.len() - 1]);
    let back = [
        pa,
        [pa[0] + o[0], pa[1] + o[1]],
        [pb[0] + o[0], pb[1] + o[1]],
        pb,
    ];
    stand.piece(&back, pa, 0.0, roof_look(ho.seed, 0.62), 0.9);
    let front = Look::new(0.6, Ink::Planks, Dye::Wood, ho.seed);
    stand.piece(&rect([x0, top], [x0 + w, fy]), [x0, fy], 0.0, front, 0.8);
    if hash(ho.seed, 8.0) > 0.4 {
        let cx = x0 + w * (0.25 + 0.5 * hash(ho.seed, 9.0));
        let chimney = rect(
            [cx - w * 0.05, top - w * 0.4],
            [cx + w * 0.05, top - w * 0.12],
        );
        stand.piece(
            &chimney,
            [cx, top],
            0.0,
            Look::new(0.2, Ink::None, Dye::Red, ho.seed + 6.0),
            0.9,
        );
    }
    stand.piece(&s.a, [x0, top], 0.0, roof_look(ho.seed, 1.0), 0.9);
    // windows, white card behind a dark frame; a second row on a house of two storeys
    let rows: &[f32] = if two { &[0.3, 0.68] } else { &[0.52] };
    for (j, row) in rows.iter().enumerate() {
        for k in 0..2 {
            let cx = x0 + w * (0.28 + 0.44 * k as f32);
            let cy = top + h * row;
            let q = w * 0.1;
            let frame = rect([cx - q * 1.35, cy - q * 1.5], [cx + q * 1.35, cy + q * 1.5]);
            let seed = ho.seed + 2.0 + (j * 2 + k) as f32;
            stand.piece(
                &frame,
                [cx, cy],
                0.0,
                Look::new(0.16, Ink::None, Dye::Red, seed),
                0.0,
            );
            let pane = rect([cx - q, cy - q * 1.15], [cx + q, cy + q * 1.15]);
            stand.piece(
                &pane,
                [cx, cy],
                0.0,
                Look::new(0.95, Ink::None, Dye::None, seed + 4.0),
                0.0,
            );
        }
    }
    (ho.w * 0.3, tall)
}

/// The flood standing round the foot of something: the river's water over its lowest part, `depth` up
/// it (world), from `half[0]` left of its foot to `half[1]` right.
fn wet_foot(stand: &mut Stand, v: View, at: [f32; 2], half: [f32; 2], depth: f32, seed: f32) {
    let c = v.px(at);
    let (l, r, d) = (half[0] * v.u, half[1] * v.u, depth.max(0.004) * v.u);
    let band = [
        [c[0] - l, c[1] - d],
        [c[0] - l * 0.3, c[1] - d * 1.06],
        [c[0] + r * 0.4, c[1] - d * 0.95],
        [c[0] + r, c[1] - d],
        [c[0] + r * 1.05, c[1] + 3.0 * v.ppp],
        [c[0] - l * 1.05, c[1] + 3.0 * v.ppp],
    ];
    stand.piece(&band, c, 0.0, water_look(seed + 9.0).flat(), 0.0);
    // the water's edge on the wall: a white line of foam
    let foam = bar([c[0] - l, c[1] - d], [c[0] + r, c[1] - d], 1.4 * v.ppp);
    stand.piece(
        &foam,
        c,
        0.0,
        Look::new(0.93, Ink::None, Dye::Ice, seed + 9.5).flat(),
        0.0,
    );
}

/// A gauge post on the slope, painted in black and white bands under a red cap, the water standing up it
/// as the level passes its foot: covered from the foot up, then only the cap above the water.
fn post(stand: &mut Stand, go: &Go, v: View, st: [f32; 2], k: usize) {
    let r = &go.river;
    let (y, up) = (st[0], st[1]);
    let f = v.px([r.left_at(y) - r.up_bank(up), y]);
    let hp = 0.1 * v.u;
    let w = 5.0 * v.ppp;
    let seed = 40.0 + k as f32;
    for b in 0..5 {
        let p0 = [f[0], f[1] - hp * b as f32 / 6.0];
        let p1 = [f[0], f[1] - hp * (b + 1) as f32 / 6.0];
        let tone = if b % 2 == 0 { 0.95 } else { 0.08 };
        stand.piece(
            &bar(p0, p1, w),
            f,
            0.0,
            Look::new(tone, Ink::None, Dye::None, seed + b as f32 * 0.1),
            0.8,
        );
    }
    let cap = bar([f[0], f[1] - hp * 5.0 / 6.0], [f[0], f[1] - hp], w * 1.25);
    stand.piece(
        &cap,
        f,
        0.0,
        Look::new(0.48, Ink::None, Dye::Red, seed + 0.7),
        0.8,
    );
    // the water up it: a fifth of the bank's height covers it
    let depth = ((go.level_at(y) - up) / 0.2).clamp(0.0, 0.9);
    if go.level_at(y) > up - 0.02 {
        let d = (depth * hp).max(1.5 * v.ppp);
        let band = rect([f[0] - w * 2.4, f[1] - d], [f[0] + w * 2.4, f[1] + w * 0.6]);
        stand.piece(&band, f, 0.0, water_look(seed + 8.0).flat(), 0.0);
        let foam = bar(
            [f[0] - w * 2.4, f[1] - d],
            [f[0] + w * 2.4, f[1] - d],
            1.4 * v.ppp,
        );
        stand.piece(
            &foam,
            f,
            0.0,
            Look::new(0.93, Ink::None, Dye::Ice, seed + 8.5).flat(),
            0.0,
        );
    }
}

/// One bundle of dynamite: three red sticks bound with a black band, a fuse out of the top.
fn bundle(stand: &mut Stand, foot: [f32; 2], u: f32, turn: f32, lift: f32, seed: f32) {
    let (s, c) = turn.sin_cos();
    let at = |dx: f32, dy: f32| [foot[0] + c * dx - s * dy, foot[1] + s * dx + c * dy];
    let (stick, tall) = (0.012 * u, 0.05 * u);
    for k in 0..3 {
        let dx = (k as f32 - 1.0) * stick * 0.95;
        let dy = if k == 1 { -0.08 * tall } else { 0.0 };
        let look = Look::new(0.5 + 0.06 * k as f32, Ink::None, Dye::Red, seed + k as f32);
        stand.piece(
            &bar(at(dx, dy), at(dx, dy - tall), stick),
            foot,
            turn,
            look,
            lift,
        );
    }
    let band = bar(
        at(-1.6 * stick, -0.45 * tall),
        at(1.6 * stick, -0.45 * tall),
        0.2 * tall,
    );
    stand.piece(
        &band,
        foot,
        turn,
        Look::new(0.1, Ink::None, Dye::None, seed + 4.0).flat(),
        0.0,
    );
    let fuse = [
        at(0.0, -1.05 * tall),
        at(0.6 * stick, -1.3 * tall),
        at(1.4 * stick, -1.38 * tall),
    ];
    for p in fuse.windows(2) {
        stand.piece(
            &bar(p[0], p[1], 0.18 * stick),
            foot,
            turn,
            Look::new(0.12, Ink::None, Dye::None, seed + 5.0).flat(),
            0.0,
        );
    }
}

/// The sappers' dynamite on its plank by the narrows: three bundles, one gone for each charge thrown (a
/// scorched mark where it stood), and those in the air; once the river is clear, a red flag goes up.
fn depot(stand: &mut Stand, go: &Go, v: View, s: &mut Scratch) {
    let d = v.px(go.river.depot);
    let u = v.u;
    let plank = rect(
        [d[0] - 0.09 * u, d[1] - 0.006 * u],
        [d[0] + 0.09 * u, d[1] + 0.014 * u],
    );
    stand.piece(
        &plank,
        d,
        0.0,
        Look::new(0.42, Ink::Planks, Dye::Wood, 50.0),
        0.5,
    );
    for k in 0..CHARGES {
        let x = d[0] + (k as f32 - 1.0) * 0.055 * u;
        if k < go.charges {
            bundle(stand, [x, d[1]], u * 1.3, 0.0, 1.0, 51.0 + 7.0 * k as f32);
        } else {
            // where a bundle stood: a burnt patch on the plank
            blob(
                [x, d[1] - 0.002 * u],
                0.02 * u,
                9,
                0.3,
                70.0 + k as f32,
                0.5,
                &mut s.a,
            );
            stand.piece(
                &s.a,
                [x, d[1]],
                0.0,
                Look::new(0.14, Ink::Hatch, Dye::Smoke, 70.0 + k as f32).flat(),
                0.0,
            );
        }
    }
    if let Phase::Clear { t } = go.phase {
        let up = (t / 1.2).min(1.0);
        let pole = [d[0] - 0.105 * u, d[1] + 0.01 * u];
        let tip = [pole[0], pole[1] - 0.13 * u];
        stand.piece(
            &bar(pole, tip, 2.0 * v.ppp),
            pole,
            0.0,
            Look::new(0.2, Ink::None, Dye::Wood, 58.0),
            0.9,
        );
        let fy = pole[1] + (tip[1] - pole[1]) * up;
        let wave = 0.006 * u * (t * 5.0).sin();
        let flag = [
            [tip[0], fy],
            [tip[0] + 0.07 * u, fy + 0.012 * u + wave],
            [tip[0], fy + 0.03 * u],
        ];
        stand.piece(
            &flag,
            [tip[0], fy],
            0.0,
            Look::new(0.5, Ink::None, Dye::Red, 59.0),
            1.0,
        );
    }
    for th in &go.throws {
        let (p, up) = go.throw_at(th);
        let c = v.px(p);
        let spin = th.t * 14.0;
        bundle(stand, c, u * 0.8, spin, 1.0 + 6.0 * up, 56.0);
        // the fuse's sparks
        let sp = [
            c[0] + (0.04 * u) * (spin - 1.57).cos(),
            c[1] + (0.04 * u) * (spin - 1.57).sin(),
        ];
        star(sp, 3.2 * v.ppp, 5, th.t * 20.0, &mut s.a);
        stand.piece(
            &s.a,
            sp,
            0.0,
            Look::new(0.98, Ink::None, Dye::None, 57.0).flat(),
            1.0 + 6.0 * up,
        );
    }
}

pub fn star(c: [f32; 2], r: f32, n: usize, seed: f32, out: &mut Vec<[f32; 2]>) {
    out.clear();
    for i in 0..(2 * n) {
        let a = std::f32::consts::PI * i as f32 / n as f32 + seed * 0.7;
        let k = if i % 2 == 0 {
            1.0
        } else {
            0.55 + 0.15 * hash(seed, i as f32)
        };
        out.push([c[0] + r * k * a.cos(), c[1] + r * k * a.sin()]);
    }
}

fn larch(stand: &mut Stand, v: View, at: [f32; 2], h: f32, seed: f32, s: &mut Scratch) {
    let foot = v.px(at);
    let hp = h * v.u;
    let wp = hp * 0.34;
    // the trunk, then three tiers of needles, each a cut triangle
    let trunk = bar(foot, [foot[0], foot[1] - hp], 1.6 * v.ppp);
    stand.piece(
        &trunk,
        foot,
        0.0,
        Look::new(0.22, Ink::None, Dye::Wood, seed),
        0.6,
    );
    for k in 0..3 {
        let top = foot[1] - hp * (1.0 - 0.22 * k as f32);
        let base = foot[1] - hp * (0.45 - 0.17 * k as f32);
        let half = wp * (0.5 + 0.25 * k as f32) * (0.85 + 0.3 * hash(seed, k as f32));
        s.a.clear();
        s.a.extend([
            [foot[0], top],
            [foot[0] + half, base],
            [foot[0] - half, base],
        ]);
        stand.piece(
            &s.a,
            [foot[0], top],
            0.0,
            Look::new(0.34, Ink::Needles, Dye::Larch, seed + k as f32),
            0.6,
        );
    }
}

/// The first steamer of the season, out from the village once the river is clear.
fn steamer(stand: &mut Stand, go: &Go, v: View, s: &mut Scratch) {
    let r = &go.river;
    let y = r.village[1] - 0.1 + go.steamer;
    if y > r.size[1] + 0.1 {
        return;
    }
    let x = r.left_at(y) + 0.09;
    let c = v.px([x, y]);
    let (l, w) = (0.11 * v.u, 0.035 * v.u);
    s.a.clear();
    s.a.extend([
        [c[0] - w * 0.5, c[1] - l * 0.4],
        [c[0], c[1] - l * 0.55],
        [c[0] + w * 0.5, c[1] - l * 0.4],
        [c[0] + w * 0.5, c[1] + l * 0.45],
        [c[0] - w * 0.5, c[1] + l * 0.45],
    ]);
    stand.piece(
        &s.a,
        c,
        0.0,
        Look::new(0.92, Ink::None, Dye::None, 60.0),
        1.0,
    );
    let house = rect(
        [c[0] - w * 0.3, c[1] - l * 0.15],
        [c[0] + w * 0.3, c[1] + l * 0.3],
    );
    stand.piece(
        &house,
        c,
        0.0,
        Look::new(0.55, Ink::Planks, Dye::Wood, 61.0),
        1.2,
    );
    let funnel = rect(
        [c[0] - w * 0.12, c[1] - l * 0.05],
        [c[0] + w * 0.12, c[1] + l * 0.08],
    );
    stand.piece(
        &funnel,
        c,
        0.0,
        Look::new(0.2, Ink::None, Dye::Red, 62.0),
        1.6,
    );
    for k in 0..4 {
        let age = k as f32 * 0.6 + (go.steamer * 30.0) % 0.6;
        let p = [
            c[0] + age * 2.0 * v.ppp,
            c[1] - l * 0.1 - age * 14.0 * v.ppp,
        ];
        blob(
            p,
            (3.0 + 3.5 * age) * v.ppp,
            10,
            age,
            63.0 + k as f32,
            0.4,
            &mut s.a,
        );
        stand.piece(
            &s.a,
            p,
            0.0,
            Look::new(0.3, Ink::None, Dye::Smoke, 63.0 + k as f32),
            1.4,
        );
    }
}
