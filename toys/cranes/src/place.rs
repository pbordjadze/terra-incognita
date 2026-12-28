//! Where the cranes stand: the near roost in clusters in the shallows either side of the sandbar, mates
//! paired, and the far roost's dense bands out to the far bank.

use crate::roost::{Crane, Far, Rng, Who, BAR, FAR, ME_AT, NEAR, NEAR_FAR};

/// The roost near the blind: clusters in the shallows either side of the sandbar, none on it, none on the
/// reader's crane or a person's place.
pub fn place_near(cranes: &mut Vec<Crane>, slots: &[[f32; 2]], r: &mut Rng) {
    let mut tries = 0;
    let mut centres: Vec<[f32; 3]> = Vec::new();
    for _ in 0..16 {
        let z = if r.chance(0.35) {
            r.range(4.6, 7.0)
        } else {
            r.range(11.0, NEAR_FAR)
        };
        centres.push([r.s() * 0.3 * z, z, r.range(0.8, 2.6)]);
    }
    while cranes.len() < NEAR + 1 && tries < 20_000 {
        tries += 1;
        let c = centres[(r.bits() % centres.len() as u64) as usize];
        let x = c[0] + r.s() * c[2] * 1.4;
        let z = c[1] + r.s() * c[2] * (0.6 + c[1] / 30.0);
        if !(4.4..NEAR_FAR).contains(&z) || (BAR[0] - 0.3..BAR[1] + 0.3).contains(&z) {
            continue;
        }
        if x.abs() > 0.34 * z + 0.4 {
            continue;
        }
        let room = 0.55 + z * 0.02;
        let clash = cranes
            .iter()
            .any(|o| (o.x - x).abs() < room * 1.1 && (o.z - z).abs() < room * (0.5 + z / 40.0))
            || slots
                .iter()
                .any(|s| (s[0] - x).abs() < room && (s[1] - z).abs() < room);
        if clash || ((x - ME_AT[0]).abs() < 0.9 && (z - ME_AT[1]).abs() < 1.4) {
            continue;
        }
        cranes.push(Crane::new(x, z, Who::Wild, r));
    }
}

/// Pairs: each crane's mate is its nearest neighbour without one.
pub fn pair(cranes: &mut [Crane]) {
    for c in cranes.iter_mut() {
        c.mate = None;
    }
    for i in 0..cranes.len() {
        if cranes[i].mate.is_some() || cranes[i].who != Who::Wild {
            continue;
        }
        let mut best = None;
        let mut bd = 1.6f32;
        for j in 0..cranes.len() {
            if j == i || cranes[j].mate.is_some() || cranes[j].who != Who::Wild {
                continue;
            }
            let d = (cranes[j].x - cranes[i].x).abs() + (cranes[j].z - cranes[i].z).abs();
            if d < bd {
                bd = d;
                best = Some(j);
            }
        }
        if let Some(j) = best {
            cranes[i].mate = Some(j);
            cranes[j].mate = Some(i);
            let f = cranes[i].female;
            cranes[j].female = !f;
        }
    }
}

/// The far roost: dense bands of cranes in the channels out to the far bank.
pub fn place_far(r: &mut Rng) -> Vec<Far> {
    let mut far = Vec::with_capacity(FAR);
    let bands: [(f32, f32, f32); 5] = [
        (40.0, 62.0, 0.55),
        (70.0, 95.0, 0.8),
        (105.0, 140.0, 1.0),
        (150.0, 190.0, 0.9),
        (200.0, 250.0, 0.7),
    ];
    let mut guard = 0;
    while far.len() < FAR && guard < 40_000 {
        guard += 1;
        let b = bands[(r.bits() % bands.len() as u64) as usize];
        let z = r.range(b.0, b.1);
        let span = 0.33 * z;
        // clusters along the band, thinning at its ends
        let x = r.s() * span * b.2;
        let lump = ((x * 0.37 + z * 0.11).sin() + (x * 0.13 - z * 0.05).cos()) * 0.5;
        if lump < -0.25 + r.f() * 0.2 {
            continue;
        }
        far.push(Far {
            x,
            z,
            pose: (r.bits() % 3) as u8,
            here: true,
            face: if r.chance(0.5) { 1.0 } else { -1.0 },
        });
    }
    far.sort_by(|a, b| b.z.total_cmp(&a.z));
    far
}
