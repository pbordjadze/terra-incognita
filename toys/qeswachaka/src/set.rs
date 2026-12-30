//! The set: the gorge of the Apurímac at the bridge, built as a model on the stand. The walls are
//! plasticine pressed over a frame, in the colours of the season's hillsides; the stone abutments and the
//! anchor beams the cables are tied round are pebbles; the river far below is crumpled cellophane over blue
//! clay; the ichu grass on the slopes is tufts of dry fibre stuck into the clay; the distant mountains are
//! larger, softer lumps at the back, and the clouds cotton wool. The set isn't touched between frames
//! except where a figure moves, so its marks hold still.

use crate::bridge::SPAN;
use crate::clay::{Blob, Mat};

/// The river below the bridge (Slate: 60 feet down).
pub const RIVER_Y: f64 = -18.0;

/// A small seeded random source (the set is built the same way every time).
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    /// A number in [0, 1).
    pub fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn signed(&mut self) -> f64 {
        self.unit() * 2.0 - 1.0
    }
}

/// Where the river runs below a point of the gorge's line (x of its middle at z).
pub fn river_x(z: f64) -> f64 {
    // straight through the narrows at the bridge, bending away beyond
    let bend = smooth((z.abs() - 15.0) / 30.0);
    SPAN * 0.5 + bend * (6.0 * (z / 30.0).sin() - 1.2 * (z / 11.0).sin())
}

/// The gorge's half-width at its lip, at z: narrowest at the bridge (the builders chose the narrows).
pub fn lip(z: f64) -> f64 {
    SPAN * 0.5 + 0.12 * z.abs() + 2.0 * (z / 17.0).sin().abs()
}

/// The ground's height at s metres from the river's middle, where the lip is `w` from it, at z along the
/// gorge: the river's floor, the walls (steep near the water and at the lip, a bench of scree between), a
/// terrace on each lip where the paths come to the bridge, then the hills and, far back, the mountains.
/// The rock's beds, how thick (m).
const BED: f64 = 2.6;

pub fn ground(s: f64, w: f64, z: f64) -> f64 {
    let s = s.abs();
    let floor = 4.5;
    if s < floor {
        return RIVER_Y;
    }
    // the wall, steep near the water and at the lip (carried on past the lip, where it would rise sheer)
    // the walls are ribbed and gullied where rain has run down them
    let rib = 0.9 * (z / 2.7).sin() + 0.6 * (z / 1.3 + 2.0).sin() + 0.5 * (z / 6.1).sin();
    let k = ((s - floor + rib * (1.0 - (s / w).min(1.0))) / (w - floor)).max(0.0);
    let smooth_wall = RIVER_Y * (1.0 - k.powf(0.75));
    // laid down in beds that weather back unevenly: a cliff, then a ledge, tilted a little along the gorge
    let b = (smooth_wall + 0.08 * z) / BED;
    let f = b - b.floor();
    let wall =
        (BED * (b.floor() + f - 0.11 * (std::f64::consts::TAU * f).sin()) - 0.08 * z).min(0.0);
    // the land above it
    let up = s - w;
    let terrace = 0.06 * up.min(7.0);
    let hills = (up - 7.0).max(0.0);
    let roll = (hills / 13.0 + z / 23.0).sin() * 2.5 * (hills / 25.0).min(1.0);
    let range = 85.0
        * smooth((hills - 70.0) / 120.0)
        * (0.65 + 0.35 * ((z / 37.0).sin() * (z / 61.0 + 1.0).cos()));
    let land = terrace + hills * 0.2 + roll + range;
    // the lip rounded where the two meet, as a thumb smooths it
    smin(wall, land, 1.2)
}

/// A smooth minimum (polynomial, width `k`).
fn smin(a: f64, b: f64, k: f64) -> f64 {
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - h * h * k * 0.25
}

pub fn smooth(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// The season's colours: the hills green in the rains, gold in the dry months (0 wet, 1 dry).
pub fn hill(dry: f32, r: &mut Rng) -> [f32; 3] {
    let wet = [0.36, 0.47, 0.22];
    let dryc = [0.66, 0.55, 0.36];
    let v = 0.9 + 0.2 * r.unit() as f32;
    let mut c = [0.0; 3];
    for k in 0..3 {
        c[k] = (wet[k] + (dryc[k] - wet[k]) * dry) * v;
    }
    c
}

/// The ichu's tufts: straw in the dry months, a greener straw in the rains.
pub fn straw(dry: f32, r: &mut Rng) -> [f32; 3] {
    let v = 0.85 + 0.3 * r.unit() as f32;
    let g = [0.62, 0.62, 0.32];
    let s = [0.86, 0.72, 0.42];
    let mut c = [0.0; 3];
    for k in 0..3 {
        c[k] = (g[k] + (s[k] - g[k]) * dry) * v;
    }
    c
}

/// Builds the set's pieces for a season into `out` (the ground itself is ground.rs's mesh).
pub fn build(out: &mut Vec<Blob>, dry: f32) {
    let mut r = Rng::new(0x00e5_ca4a);
    rocks(out, &mut r);
    slopes(out, dry, &mut r);
    river(out, &mut r);
    banks(out, &mut r);
    far_bank(out, dry, &mut r);
}

/// Boulders fallen from the walls: grey pebbles at their foot and in the river.
fn rocks(out: &mut Vec<Blob>, r: &mut Rng) {
    for _ in 0..22 {
        let z = -30.0 + r.unit() * 90.0;
        let w = lip(z);
        // fallen to the walls' foot, where the river rolls them
        let s = 4.4 + r.unit() * r.unit() * (w - 5.0) * 0.4;
        let side = if r.unit() < 0.5 { -1.0 } else { 1.0 };
        let y = ground(s, w, z);
        let rad = 0.3 + r.unit() * 0.6;
        let v = 0.4 + 0.15 * r.unit() as f32;
        let p = [river_x(z) + side * (s + rad * 0.3), y - rad * 0.2, z];
        out.push(Blob::ball(
            p,
            rad,
            [v * 1.04, v * 0.96, v * 0.88],
            Mat::Stone,
            r.unit() as f32 * 70.0,
        ));
    }
}

/// The ichu stuck into the slopes above the walls.
fn slopes(out: &mut Vec<Blob>, dry: f32, r: &mut Rng) {
    for _ in 0..900 {
        let z = -25.0 + r.unit() * 85.0;
        let w = lip(z);
        let s = w - 3.0 + r.unit() * 30.0;
        let side = if r.unit() < 0.5 { -1.0 } else { 1.0 };
        let y = ground(s, w, z);
        let p = [river_x(z) + side * s, y - 0.05, z];
        let tall = 0.45 + 0.35 * r.unit();
        // none right under the lens, where they'd stand as tall as the stones
        if p[0] < -0.6 && p[2].abs() < 4.0 {
            continue;
        }
        tuft(out, p, tall, dry, r);
    }
}

/// A tuft of ichu: a few dry blades fanning up from a point.
pub fn tuft(out: &mut Vec<Blob>, p: [f64; 3], tall: f64, dry: f32, r: &mut Rng) {
    let c = straw(dry, r);
    for _ in 0..7 {
        let a = r.signed() * 0.6;
        let b = r.signed() * 0.6;
        let top = [p[0] + a * tall * 0.6, p[1] + tall, p[2] + b * tall * 0.6];
        out.push(Blob::new(
            p,
            tall * 0.035,
            top,
            tall * 0.008,
            c,
            Mat::Clay,
            r.unit() as f32 * 50.0,
        ));
    }
}

/// The Apurímac far below: blue-green clay with crumpled cellophane over it, white where it breaks on
/// stones.
fn river(out: &mut Vec<Blob>, r: &mut Rng) {
    let mut z = -36.0;
    while z < 70.0 {
        let xr = river_x(z);
        // stones in the stream, white where the water breaks on them
        if r.unit() < 0.45 {
            let p = [xr + r.signed() * 3.2, RIVER_Y - 0.25, z];
            let rad = 0.35 + r.unit() * 0.45;
            out.push(Blob::ball(p, rad, [0.42, 0.4, 0.37], Mat::Stone, 3.0));
            for k in 0..3 {
                let foam = [
                    p[0] + r.signed() * 0.3,
                    RIVER_Y - 0.15,
                    p[2] + rad + k as f64 * 0.35,
                ];
                out.push(Blob::ball(
                    foam,
                    rad * (0.3 - 0.07 * k as f64),
                    [0.9, 0.93, 0.92],
                    Mat::Cotton,
                    z as f32 + k as f32,
                ));
            }
        }
        z += 1.3;
    }
}

/// The stone abutments on both lips, and the stone beams the cables are tied round.
fn banks(out: &mut Vec<Blob>, r: &mut Rng) {
    for (x0, dir) in [(0.0, -1.0), (SPAN, 1.0)] {
        // the abutment: laid stones stepping down the lip, and a paving of fitted stones behind it where
        // the path comes to the bridge (pressed in like pillows, a thumb's width of joint between)
        let near = x0 == 0.0;
        // on the near bank only the two top courses under the cables show over the lip: the band of laid
        // stones across the whole picture said nothing
        let (rows, zw) = if near { (2, 1.3) } else { (4, 2.2) };
        for row in 0..rows {
            let y = -0.5 - row as f64 * 0.55 - if near { 0.25 } else { 0.0 };
            let mut z = -zw;
            while z <= zw {
                let x = x0 + dir * (0.4 + row as f64 * 0.25);
                let v = 0.5 + 0.12 * r.unit() as f32;
                let rr = 0.3 + 0.06 * r.unit();
                out.push(Blob::new(
                    [x, y, z],
                    rr,
                    [x + dir * 0.3, y, z + 0.2],
                    rr * 0.95,
                    [v, v * 0.94, v * 0.86],
                    Mat::Stone,
                    r.unit() as f32 * 40.0,
                ));
                z += 0.62;
            }
        }
        // the paving where the path comes to the bridge, on the far bank only: on the near one the stones a
        // finger drags stand on bare earth, the only stones there
        if near {
            continue;
        }
        let (x_end, z0, z1, size) = (4.2, -3.2, 4.2, 0.3);
        let mut row = 0;
        let mut x = 0.35;
        while x < x_end {
            let mut z = z0 + if row % 2 == 1 { 0.3 } else { 0.0 };
            while z < z1 {
                let rr = size + 0.08 * r.unit();
                let (px, pz) = (x0 + dir * (x + 0.08 * r.signed()), z + 0.08 * r.signed());
                let g = ground((px - river_x(pz)).abs(), lip(pz), pz);
                let v = 0.52 + 0.1 * r.unit() as f32;
                let warm = 0.9 + 0.08 * r.unit() as f32;
                let th = r.unit() * std::f64::consts::TAU;
                let (dx, dz) = (0.1 * th.cos(), 0.1 * th.sin());
                out.push(Blob::new(
                    [px - dx, g - rr * 0.55, pz - dz],
                    rr,
                    [px + dx, g - rr * 0.55, pz + dz],
                    rr * (0.85 + 0.15 * r.unit()),
                    [v, v * warm, v * warm * 0.92],
                    Mat::Stone,
                    r.unit() as f32 * 40.0,
                ));
                z += size * 1.67 + 0.12 * r.unit();
            }
            x += size * 1.6;
            row += 1;
        }
        // the floor's anchor beam, across the platform behind the lip, and the handrails' posts (on the near
        // bank the cables are lashed round the anchor stones instead: figures.rs)
        let xb = x0 + dir * 1.6;
        out.push(Blob::new(
            [xb, -0.15, -1.2],
            0.28,
            [xb, -0.15, 1.2],
            0.28,
            [0.55, 0.52, 0.47],
            Mat::Stone,
            7.0,
        ));
        for z in [-0.9, 0.9] {
            out.push(Blob::new(
                [xb + dir * 0.3, -0.3, z],
                0.17,
                [xb + dir * 0.3, 1.1, z],
                0.13,
                [0.58, 0.55, 0.5],
                Mat::Stone,
                11.0 + z as f32,
            ));
        }
    }
}

/// Cotton-wool clouds hung on wires against the sky board (moved along by the wind: air.rs).
pub fn clouds(out: &mut Vec<Blob>, r: &mut Rng) {
    for k in 0..7 {
        let x = 230.0 + 40.0 * r.unit();
        let y = 24.0 + 16.0 * r.unit();
        let z = -120.0 + k as f64 * 55.0 + 20.0 * r.unit();
        for _ in 0..6 {
            let p = [
                x + r.signed() * 4.0,
                y + r.signed() * 2.5,
                z + r.signed() * 11.0,
            ];
            out.push(Blob::ball(
                p,
                4.0 + 4.0 * r.unit(),
                [0.97, 0.96, 0.94],
                Mat::Cotton,
                k as f32 * 7.0,
            ));
        }
    }
}

/// Where the far bank's field walls run, metres beyond its lip (ground.rs colours the plots between).
pub const WALLS: [f64; 2] = [7.0, 17.0];

/// The far bank above the lip: the farm the carriers come from. Field walls of piled stones (pirka) along
/// the contours, broken where a gap lets the animals through, the path climbing from the bridge between
/// them, and a house of adobe under a thatch of ichu.
fn far_bank(out: &mut Vec<Blob>, dry: f32, r: &mut Rng) {
    let at = |u: f64, z: f64| {
        let w = lip(z);
        let x = river_x(z) + w + u;
        [x, ground(w + u, w, z), z]
    };
    // the walls: low courses of fitted stones along the slope, at these distances beyond the lip
    for (n, &u) in WALLS.iter().enumerate() {
        let mut z = -24.0 + 3.0 * r.unit();
        let wall = |z: f64| at(u + 0.6 * (z / 4.0 + n as f64).sin(), z);
        while z < 24.0 {
            let step = 0.55 + 0.15 * r.unit();
            let gap = (z - (n as f64 * 9.0 - 7.0)).abs() < 1.4 || z.abs() < 1.6;
            if !gap {
                let (p, q) = (wall(z), wall(z + step * 0.9));
                let v = 0.46 + 0.1 * r.unit() as f32;
                let rr = 0.17 + 0.05 * r.unit();
                out.push(Blob::new(
                    [p[0], p[1] + rr * 0.5, p[2]],
                    rr,
                    [q[0], q[1] + rr * 0.5, q[2]],
                    rr * 0.9,
                    [v * 1.05, v * 0.96, v * 0.84],
                    Mat::Stone,
                    r.unit() as f32 * 40.0,
                ));
            }
            z += step;
        }
    }
    // the path: beaten earth, paler than the fields, from the bridge's paving up through the walls' gaps
    let mut u: f64 = 4.2;
    while u < 36.0 {
        let z = 1.2 * (u / 6.0).sin() + 0.04 * u;
        let p = at(u, z);
        out.push(Blob::new(
            [p[0], p[1] - 0.05, p[2] - 0.5],
            0.12,
            [p[0], p[1] - 0.05, p[2] + 0.5],
            0.12,
            [0.78, 0.66, 0.5],
            Mat::Clay,
            u as f32,
        ));
        u += 0.35;
    }
    house(out, at(14.0, -8.0), dry, r);
}

/// A farmhouse: walls of adobe blocks, a dark doorway, a steep thatch of ichu.
fn house(out: &mut Vec<Blob>, at: [f64; 3], dry: f32, r: &mut Rng) {
    let (w, d, h) = (1.4, 1.1, 1.2);
    let adobe = [0.62, 0.46, 0.33];
    for row in 0..4 {
        let y = at[1] + 0.15 + row as f64 * 0.3;
        for (a, b) in [
            ([-w, -d], [w, -d]),
            ([w, -d], [w, d]),
            ([w, d], [-w, d]),
            ([-w, d], [-w, -d]),
        ] {
            let v = 0.92 + 0.12 * r.unit() as f32;
            out.push(Blob::new(
                [at[0] + a[0], y, at[2] + a[1]],
                0.17,
                [at[0] + b[0], y, at[2] + b[1]],
                0.17,
                [adobe[0] * v, adobe[1] * v, adobe[2] * v],
                Mat::Clay,
                row as f32 * 5.0 + a[0] as f32,
            ));
        }
    }
    // the doorway, toward the path
    out.push(Blob::new(
        [at[0] - w - 0.08, at[1] + 0.2, at[2] + 0.3],
        0.24,
        [at[0] - w - 0.08, at[1] + 0.75, at[2] + 0.3],
        0.2,
        [0.12, 0.08, 0.06],
        Mat::Clay,
        3.0,
    ));
    // the thatch: bundles of straw laid from the ridge down over the walls
    let c = straw(dry, r);
    let top = [at[0], at[1] + h + 1.3, at[2]];
    for k in 0..18 {
        let a = k as f64 / 18.0 * std::f64::consts::TAU;
        let eave = [
            at[0] + a.cos() * (w + 0.35),
            at[1] + h,
            at[2] + a.sin() * (d + 0.35),
        ];
        let v = 0.85 + 0.25 * r.unit() as f32;
        out.push(Blob::new(
            top,
            0.12,
            eave,
            0.32,
            [c[0] * v, c[1] * v, c[2] * v],
            Mat::Clay,
            k as f32,
        ));
    }
}
