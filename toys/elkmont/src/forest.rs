//! The woods at Elkmont by night, seen from the trail at eye height: the canopy overhead with the sky
//! in its gaps, the trunks of tulip poplars and hemlocks going back into the dark, rhododendron low
//! among them, the leaf litter underfoot. The far woods fade into the night's haze. Drawn, not
//! measured: the place is real, its trees are made up after it.

use crate::swarm::rand;

/// The watcher's eye above the ground (m).
pub const EYE: f32 = 1.6;

/// One trunk: where it stands (x, z), its radius (m) and its lean (m of x per m of height).
#[derive(Clone, Copy)]
pub struct Trunk {
    pub x: f32,
    pub z: f32,
    pub r: f32,
    pub lean: f32,
}

/// One clump of rhododendron or fern: its centre (x, y, z), its size (m), its shade.
#[derive(Clone, Copy)]
pub struct Leaf {
    pub at: [f32; 3],
    pub size: f32,
    pub shade: f32,
}

/// One fern by the trail: where it grows (x, z), its fronds' length (m), its turn.
#[derive(Clone, Copy)]
pub struct Fern {
    pub x: f32,
    pub z: f32,
    pub size: f32,
    pub turn: f32,
}

pub struct Forest {
    pub trunks: Vec<Trunk>,
    pub leaves: Vec<Leaf>,
    pub ferns: Vec<Fern>,
}

impl Forest {
    pub fn new(seed: u64) -> Forest {
        let mut s = seed | 1;
        let mut trunks = Vec::new();
        // the trail runs straight away from the watcher: no trunk stands on it
        let place = |s: &mut u64, z0: f32, z1: f32, r0: f32, r1: f32| -> Option<Trunk> {
            let z = z0 + (z1 - z0) * rand(s) as f32;
            let half = z * 0.75 + 3.0;
            let x = (rand(s) as f32 * 2.0 - 1.0) * half;
            if x.abs() < 1.1 + z * 0.02 {
                return None;
            }
            Some(Trunk {
                x,
                z,
                r: r0 + (r1 - r0) * (rand(s) as f32).powi(2),
                lean: (rand(s) as f32 - 0.5) * 0.04,
            })
        };
        // two near trunks framing the view
        trunks.push(Trunk {
            x: -1.9,
            z: 2.6,
            r: 0.38,
            lean: 0.01,
        });
        trunks.push(Trunk {
            x: 2.6,
            z: 4.2,
            r: 0.3,
            lean: -0.012,
        });
        while trunks.len() < 56 {
            if let Some(t) = place(&mut s, 4.0, 80.0, 0.12, 0.55) {
                trunks.push(t);
            }
        }
        let mut leaves = Vec::new();
        while leaves.len() < 260 {
            let z = 4.0 + 55.0 * (rand(&mut s) as f32).powf(1.3);
            let half = z * 0.75 + 3.0;
            let x = (rand(&mut s) as f32 * 2.0 - 1.0) * half;
            if x.abs() < 0.9 + z * 0.01 {
                continue;
            }
            let size = 0.3 + 0.6 * rand(&mut s) as f32;
            leaves.push(Leaf {
                at: [x, size * 0.5 * rand(&mut s) as f32 + 0.1, z],
                size,
                shade: rand(&mut s) as f32,
            });
        }
        // ferns and Christmas ferns along the trail's edges, near the watcher's feet
        let mut ferns = Vec::new();
        while ferns.len() < 70 {
            let z = 1.2 + 9.0 * (rand(&mut s) as f32).powf(1.4);
            let side = if rand(&mut s) < 0.5 { -1.0 } else { 1.0 };
            let x = side * (0.55 + z * 0.02 + 2.5 * rand(&mut s) as f32);
            ferns.push(Fern {
                x,
                z,
                size: 0.35 + 0.35 * rand(&mut s) as f32,
                turn: rand(&mut s) as f32 * std::f32::consts::TAU,
            });
        }
        Forest {
            trunks,
            leaves,
            ferns,
        }
    }
}
