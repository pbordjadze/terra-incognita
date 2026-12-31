//! Where the cranes stand: the near roost in pairs in the shallows either side of the sandbar, placed so each
//! figure reads (near the blind clear of the others, farther out in rows, never one straight behind
//! another), and the far roost's dense bands out to the far bank.

use crate::roost::{Crane, Far, Rng, Who, BAR, FAR, ME_AT, NEAR, NEAR_FAR};

/// A standing crane's box on the screen, in units of the view's focal length: across from the centre, and
/// down from the eye's level (its feet at the bottom), so boxes at any depth compare.
fn boxed(q: [f32; 2]) -> [f32; 4] {
    let s = 1.0 / q[1].max(0.5);
    let x = q[0] * s;
    let y = EYE * s;
    [x - 0.4 * s, x + 0.42 * s, y - 1.2 * s, y]
}

/// How much of the smaller of two boxes the other covers (0..1), and how far apart their middles are
/// across, in the nearer one's widths.
fn overlap(a: [f32; 4], b: [f32; 4]) -> (f32, f32) {
    let w = (a[1].min(b[1]) - a[0].max(b[0])).max(0.0);
    let h = (a[3].min(b[3]) - a[2].max(b[2])).max(0.0);
    let area = |q: [f32; 4]| (q[1] - q[0]) * (q[3] - q[2]);
    let cover = w * h / area(a).min(area(b)).max(1e-6);
    let wide = (a[1] - a[0]).max(b[1] - b[0]);
    let apart = ((a[0] + a[1]) - (b[0] + b[1])).abs() * 0.5 / wide.max(1e-6);
    (cover, apart)
}

/// The eye's height over the water as the view has it on a phone (m): only the boxes' shapes depend on it.
const EYE: f32 = 2.0;

/// Whether a crane at `q` can stand there and still be seen: in the shallows (not on the bar), on the
/// screen, not on the reader's crane or its mate; near the blind, clear of every other figure; farther out,
/// never straight behind another (a crowd of rows, not a stack).
pub fn clear(q: [f32; 2], others: &[[f32; 2]]) -> bool {
    let (x, z) = (q[0], q[1]);
    if !(4.4..NEAR_FAR).contains(&z) || (BAR[0] - 0.3..BAR[1] + 0.3).contains(&z) {
        return false;
    }
    if x.abs() > 0.34 * z + 0.3 {
        return false;
    }
    let me = boxed(ME_AT);
    let b = boxed(q);
    let front = z < BAR[0];
    let mid = z < 22.0;
    if overlap(b, me).0 > if front { 0.04 } else { 0.5 } {
        return false;
    }
    for &o in others {
        let ob = boxed(o);
        let (cover, apart) = overlap(b, ob);
        let near = front || o[1] < BAR[0];
        if near && cover > 0.06 {
            return false;
        }
        // straight behind another of much its size, its head on the other's back: the stack that reads as
        // a jumble (one much farther off reads as farther off, above the other's back)
        let (h0, h1) = (b[3] - b[2], ob[3] - ob[2]);
        let alike = h0.min(h1) / h0.max(h1) > 0.6;
        let rise = (b[3] - ob[3]).abs() / h0.max(h1);
        if alike && apart < if mid { 0.42 } else { 0.3 } && rise < 0.7 {
            return false;
        }
        if alike && cover > if mid { 0.62 } else { 0.75 } {
            return false;
        }
    }
    true
}

/// The roost near the blind: pairs standing in the shallows either side of the sandbar, none on it, a
/// few near the blind and clear of each other, the rest in rows out to the far channels; none on the
/// reader's crane, its mate or a person's place.
pub fn place_near(cranes: &mut Vec<Crane>, slots: &[[f32; 2]], r: &mut Rng) {
    let mut tries = 0;
    // the first person's place kept clear around, so a person's crane stands plain to see
    let first = &slots[..slots.len().min(ROOMY)];
    let mut taken: Vec<[f32; 2]> = cranes.iter().map(|c| [c.x, c.z]).collect();
    // the places people's cranes stand are the roost's own until someone comes
    for &q in slots {
        cranes.push(Crane::new(q[0], q[1], Who::Wild, r));
        taken.push(q);
    }
    while cranes.len() < NEAR + 1 && tries < 30_000 {
        tries += 1;
        let front = r.chance(0.1);
        let z = if front {
            r.range(4.7, 6.9)
        } else {
            11.0 + (NEAR_FAR - 11.0) * r.f().powf(0.75)
        };
        let x = r.s() * 0.34 * z;
        let gap = r.range(0.55, 0.8);
        let a = [x - gap * 0.5, z];
        let b = [x + gap * 0.5, z + r.s() * 0.12];
        if !clear(a, &taken) || !clear(b, &taken) || !roomy(a, first) || !roomy(b, first) {
            continue;
        }
        let one = Crane::new(a[0], a[1], Who::Wild, r);
        let mut two = Crane::new(b[0], b[1], Who::Wild, r);
        // a pair stands side by side, facing the same way or each other
        two.face = if r.chance(0.6) { one.face } else { 1.0 };
        let mut one = one;
        if two.face > 0.0 && one.face < 0.0 && r.chance(0.5) {
            one.face = 1.0;
            two.face = -1.0;
        }
        taken.push(a);
        taken.push(b);
        cranes.push(one);
        if cranes.len() < NEAR + 1 {
            cranes.push(two);
        }
    }
}

/// How many of the people's places (the first, the plainest to see) have room kept around them.
pub const ROOMY: usize = 1;

/// Whether a crane at `q` leaves these places' figures uncovered (none of it in front of or behind them).
pub fn roomy(q: [f32; 2], places: &[[f32; 2]]) -> bool {
    let b = boxed(q);
    places.iter().all(|&s| overlap(b, boxed(s)).0 <= 0.0)
}

/// Pairs: each crane's mate is its nearest neighbour without one (the reader's first: its mate behind it).
pub fn pair(cranes: &mut [Crane]) {
    for c in cranes.iter_mut() {
        c.mate = None;
    }
    for i in 0..cranes.len() {
        let me = cranes[i].who == Who::Me;
        if cranes[i].mate.is_some() || !(me || cranes[i].who == Who::Wild) {
            continue;
        }
        let mut best = None;
        let mut bd = if me { 2.6f32 } else { 1.6 };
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
