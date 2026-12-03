//! The field as the toy opens on it: a dome of salt stepped in terraces with red rims, pools held
//! behind the rims, three springs running with their cones, and the pillars of springs long dry; under
//! the skin the terraces of springs long buried, layer on layer, each the colour it had when covered.

use crate::brine::{at, Field, BRINE, H, SALT, W};
use crate::vent::Vent;

/// The terraces' step (pixels) and their rims' height.
const STEP: usize = 11;
const RIM: usize = 5;

/// The buried terraces as they come, top down: each one's age (s, so its colour) and thickness (px).
const STRATA: [(f32, f32); 8] = [
    (70.0, 9.0),
    (44.0, 4.0),
    (80.0, 12.0),
    (60.0, 6.0),
    (80.0, 9.0),
    (30.0, 3.0),
    (75.0, 11.0),
    (50.0, 5.0),
];

/// The layer `depth` pixels down falls in: its age, and how far into it (px).
fn strata(depth: f32) -> (f32, f32) {
    let whole: f32 = STRATA.iter().map(|l| l.1).sum();
    let mut d = depth % whole;
    for &(age, thick) in &STRATA {
        if d < thick {
            return (age, d);
        }
        d -= thick;
    }
    (STRATA[0].0, 0.0)
}

fn raw(x: usize) -> f32 {
    let u = (x as f32 - 128.0) / 128.0;
    14.0 + 70.0 * u.abs().powf(1.3)
}

fn terrace(x: usize) -> usize {
    (raw(x) / STEP as f32).ceil() as usize
}

/// Whether column `x` is a rim: within RIM pixels inside the step's outer edge.
fn rim(x: usize) -> bool {
    let out: i32 = if x < 128 { -1 } else { 1 };
    let k = terrace(x);
    (1..=RIM as i32 + 1).any(|d| {
        let nx = x as i32 + out * d;
        nx >= 0 && nx < W as i32 && terrace(nx as usize) > k
    })
}

/// The ground's top at `x`, before any spring has built on it.
pub fn surface(x: usize) -> usize {
    let s = terrace(x) * STEP;
    if rim(x) { s - RIM } else { s }.min(H - 1)
}

fn noise(f: &mut Field) -> f32 {
    f.rand() - 0.5
}

/// A new field from `seed`, already running.
pub fn field(seed: u32) -> Field {
    let mut f = Field::empty(seed);
    for x in 0..W {
        let s = surface(x);
        let young = 1.0 - ((x as f32 - 128.0).abs() / 128.0).powi(2);
        let fx = x as f32;
        let wave =
            3.0 * (fx * 0.05).sin() + 2.0 * (fx * 0.013 + 1.0).sin() + 1.5 * (fx * 0.21).sin();
        // the buried surfaces lie as the dome did, layer on layer
        let lie = raw(x);
        for y in s..H {
            let d = (y - s) as f32;
            let under = y as f32 - lie + wave;
            // the skin: young near the middle, older outward; under it the terraces of springs long
            // buried, each layer the colour it had when the next covered it, its top rusted while it
            // lay open
            let age = if d < 3.0 && rim(x) {
                // a rim, iron-red where the brine spills over it
                115.0 + 20.0 * (1.0 - young)
            } else if d < 3.0 {
                4.0 + 90.0 * (1.0 - young)
            } else {
                let (layer, into) = strata(under.max(0.0));
                if into < 1.0 {
                    110.0
                } else {
                    layer
                }
            };
            let born = -(age + 4.0 * noise(&mut f));
            f.set(x, y, SALT, born);
        }
    }
    pools(&mut f);
    for (x, h) in [(30usize, 14usize), (62, 9), (224, 17), (236, 8)] {
        pillar(&mut f, x, h, -190.0);
    }
    for (x, h, life) in [(100usize, 12usize, 70.0f32), (146, 7, 95.0), (178, 4, 40.0)] {
        // the first field is the one drawn; one loaded again has its springs elsewhere
        let x = if seed == crate::SEED {
            x
        } else {
            (x as f32 + 36.0 * (f.rand() - 0.5)) as usize
        };
        cone(&mut f, x, h);
        let base = surface(x);
        let mut v = Vent::new(x, base, life);
        v.age = life * 0.3;
        v.top = base - h;
        f.vents.push(v);
    }
    f.next_open = 8.0;
    for _ in 0..45 {
        f.step();
    }
    f.events.clear();
    f
}

/// Brine standing behind every rim, older the further down the dome.
fn pools(f: &mut Field) {
    for x in 0..W {
        if rim(x) {
            continue;
        }
        let s = surface(x);
        let k = terrace(x) as f32;
        for y in s.saturating_sub(RIM)..s {
            let born = -(6.0 + 10.0 * (k - 2.0).max(0.0) + 6.0 * noise(f));
            f.set(x, y, BRINE, born);
        }
    }
}

/// A dry spring's pillar: `h` pixels of old salt standing on the ground.
fn pillar(f: &mut Field, x: usize, h: usize, born: f32) {
    let s = surface(x);
    for dx in 0..4usize {
        let cx = (x + dx).min(W - 1);
        let top = s.saturating_sub(h - (dx % 3));
        for y in top..s {
            let b = born - 30.0 * noise(f).abs();
            f.set(cx, y, SALT, b);
        }
    }
}

/// A running spring's cone: walls of young salt either side of an open pipe.
fn cone(f: &mut Field, x: usize, h: usize) {
    let s = surface(x);
    for dx in [-3i32, -2, -1, 1, 2, 3] {
        let cx = (x as i32 + dx) as usize;
        let tall = h.saturating_sub((dx.unsigned_abs() as usize - 1) * h / 3);
        for k in 0..tall {
            let y = s - 1 - k;
            // the top is the youngest
            let born = -((k as f32 / tall.max(1) as f32) * -6.0 + 14.0 + 4.0 * noise(f));
            if f.cells[at(cx, y)] != SALT {
                f.set(cx, y, SALT, born);
            }
        }
    }
}
