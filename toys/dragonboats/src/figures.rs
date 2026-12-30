//! The figures' pieces, cut once: each an outline in metres (y up), as a carver traces a figure on the
//! scraped hide before the knives. A paddler is cut as the Beijing figures were, in jointed parts (torso
//! and head, each arm in two, the paddle), so each part turns on its joint as the rods move it; the boat,
//! its dragon's head and tail, the drum and the banks are cut whole. Holes (an eye, a window) are cut by
//! a keyhole: the knife goes in and round and back out along the same line.

use crate::hide::{Shape, Shapes, BREAK};
use std::f32::consts::{PI, TAU};

/// Every piece, by name.
#[derive(Clone, Copy, Debug, Default)]
pub struct Cuts {
    pub hull: Shape,
    pub head: Shape,
    pub mane: Shape,
    pub parasol: Shape,
    pub tail: Shape,
    pub torso: Shape,
    pub face: Shape,
    pub painted: Shape,
    pub hollow: Shape,
    pub scarf: Shape,
    pub upper: Shape,
    pub fore: Shape,
    pub paddle: Shape,
    pub drum: Shape,
    pub drummer: Shape,
    pub drummer_face: Shape,
    pub drummer_painted: Shape,
    pub stick: Shape,
    pub steerer: Shape,
    pub sweep: Shape,
    pub flag: Shape,
    pub wave: Shape,
    pub hill: Shape,
    pub willow: Shape,
    pub crown: Shape,
    pub cloud: Shape,
    pub strand: Shape,
    pub temple: Shape,
    pub crowd: Shape,
    pub near_crowd: Shape,
    /// the banks' ground under the crowds, one long strip each (the crowds' tiles stand in it)
    pub far_slab: Shape,
    pub near_slab: Shape,
    pub pole: Shape,
    pub banner: Shape,
    pub coin: Shape,
    pub lamp_glass: Shape,
}

/// The period of a wave strip's tile and of a crowd panel's (m): laid end to end, they join.
pub const WAVE_TILE: f32 = 3.0;
/// Where the water strips begin and end along the river (m): past the start and the finish.
pub const WATER_FROM: f32 = -80.0;
pub const WATER_TO: f32 = 320.0;
pub const CROWD_TILE: f32 = 6.0;
/// The boat's length (IDBF standard boat, 12.4 m) and where its paddlers sit along it (m from the middle).
pub const HULL: f32 = 12.4;
pub const BENCHES: usize = 10;
pub fn bench_x(i: usize) -> f32 {
    // bench 0 nearest the drum, at the bow (+x)
    3.9 - i as f32 * 0.9
}
/// The arm's two parts (m).
pub const UPPER: f32 = 0.34;
pub const FORE: f32 = 0.32;
/// Where the shoulder is on the torso, from the hip (m, before the lean turns it).
pub const SHOULDER: [f32; 2] = [0.04, 0.58];
/// The paddle: its top hand's grip from the blade's tip (m), and the lower hand's.
pub const PADDLE: f32 = 1.25;
pub const GRIP_LOW: f32 = 0.62;

fn ellipse(c: [f32; 2], r: [f32; 2], n: usize, from: f32, to: f32) -> Vec<[f32; 2]> {
    (0..=n)
        .map(|k| {
            let a = from + (to - from) * k as f32 / n as f32;
            [c[0] + r[0] * a.cos(), c[1] + r[1] * a.sin()]
        })
        .collect()
}

/// A capsule from (0, 0) along +x, `len` long and `w` thick.
fn capsule(len: f32, w: f32) -> Vec<[f32; 2]> {
    let mut p = ellipse([len, 0.0], [w, w], 6, -PI / 2.0, PI / 2.0);
    p.extend(ellipse([0.0, 0.0], [w, w], 6, PI / 2.0, 1.5 * PI));
    p
}

/// `outer` with `hole` cut through it by a keyhole from its nearest vertex.
pub fn with_hole(outer: &[[f32; 2]], hole: &[[f32; 2]]) -> Vec<[f32; 2]> {
    let h0 = hole[0];
    let (k, _) = outer
        .iter()
        .enumerate()
        .fold((0, f32::MAX), |best, (i, p)| {
            let d = (p[0] - h0[0]).powi(2) + (p[1] - h0[1]).powi(2);
            if d < best.1 {
                (i, d)
            } else {
                best
            }
        });
    // in to the hole's first point, round it the other way, and back out along the same line
    let mut out: Vec<[f32; 2]> = outer[..=k].to_vec();
    out.push(h0);
    out.extend(hole[1..].iter().rev());
    out.push(h0);
    out.extend_from_slice(&outer[k..]);
    out
}

fn hull() -> Vec<[f32; 2]> {
    let h = HULL / 2.0;
    let mut p = Vec::new();
    // the gunwale, stern to bow, rising at both ends
    for k in 0..=24 {
        let x = -h + HULL * k as f32 / 24.0;
        let u = x / h;
        p.push([x, 0.36 + 0.22 * u.powi(6)]);
    }
    // the bow's cutwater, the keel line, the stern
    p.push([h + 0.15, 0.4]);
    p.push([h - 0.2, -0.05]);
    for k in 0..=12 {
        let x = h - 0.4 - (HULL - 0.8) * k as f32 / 12.0;
        p.push([x, -0.12 + 0.05 * (x / h).powi(2)]);
    }
    p.push([-h - 0.1, 0.3]);
    p
}

fn head() -> Vec<[f32; 2]> {
    // the neck rising from the bow, the head looking ahead, jaws open, two horns swept back, a beard
    let outer: Vec<[f32; 2]> = vec![
        [-0.15, 0.0],
        [-0.08, 0.4],
        [0.04, 0.76],
        [0.02, 1.06],
        [0.16, 1.2],
        [0.24, 1.26],
        [-0.2, 1.62],
        [0.32, 1.34],
        [0.1, 1.76],
        [0.46, 1.38],
        [0.62, 1.36],
        [0.72, 1.42],
        [0.8, 1.36],
        [0.96, 1.3],
        [1.1, 1.34],
        [1.17, 1.22],
        [1.06, 1.13],
        [1.02, 1.04],
        [0.96, 1.1],
        [0.64, 1.06],
        [0.92, 0.99],
        [0.86, 0.93],
        [1.0, 0.9],
        [0.86, 0.84],
        [0.56, 0.84],
        [0.62, 0.7],
        [0.48, 0.74],
        [0.52, 0.58],
        [0.38, 0.66],
        [0.33, 0.42],
        [0.26, 0.0],
    ];
    let eye = ellipse([0.66, 1.24], [0.065, 0.055], 10, 0.0, TAU);
    with_hole(&outer, &eye)
}

/// The mane behind the head: tufts of flame down the back of the neck.
fn mane() -> Vec<[f32; 2]> {
    let mut p = vec![[0.1, 0.05], [0.12, 1.12]];
    let n = 7;
    for k in 0..=n {
        let u = k as f32 / n as f32;
        // along the back of the neck, from the nape down
        let base = [0.08 - 0.22 * u, 1.12 - 1.0 * u];
        let tip = [base[0] - 0.32 + 0.1 * u, base[1] + 0.16];
        p.push(tip);
        p.push([base[0] - 0.02, base[1] - 0.07]);
    }
    p
}

/// One strand of a willow's leaves, hanging from its branch.
fn strand() -> Vec<[f32; 2]> {
    let mut a = Vec::new();
    let mut b = Vec::new();
    for k in 0..=10 {
        let u = k as f32 / 10.0;
        let x = 0.12 * (u * PI).sin() + 0.05 * u;
        let w = 0.045 * (1.0 - u * 0.8) * (1.0 + 0.4 * (u * 18.0).sin().abs());
        a.push([x - w, -1.6 * u]);
        b.push([x + w, -1.6 * u]);
    }
    b.reverse();
    a.extend(b);
    a
}

/// A parasol held up in the crowd.
fn parasol() -> Vec<[f32; 2]> {
    let mut p = vec![[0.015, 0.0], [0.015, 0.62]];
    p.extend(ellipse([0.0, 0.62], [0.32, 0.2], 10, 0.0, PI));
    p.extend([[-0.015, 0.62], [-0.015, 0.0]]);
    p
}

fn tail() -> Vec<[f32; 2]> {
    let mut p = vec![[0.25, 0.0], [0.0, 0.0]];
    // the tail curls up and over, a fringe on its back
    for k in 0..=10 {
        let a = PI * 0.95 * k as f32 / 10.0;
        let r = 0.5 + 0.35 * k as f32 / 10.0;
        p.push([-0.35 - r * 0.5 * a.sin() + 0.1, r * (1.0 - a.cos()) * 0.9]);
    }
    p.push([0.05, 1.45]);
    p.push([0.1, 1.2]);
    for k in (0..=10).rev() {
        let a = PI * 0.9 * k as f32 / 10.0;
        let r = 0.3 + 0.3 * k as f32 / 10.0;
        p.push([
            -0.2 - r * 0.5 * a.sin() + 0.1,
            r * (1.0 - a.cos()) * 0.95 + 0.06,
        ]);
    }
    p
}

/// A seated paddler's body, facing the bow (+x), from the hip to the collar.
fn torso() -> Vec<[f32; 2]> {
    vec![
        [-0.13, -0.02],
        [0.13, -0.02],
        [0.12, 0.2],
        [0.1, 0.46],
        [0.07, 0.6],
        [0.03, 0.64],
        [-0.06, 0.64],
        [-0.1, 0.56],
        [-0.13, 0.4],
        [-0.14, 0.2],
    ]
}

/// A head, cut separately and set in the collar as the Beijing figures' were: a solid face in profile
/// toward the bow, a knot of headscarf behind, its features painted on (`painted`), as the troupes left the
/// faces of comic and common figures. From the neck.
fn face() -> Vec<[f32; 2]> {
    let mut p = vec![
        [-0.05, -0.04],
        [0.05, -0.04],
        [0.06, 0.04],
        [0.11, 0.1],
        [0.14, 0.18],
        [0.19, 0.22],
    ];
    p.extend([[0.14, 0.26], [0.14, 0.32]]);
    p.extend(ellipse([0.02, 0.28], [0.13, 0.13], 8, 0.3, PI * 0.95));
    p.extend([
        [-0.13, 0.3],
        [-0.26, 0.36],
        [-0.22, 0.25],
        [-0.12, 0.21],
        [-0.09, 0.12],
        [-0.06, 0.04],
    ]);
    p
}

/// A common face's features, painted dark on the solid hide: the brow, a long eye, the mouth's line.
fn painted() -> Vec<[f32; 2]> {
    vec![
        [0.035, 0.29],
        [0.125, 0.295],
        BREAK,
        [0.05, 0.235],
        [0.085, 0.25],
        [0.12, 0.236],
        BREAK,
        [0.085, 0.085],
        [0.115, 0.09],
    ]
}

/// A hollow face, as the troupes cut the faces of their heroes: the face itself cut away, so the lamp's
/// light comes straight through, leaving only fine lines of hide for the profile (forehead, nose, lips,
/// chin), the brow and the long eye. The room's own paddlers are cut so. Strokes, from the neck.
fn hollow() -> Vec<[f32; 2]> {
    vec![
        [-0.08, 0.1],
        [-0.06, 0.02],
        [0.0, -0.03],
        [0.07, 0.01],
        [0.1, 0.055],
        [0.085, 0.082],
        [0.112, 0.105],
        [0.122, 0.148],
        [0.185, 0.198],
        [0.137, 0.252],
        [0.14, 0.3],
        [0.125, 0.36],
        BREAK,
        [0.03, 0.288],
        [0.13, 0.296],
        BREAK,
        [0.045, 0.232],
        [0.085, 0.252],
        [0.128, 0.234],
        [0.085, 0.222],
        [0.045, 0.232],
        BREAK,
        [0.0, 0.17],
        [0.03, 0.19],
    ]
}

/// The hollow face's headscarf: the crown and back of the head, and its knot, solid and dyed.
fn scarf() -> Vec<[f32; 2]> {
    let mut p = vec![[0.15, 0.33]];
    p.extend(ellipse([0.0, 0.27], [0.15, 0.135], 9, 0.3, PI * 1.02));
    p.extend([
        [-0.14, 0.3],
        [-0.27, 0.38],
        [-0.23, 0.26],
        [-0.13, 0.22],
        [-0.1, 0.13],
        [-0.07, 0.13],
        [-0.06, 0.25],
        [0.02, 0.34],
    ]);
    p
}

/// An arm's part, its joint end cut as a wheel with spokes: the troupes cut joints so, so that where two
/// pieces overlap the light still passes and no dark spot falls on the screen.
fn limb(len: f32, w: f32) -> Vec<[f32; 2]> {
    let mut p = capsule(len, w);
    for k in 0..4 {
        let a = k as f32 * PI / 2.0 + PI / 4.0;
        let (r0, r1, half) = (0.3 * w, 0.78 * w, 0.42);
        let hole = vec![
            [r0 * a.cos(), r0 * a.sin()],
            [r1 * (a - half).cos(), r1 * (a - half).sin()],
            [r1 * (a + half).cos(), r1 * (a + half).sin()],
        ];
        p = with_hole(&p, &hole);
    }
    p
}

/// Where the head sits on the body (m from the hip).
pub const NECK: [f32; 2] = [0.0, 0.62];

fn paddle() -> Vec<[f32; 2]> {
    // from the blade's tip (0, 0) up the shaft (+y), the T-grip at the top
    let mut p = vec![
        [0.0, -0.02],
        [0.1, 0.06],
        [0.1, 0.42],
        [0.025, 0.5],
        [0.022, PADDLE - 0.04],
    ];
    p.extend([
        [0.08, PADDLE - 0.03],
        [0.08, PADDLE + 0.02],
        [-0.08, PADDLE + 0.02],
        [-0.08, PADDLE - 0.03],
    ]);
    p.extend([
        [-0.022, PADDLE - 0.04],
        [-0.022, 0.5],
        [-0.1, 0.42],
        [-0.1, 0.06],
    ]);
    p
}

fn drum() -> Vec<[f32; 2]> {
    // a barrel drum on its stand, seen from the side: the heads left and right
    let mut p = Vec::new();
    for k in 0..=10 {
        let t = k as f32 / 10.0;
        p.push([-0.3 + 0.6 * t, 0.62 + 0.06 * (PI * t).sin()]);
    }
    for k in 0..=10 {
        let t = k as f32 / 10.0;
        p.push([0.3 - 0.6 * t, 0.18 - 0.06 * (PI * t).sin()]);
    }
    p.extend([[-0.22, 0.12], [-0.28, 0.0], [-0.22, 0.0], [-0.14, 0.12]]);
    p.extend([[0.14, 0.12], [0.22, 0.0], [0.28, 0.0], [0.22, 0.12]]);
    // (closing back up the left head)
    p.push([-0.3, 0.2]);
    p
}

/// A shape turned to face the other way (the drummer faces the crew, toward the stern).
fn mirror(mut p: Vec<[f32; 2]>) -> Vec<[f32; 2]> {
    for v in &mut p {
        v[0] = -v[0];
    }
    p.reverse();
    p
}

fn steerer() -> Vec<[f32; 2]> {
    // standing at the stern, facing the bow, a little bent to the oar
    vec![
        [-0.14, 0.0],
        [0.14, 0.0],
        [0.12, 0.5],
        [0.2, 0.9],
        [0.16, 1.2],
        [0.24, 1.3],
        [0.2, 1.36],
        [0.24, 1.44],
        [0.16, 1.58],
        [0.02, 1.6],
        [-0.12, 1.52],
        [-0.12, 1.36],
        [-0.04, 1.26],
        [-0.12, 1.12],
        [-0.16, 0.6],
    ]
}

fn flag() -> Vec<[f32; 2]> {
    let mut p = vec![[0.0, 0.0], [0.035, 0.0], [0.035, 1.2]];
    // the pennant, swallow-tailed
    p.extend([
        [0.75, 1.32],
        [0.55, 1.42],
        [0.85, 1.55],
        [0.035, 1.62],
        [0.035, 1.7],
        [0.0, 1.7],
    ]);
    p
}

/// A strip of water along the whole course, `depth` deep: its crests are the shader's (`hide.wgsl`).
fn water(depth: f32) -> Vec<[f32; 2]> {
    vec![
        [WATER_FROM, -depth],
        [WATER_TO, -depth],
        [WATER_TO, 0.3],
        [WATER_FROM, 0.3],
    ]
}

fn hill() -> Vec<[f32; 2]> {
    let mut p = vec![[-6.0, 0.0]];
    for k in 0..=20 {
        let t = k as f32 / 20.0;
        let x = -6.0 + 12.0 * t;
        let y = 2.2 * (PI * t).sin().powf(1.4) + 0.35 * (TAU * 2.5 * t).sin() * (PI * t).sin();
        p.push([x, y.max(0.0)]);
    }
    p.push([6.0, 0.0]);
    p
}

fn willow() -> Vec<[f32; 2]> {
    // a leaning trunk and its branches (the strands hang from them: `strand`)
    vec![
        [-0.12, 0.0],
        [0.16, 0.0],
        [0.14, 0.9],
        [0.55, 1.7],
        [1.2, 2.0],
        [0.6, 1.85],
        [0.3, 1.6],
        [0.2, 2.3],
        [0.05, 2.35],
        [0.06, 1.55],
        [-0.5, 2.0],
        [-1.1, 2.05],
        [-0.45, 1.85],
        [-0.04, 1.2],
    ]
}

/// Where a willow's strands hang from (m from its foot): along the underside of its crown.
pub const STRANDS: [[f32; 2]; 18] = [
    [-1.20, 1.72],
    [-1.06, 1.83],
    [-0.92, 1.78],
    [-0.78, 1.92],
    [-0.64, 1.93],
    [-0.49, 1.90],
    [-0.35, 2.03],
    [-0.21, 1.97],
    [-0.07, 1.97],
    [0.07, 2.06],
    [0.21, 1.94],
    [0.35, 1.99],
    [0.49, 1.99],
    [0.64, 1.86],
    [0.78, 1.93],
    [0.92, 1.84],
    [1.06, 1.74],
    [1.20, 1.78],
];

/// A cloud as the sets cut them: three lobes on a flat foot, a curl cut through the middle one.
fn cloud() -> Vec<[f32; 2]> {
    let mut p = vec![[1.7, 0.0], [-1.7, 0.0]];
    p.extend(ellipse([-1.1, 0.25], [0.6, 0.42], 8, PI, 0.25 * PI));
    p.extend(ellipse([0.0, 0.4], [0.75, 0.55], 10, 0.9 * PI, 0.1 * PI));
    p.extend(ellipse([1.1, 0.25], [0.6, 0.42], 8, 0.75 * PI, 0.0));
    with_hole(&p, &ellipse([0.05, 0.5], [0.2, 0.15], 8, 0.0, TAU))
}

/// A willow's crown: a soft, lumpy mass of leaf the strands fall from (m from the willow's foot).
fn crown() -> Vec<[f32; 2]> {
    (0..28)
        .map(|k| {
            let a = k as f32 / 28.0 * TAU;
            let lump = 1.0 + 0.1 * (a * 5.0).sin() + 0.06 * (a * 9.0 + 1.0).sin();
            [0.05 + 1.35 * lump * a.cos(), 2.15 + 0.5 * lump * a.sin()]
        })
        .collect()
}

fn temple() -> Vec<[f32; 2]> {
    // a hall on a terrace: the roof's eaves sweep up at the corners
    let outer = vec![
        [-1.9, 0.0],
        [1.9, 0.0],
        [1.9, 0.3],
        [1.4, 0.3],
        [1.4, 1.2],
        [2.0, 1.25],
        [2.25, 1.55],
        [1.6, 1.5],
        [1.2, 1.95],
        [1.4, 2.0],
        [0.0, 2.25],
        [-1.4, 2.0],
        [-1.2, 1.95],
        [-1.6, 1.5],
        [-2.25, 1.55],
        [-2.0, 1.25],
        [-1.4, 1.2],
        [-1.4, 0.3],
        [-1.9, 0.3],
    ];
    let door = vec![[-0.35, 0.3], [0.35, 0.3], [0.35, 0.95], [-0.35, 0.95]];
    with_hole(&outer, &door)
}

/// A panel of people on the bank, `CROWD_TILE` wide: shoulders and heads, straw hats, topknots, an arm
/// raised.
fn crowd(tall: f32, seed: u32, deep: f32) -> Vec<[f32; 2]> {
    let w = CROWD_TILE;
    // the tile runs a hair past its width each side, so neighbouring tiles never show a seam of light
    let mut p = vec![[w + 0.03, -deep], [-0.03, -deep], [-0.03, tall * 0.3]];
    let mut r = seed;
    let mut next = || {
        r = r.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (r >> 8) as f32 / 16_777_216.0
    };
    let mut x = 0.0;
    while x < w - 0.4 {
        let h = tall * (0.78 + 0.28 * next());
        let hr = 0.1 * tall / 0.7;
        let kind = next();
        let sh = h * 0.6;
        // a shoulder
        p.push([x, sh * 0.82]);
        p.push([x + 0.06, sh]);
        let c = x + 0.16;
        if kind < 0.3 {
            // a straw hat, wide and pointed
            p.extend([
                [c - 0.07, sh + 0.1],
                [c - 0.26, sh + 0.16],
                [c, sh + 0.38],
                [c + 0.26, sh + 0.16],
                [c + 0.07, sh + 0.1],
            ]);
        } else {
            p.push([c - hr * 0.6, sh + 0.04]);
            p.extend(ellipse(
                [c, sh + 0.04 + hr],
                [hr, hr * 1.12],
                7,
                PI * 1.2,
                -PI * 0.2,
            ));
            if kind > 0.75 {
                // a topknot
                p.extend([
                    [c - 0.03, sh + 0.04 + 2.1 * hr],
                    [c, sh + 0.1 + 2.5 * hr],
                    [c + 0.03, sh + 0.04 + 2.1 * hr],
                ]);
                p.extend(ellipse(
                    [c, sh + 0.04 + hr],
                    [hr, hr * 1.12],
                    3,
                    PI * 0.45,
                    -PI * 0.2,
                ));
            }
            p.push([c + hr * 0.6, sh + 0.04]);
        }
        if (0.5..0.62).contains(&kind) {
            // an arm raised, waving
            p.extend([
                [c + 0.12, sh],
                [c + 0.22, sh + 0.45],
                [c + 0.28, sh + 0.47],
                [c + 0.21, sh - 0.02],
            ]);
        }
        p.push([x + 0.3, sh]);
        x += 0.3 + 0.08 * next();
        p.push([x, sh * 0.8]);
    }
    p.push([w + 0.03, tall * 0.3]);
    p
}

/// The ground a crowd's tiles stand in, from their shoulders down (`crowd`'s `tall` and `deep`), long
/// enough for any screen: laid whole, so the tiles' joins and their bobbing are hidden in it.
fn slab(tall: f32, deep: f32) -> Vec<[f32; 2]> {
    vec![
        [-1000.0, -deep - 0.05],
        [1000.0, -deep - 0.05],
        [1000.0, tall * 0.4],
        [-1000.0, tall * 0.4],
    ]
}

fn banner() -> Vec<[f32; 2]> {
    let mut p = vec![[0.0, 0.0]];
    for k in 0..=8 {
        let x = 2.4 * k as f32 / 8.0;
        p.push([x, -0.45 - if k % 2 == 1 { 0.12 } else { 0.0 }]);
    }
    p.extend([[2.4, 0.0]]);
    p
}

impl Cuts {
    pub fn cut(s: &mut Shapes) -> Cuts {
        let near = s.add(&crowd(0.9, 7, 0.2));
        Cuts {
            hull: s.add(&hull()),
            head: s.add(&head()),
            mane: s.add(&mane()),
            parasol: s.add(&parasol()),
            tail: s.add(&tail()),
            torso: s.add(&torso()),
            face: s.add(&face()),
            painted: s.strokes(&painted()),
            hollow: s.strokes(&hollow()),
            scarf: s.add(&scarf()),
            upper: s.add(&limb(UPPER, 0.065)),
            fore: s.add(&limb(FORE, 0.055)),
            paddle: s.add(&paddle()),
            drum: s.add(&drum()),
            drummer: s.add(&mirror(torso())),
            drummer_face: s.add(&mirror(face())),
            drummer_painted: s.strokes(
                &painted()
                    .iter()
                    .map(|p| if p[0] > 1e5 { *p } else { [-p[0], p[1]] })
                    .collect::<Vec<_>>(),
            ),
            stick: s.add(&capsule(0.4, 0.025)),
            steerer: s.add(&steerer()),
            sweep: s.add(&capsule(2.6, 0.04)),
            flag: s.add(&flag()),
            wave: s.add(&water(0.55)),
            hill: s.add(&hill()),
            willow: s.add(&willow()),
            crown: s.add(&crown()),
            cloud: s.add(&cloud()),
            strand: s.add(&strand()),
            temple: s.add(&temple()),
            crowd: s.add(&crowd(0.7, 3, 0.2)),
            near_crowd: near,
            far_slab: s.add(&slab(0.7, 0.2)),
            near_slab: s.add(&slab(0.9, 0.2)),
            pole: s.add(&capsule(2.2, 0.03)),
            banner: s.add(&banner()),
            coin: s.add(&ellipse([0.0, 0.0], [0.5, 0.5], 16, 0.0, TAU)),
            lamp_glass: s.add(&[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]),
        }
    }
}

/// The two-part arm reaching from the shoulder `s` to the hand `h` (m), the elbow bent down and out:
/// the upper arm's and forearm's angles (radians).
pub fn reach(s: [f32; 2], h: [f32; 2], bend: f32) -> (f32, f32) {
    let (dx, dy) = (h[0] - s[0], h[1] - s[1]);
    let d = (dx * dx + dy * dy).sqrt().clamp(0.02, UPPER + FORE - 0.001);
    let base = dy.atan2(dx);
    // the law of cosines for the angle at the shoulder
    let c = ((UPPER * UPPER + d * d - FORE * FORE) / (2.0 * UPPER * d)).clamp(-1.0, 1.0);
    let a = base - bend * c.acos();
    let e = [s[0] + UPPER * a.cos(), s[1] + UPPER * a.sin()];
    let f = (h[1] - e[1]).atan2(h[0] - e[0]);
    (a, f)
}
