//! The scene as it opens, and the airbrushed cels laid over the board each exposure: the clouds, their
//! shadows on the land, and the shimmer of warm air over ground a finger is warming.

use crate::airbrush::{CLOUD, SHIMMER};
use crate::birds::{Flock, State};
use crate::camera::Cel;
use crate::sky::Sky;
use crate::view::{View, EYE};

/// The opening: a big kettle already turning over the plain ahead, a smaller one to the north, a stream
/// peeling off the big one's top toward Batumi, harriers low over the fields, a cumulus on the big one.
pub fn open(sky: &mut Sky, flock: &mut Flock, view: &View) {
    let ha = view.half_a();
    let z1 = 1050.0;
    let a1 = -0.12 * ha;
    let t1 = sky.add_thermal(a1 * z1 + 60.0, z1, 10.0, 2.3);
    let z2 = 2300.0;
    let t2 = sky.add_thermal(0.7 * ha * z2, z2, 10.0, 1.9);
    for t in sky.thermals.iter_mut() {
        t.w = t.want;
        t.top = (248.0 + 305.0 * t.w).min(crate::sky::CLOUD_BASE - 40.0);
        t.age = 30.0;
        t.turn = if t.id == t1 { 1.0 } else { -1.0 };
        // the big kettle has hours of sun in it yet
        t.life = if t.id == t1 { 900.0 } else { t.life };
    }
    if let Some(t) = sky.thermals.iter().find(|t| t.id == t1).cloned() {
        let c = t.core(crate::sky::CLOUD_BASE);
        let cid = sky.add_cloud(c[0], t.z + 150.0, 420.0, 0.75);
        if let Some(cl) = sky.clouds.last_mut() {
            cl.want = 1.0;
        }
        if let Some(th) = sky.thermals.iter_mut().find(|th| th.id == t1) {
            th.cloud = Some(cid);
        }
    }
    sky.add_cloud(-0.6 * ha * 3800.0, 3800.0, 600.0, 0.95);
    for (t, n) in [(t1, 120), (t2, 30)] {
        let Some(th) = sky.thermal(t).cloned() else {
            continue;
        };
        // a kettle in rings: a dozen or so birds to a ring, all round it at one height, turning together,
        // the rings stacked up the thermal and a little wider toward the top
        let rings = (n / 13).max(2);
        for k in 0..n {
            let kind = pick(k);
            let i = flock.add([th.x, 300.0, th.z], kind, State::Glide);
            let l = k % rings;
            let j = k / rings;
            let per = n.div_ceil(rings);
            let u = (l as f64 + 0.5) / rings as f64;
            let y = th.ground
                + 50.0
                + (th.top - th.ground - 90.0) * u
                + 12.0 * ((k * 5 % 7) as f64 - 3.0);
            let r = (if t == t1 { 95.0 } else { 70.0 }) * (0.8 + 0.5 * u);
            let theta = std::f64::consts::TAU * j as f64 / per as f64
                + 0.9 * l as f64
                + 0.12 * ((k * 3 % 5) as f64 - 2.0);
            flock.seat(i, sky, t, theta, y, Some(r));
        }
    }
    // the stream from the big kettle's top, gliding off south toward Batumi
    if let Some(th) = sky.thermal(t1).cloned() {
        let dir = crate::birds::south();
        for k in 0..34 {
            let d = 90.0 + k as f64 * 55.0;
            let p = [
                th.x + dir.sin() * d + 20.0 * ((k * 7 % 5) as f64 - 2.0),
                th.top - 60.0 - d / 12.0,
                th.z + dir.cos() * d + 30.0 * ((k * 3 % 4) as f64 - 1.5),
            ];
            flock.add(p, pick(k + 3), State::Glide);
        }
    }
    for k in 0..4 {
        let z = 1100.0 + 400.0 * k as f64;
        flock.add(
            [0.2 * ha * z * k as f64, 150.0 + 20.0 * k as f64, z],
            3,
            State::Flap,
        );
    }
    // and one gliding close by, big enough to name
    flock.flyby(view, 0.55);
    let _ = EYE;
}

/// A species for the k-th bird of the opening, in about the day's shares.
fn pick(k: usize) -> usize {
    match k % 20 {
        0..=8 => 0,
        9..=14 => 1,
        15..=17 => 2,
        18 => 4,
        _ => 0,
    }
}

/// Warm air rising from where a finger warms, up the thermal's leaning core to its top: shimmer drawings
/// stacked up it, each climbing and fading as it goes, so the kettle it feeds is seen to come from there.
fn column(
    th: &crate::sky::Thermal,
    view: &View,
    t: f64,
    fade: f64,
    put: &mut impl FnMut([f64; 2], f64),
) {
    let step = 110.0;
    let n = ((th.top - th.ground) / step).floor().max(0.0) as usize;
    for k in 0..n {
        let y = th.ground + step * (k as f64 + (t * 0.8).fract() + 0.5);
        if y > th.top {
            continue;
        }
        let c = th.core(y);
        if let Some(g) = view.project([c[0], y, c[1]]) {
            let up = (y - th.ground) / (th.top - th.ground).max(1.0);
            put([g[0], g[1]], fade * (0.6 - 0.4 * up));
        }
    }
}

/// The clouds' cels and the shimmer's, and the shadows (centre, radii in px, darkness).
pub fn airbrushed(
    sky: &Sky,
    view: &View,
    ppp: f64,
    fizzles: &[([f64; 2], f64)],
    t: f64,
    clouds: &mut Vec<Cel>,
    shadows: &mut Vec<[f32; 5]>,
) {
    let sw = (2 * CLOUD[0]) as f32;
    let sh = (2 * CLOUD[1] + SHIMMER[1]) as f32;
    let mut order: Vec<usize> = (0..sky.clouds.len()).collect();
    order.sort_by(|&a, &b| {
        sky.clouds[b]
            .z
            .partial_cmp(&sky.clouds[a].z)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    for i in order {
        let c = &sky.clouds[i];
        let Some(base) = view.project([c.x, c.y, c.z]) else {
            continue;
        };
        let width = c.size * (0.35 + 0.65 * c.grown) * view.f / c.z * ppp;
        let scale = width / CLOUD[0] as f64;
        let hgt = CLOUD[1] as f64 * scale * (0.5 + 0.5 * c.grown);
        let cx = base[0] * ppp;
        // the cel's flat base is 0.8 of the way down it
        let cy = base[1] * ppp - 0.3 * hgt;
        let u0 = (c.look % 2 * CLOUD[0]) as f32 / sw;
        let v0 = (c.look / 2 * CLOUD[1]) as f32 / sh;
        clouds.push(Cel {
            at: [cx as f32, cy as f32],
            half: [(0.5 * width) as f32, (0.5 * hgt) as f32],
            uv0: [u0, v0],
            uv1: [u0 + CLOUD[0] as f32 / sw, v0 + CLOUD[1] as f32 / sh],
            look: [
                0.86,
                ((c.z - 1500.0) / 9000.0).clamp(0.0, 0.3) as f32,
                (c.grown * 1.6).min(1.0) as f32,
                0.0,
            ],
        });
        let r = c.shade_r();
        let o = c.shadow();
        if r > 5.0 && o[1] > 300.0 {
            if let Some(g) = view.project([o[0], 10.0, o[1]]) {
                let rx = r * view.f / o[1] * ppp;
                let ry = rx * (EYE / o[1]).min(0.6) * 1.3;
                shadows.push([
                    (g[0] * ppp) as f32,
                    (g[1] * ppp) as f32,
                    rx as f32,
                    ry as f32,
                    (0.30 * c.grown) as f32,
                ]);
            }
        }
    }
    // warm air shimmering over the ground a finger warms, and over the sea for a moment, where it fizzles
    let frame = ((t * 6.0) as usize) % 3;
    let su = (frame * SHIMMER[0]) as f32 / sw;
    let sv = (2 * CLOUD[1]) as f32 / sh;
    let cel = |at: [f64; 2], z: f64, alpha: f64| -> Cel {
        let hgt = (150.0 * view.f / z).clamp(40.0, 260.0) * ppp;
        Cel {
            at: [(at[0] * ppp) as f32, (at[1] * ppp - 0.5 * hgt) as f32],
            half: [(0.25 * hgt) as f32, (0.5 * hgt) as f32],
            uv0: [su, sv],
            uv1: [su + SHIMMER[0] as f32 / sw, sv + SHIMMER[1] as f32 / sh],
            look: [0.8, 0.0, alpha as f32, 0.0],
        }
    };
    for th in &sky.thermals {
        if th.finger.is_some() || th.age < 4.0 {
            let fade = if th.finger.is_some() {
                (th.held / 2.0).min(1.0)
            } else {
                1.0 - th.age / 4.0
            };
            if let Some(g) = view.project([th.x, th.ground, th.z]) {
                clouds.push(cel([g[0], g[1]], th.z, fade));
            }
        }
        if th.held > 0.0 {
            // while the finger warms it, and fainter after, while the thermal it raised still lifts
            let fade = if th.finger.is_some() {
                (th.held / 2.0).min(1.0)
            } else {
                0.45 * ((th.w - 0.8) / 1.2).clamp(0.0, 1.0)
            };
            column(th, view, t, fade, &mut |at, a| {
                clouds.push(cel(at, th.z, a))
            });
        }
    }
    for (at, t0) in fizzles {
        let k = 1.0 - ((t - t0) / 0.9).clamp(0.0, 1.0);
        if k > 0.0 {
            clouds.push(cel(*at, 2500.0, 0.8 * k));
        }
    }
}
