//! The reef flat at Heron Island: a row of Acropora colonies (tables, staghorn, corymbs, fingers), each one
//! colony of many polyps. Some days before, the polyps' eggs and sperm are packed into bundles; in the half
//! hour before spawning the bundles show in the polyps' mouths ("setting"), and then every polyp lets its
//! bundle go. A colony is the reef's own, keeping the reef's time, or a reader's (a seat), letting go when its
//! reader lets go.
//!
//! Geometry is in reef units, `width / 390` points each, from the colony's foot (y up is negative).

use crate::rng::Rng;

/// Reef units across the screen.
pub const UNITS: f32 = 390.0;
/// How much bigger than a reef unit the front row is drawn.
pub const SCALE: f32 = 2.5;
/// The colonies in the front row, left to right (x as a fraction of the width).
pub const XS: [f32; 7] = [0.07, 0.22, 0.36, 0.5, 0.64, 0.79, 0.94];
/// The back row, further off and smaller, standing on the far reef.
pub const XB: [f32; 8] = [0.03, 0.15, 0.29, 0.43, 0.57, 0.71, 0.85, 0.98];
/// Every colony: the front row, then the back.
pub const COLONIES: usize = XS.len() + XB.len();
/// Which colony each seat keeps: the first reader the middle table, then its neighbours left and right
/// (near enough that their slicks meet), then the staghorn further left.
pub const SEATS: [usize; 4] = [3, 2, 4, 1];
/// Bundles a colony lets go when fully set.
pub const BUNDLES: f32 = 64.0;
/// Seconds a colony takes to let all its bundles go.
pub const EMIT_S: f32 = 1.6;
/// Seconds of setting before the reef's own colonies spawn, and how long a held finger takes to set fully.
pub const SET_S: f32 = 4.0;
pub const HOLD_S: f32 = 1.8;

/// The far reef's top (a fraction of the height) at `x`: the line the back row stands on (water.wgsl
/// `back_reef`, whose coral heads rise over it).
pub fn back_bed(x: f32) -> f32 {
    0.785 + 0.016 * (x * 5.3 + 1.1).sin() + 0.009 * (x * 13.7 + 0.3).sin()
}

/// The sea bed's height (a fraction of the screen's height, from the top) at `x` (a fraction of the width).
/// The water's shader draws the same line (water.wgsl `bed`).
pub fn bed(x: f32) -> f32 {
    0.9 + 0.012 * (x * 7.1 + 0.6).sin() + 0.009 * (x * 17.3 + 2.0).sin()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Table,
    Staghorn,
    Corymb,
    Fingers,
}

#[derive(Clone, Copy, Debug)]
pub struct Seg {
    pub a: [f32; 2],
    pub b: [f32; 2],
    pub r: f32,
}

pub struct Colony {
    pub x: f32,
    /// in the back row (smaller, paler in the water between)
    pub back: bool,
    /// its reef units' size on screen (1 in front)
    pub scale: f32,
    pub kind: Kind,
    pub segs: Vec<Seg>,
    pub polyps: Vec<[f32; 2]>,
    /// The bundles' own colour (Acropora's are pink, salmon, red or cream).
    pub hue: [f32; 3],
    /// When the reef's colony spawns tonight (seconds after sunset).
    pub due: f32,
    /// How set it is (bundles in the mouths, 0..1), and whether it has spawned tonight.
    pub set: f32,
    pub spawned: bool,
    /// Bundles still to let go, and the seconds of letting go left.
    pub to_emit: f32,
    pub emitting: f32,
    /// The reader's seat that keeps it, if any; whether that reader is holding.
    pub seat: Option<u8>,
    pub holding: bool,
    /// A glow when a reader takes it or lets go (fades).
    pub glow: f32,
    /// The seat that kept it last, and how much of its light is left since that reader went (1..0).
    pub was: Option<u8>,
    pub leaving: f32,
    /// How late its letting go was heard (seconds): the bundles it should have let go already come at
    /// once, as far up as they would be.
    pub behind: f32,
}

impl Colony {
    /// The foot's place on screen, in points.
    pub fn foot(&self, size: [f32; 2]) -> [f32; 2] {
        let y = if self.back {
            back_bed(self.x)
        } else {
            bed(self.x)
        };
        [self.x * size[0], y * size[1] + 2.0]
    }

    /// Points (or pixels) a reef unit of this colony, on a screen `width` across.
    pub fn unit(&self, width: f32) -> f32 {
        width / UNITS * SCALE * self.scale
    }

    /// The highest point of the colony (reef units above the foot, negative).
    pub fn top(&self) -> f32 {
        self.polyps.iter().map(|p| p[1]).fold(0.0f32, f32::min)
    }

    /// Starts letting go of `amount` (0..1) of its bundles.
    pub fn spawn(&mut self, amount: f32) {
        if self.spawned {
            return;
        }
        self.spawned = true;
        let most = if self.back { BUNDLES * 0.5 } else { BUNDLES };
        self.to_emit = (amount.clamp(0.0, 1.0) * most).round();
        self.emitting = EMIT_S;
        self.glow = 1.0;
    }
}

fn kinds(i: usize) -> Kind {
    [
        Kind::Corymb,
        Kind::Staghorn,
        Kind::Fingers,
        Kind::Table,
        Kind::Corymb,
        Kind::Table,
        Kind::Staghorn,
    ][i % 7]
}

pub const HUES: [[f32; 3]; 7] = [
    [1.0, 0.55, 0.62],
    [1.0, 0.62, 0.45],
    [0.98, 0.42, 0.50],
    [1.0, 0.50, 0.66],
    [1.0, 0.70, 0.55],
    [0.95, 0.45, 0.60],
    [1.0, 0.60, 0.70],
];

/// A table: a short stalk, a broad plate, and a crowd of short branchlets standing up on it.
fn table(r: &mut Rng, s: f32, segs: &mut Vec<Seg>, polyps: &mut Vec<[f32; 2]>) {
    let h = 15.0 * s;
    segs.push(Seg {
        a: [0.0, 0.0],
        b: [1.5 * s, -h],
        r: 3.2 * s,
    });
    let w = 22.0 * s;
    let tilt = r.range(-0.08, 0.08);
    let plate = |x: f32| -h - 1.5 * s + x * tilt - 3.0 * s * (1.0 - (x / w) * (x / w));
    segs.push(Seg {
        a: [-w, plate(-w)],
        b: [w, plate(w)],
        r: 2.6 * s,
    });
    segs.push(Seg {
        a: [-w * 0.6, plate(-w * 0.6) + 2.0 * s],
        b: [w * 0.6, plate(w * 0.6) + 2.0 * s],
        r: 2.4 * s,
    });
    let n = (16.0 * s) as usize + 8;
    for i in 0..n {
        let x = -w + 2.0 * w * (i as f32 + r.range(0.2, 0.8)) / n as f32;
        let y = plate(x) - 1.5 * s;
        let len = r.range(3.0, 6.5) * s;
        let lean = r.range(-1.2, 1.2) * s;
        segs.push(Seg {
            a: [x, y],
            b: [x + lean, y - len],
            r: 1.15 * s,
        });
        polyps.push([x + lean, y - len - 0.6 * s]);
        polyps.push([x + lean * 0.5, y - len * 0.5]);
    }
}

/// Staghorn: branches forking from a trunk, thinner at each fork.
#[allow(clippy::too_many_arguments)] // (a recursion's state: where, which way, how long, how thick, how deep)
fn branch(
    r: &mut Rng,
    a: [f32; 2],
    ang: f32,
    len: f32,
    rad: f32,
    depth: u32,
    segs: &mut Vec<Seg>,
    polyps: &mut Vec<[f32; 2]>,
) {
    let b = [a[0] + ang.sin() * len, a[1] - ang.cos() * len];
    segs.push(Seg { a, b, r: rad });
    if depth == 0 {
        polyps.push([b[0], b[1] - rad]);
        return;
    }
    polyps.push([(a[0] + b[0]) * 0.5 + rad, (a[1] + b[1]) * 0.5]);
    let kids = if depth > 2 { 2 } else { 2 + r.below(2) };
    for k in 0..kids {
        let spread = 0.42 + r.range(0.0, 0.3);
        let turn = if kids == 2 {
            [-spread, spread][k]
        } else {
            [-spread, 0.05, spread][k.min(2)]
        };
        let shorter = len * r.range(0.7, 0.86);
        branch(
            r,
            b,
            ang * 0.6 + turn,
            shorter,
            rad * 0.78,
            depth - 1,
            segs,
            polyps,
        );
    }
}

/// A corymb: many short stout branches from one foot, their tips at one height, a cushion.
fn corymb(r: &mut Rng, s: f32, segs: &mut Vec<Seg>, polyps: &mut Vec<[f32; 2]>) {
    let n = 17;
    for i in 0..n {
        let u = (i as f32 + 0.5) / n as f32 * 2.0 - 1.0;
        let ang = u * 1.15;
        let len = (16.0 - 4.0 * u * u) * s * r.range(0.9, 1.1);
        let a = [u * 3.0 * s, 0.0];
        let b = [a[0] + ang.sin() * len, -ang.cos() * len];
        segs.push(Seg { a, b, r: 2.0 * s });
        for t in [-0.35f32, 0.35] {
            let c = [
                b[0] + (ang + t).sin() * 4.5 * s,
                b[1] - (ang + t).cos() * 4.5 * s,
            ];
            segs.push(Seg {
                a: b,
                b: c,
                r: 1.4 * s,
            });
            polyps.push([c[0], c[1] - 0.8 * s]);
        }
        polyps.push([(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5]);
    }
}

/// Fingers: thick upright stubs on a low base.
fn fingers(r: &mut Rng, s: f32, segs: &mut Vec<Seg>, polyps: &mut Vec<[f32; 2]>) {
    segs.push(Seg {
        a: [-14.0 * s, -2.0 * s],
        b: [14.0 * s, -2.0 * s],
        r: 3.0 * s,
    });
    let n = 9;
    for i in 0..n {
        let x = -13.0 * s + 26.0 * s * i as f32 / (n - 1) as f32 + r.range(-1.0, 1.0) * s;
        let len = (14.0 - (x / s / 3.4).powi(2) * 0.35).max(6.0) * s * r.range(0.85, 1.15);
        let lean = x * 0.18;
        segs.push(Seg {
            a: [x, -2.0 * s],
            b: [x + lean, -2.0 * s - len],
            r: 2.6 * s,
        });
        polyps.push([x + lean, -2.0 * s - len - 2.2 * s]);
        polyps.push([x + lean * 0.6 + 2.4 * s, -2.0 * s - len * 0.6]);
        polyps.push([x + lean * 0.3 - 2.4 * s, -2.0 * s - len * 0.3]);
    }
}

/// The front row of colonies, the same for every phone (the reef does not change from night to night).
pub fn grow() -> Vec<Colony> {
    let mut r = Rng::new(0x4E20_15A7);
    XS.iter()
        .chain(XB.iter())
        .enumerate()
        .map(|(i, &x)| {
            let back = i >= XS.len();
            let kind = kinds(if back { i * 3 + 1 } else { i });
            let s = r.range(0.9, 1.15)
                * if i == 3 { 1.12 } else { 1.0 }
                * if back { 0.75 } else { 1.0 };
            let mut segs = Vec::new();
            let mut polyps = Vec::new();
            match kind {
                Kind::Table => table(&mut r, s, &mut segs, &mut polyps),
                Kind::Staghorn => {
                    let lean = r.range(-0.15, 0.15);
                    branch(
                        &mut r,
                        [0.0, 0.0],
                        lean,
                        15.0 * s,
                        3.0 * s,
                        4,
                        &mut segs,
                        &mut polyps,
                    )
                }
                Kind::Corymb => corymb(&mut r, s, &mut segs, &mut polyps),
                Kind::Fingers => fingers(&mut r, s, &mut segs, &mut polyps),
            }
            Colony {
                x,
                back,
                scale: if back { 0.55 } else { 1.0 },
                kind,
                segs,
                polyps,
                hue: HUES[i % HUES.len()],
                due: 0.0,
                set: 0.0,
                spawned: false,
                to_emit: 0.0,
                emitting: 0.0,
                seat: None,
                holding: false,
                glow: 0.0,
                was: None,
                leaving: 0.0,
                behind: 0.0,
            }
        })
        .collect()
}

/// Tonight's times for the reef's own colonies: together around the night's hour (each within about a
/// minute or two of the others), or, without `together`, scattered through the night; without `dark`,
/// at sunset, while the fish can still see.
pub fn times(
    colonies: &mut [Colony],
    seed: u32,
    spawn_at: f32,
    together: bool,
    dark: bool,
    latest: f32,
) {
    let mut r = Rng::new(seed as u64 ^ 0x5EED_C0A1);
    for c in colonies.iter_mut() {
        let at = if dark { spawn_at } else { 1.2 + SET_S * 0.25 };
        c.due = if together {
            at + r.normal() * 0.8
        } else {
            r.range(at.min(4.0), latest)
        }
        .max(0.5);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_colony_has_polyps_above_its_foot() {
        let reef = grow();
        assert_eq!(reef.len(), COLONIES);
        for c in &reef {
            assert!(c.polyps.len() > 20, "{:?} {}", c.kind, c.polyps.len());
            assert!(c.top() < -9.0, "{:?}", c.kind);
            assert!(c
                .segs
                .iter()
                .all(|s| s.a.iter().chain(&s.b).all(|v| v.is_finite())));
        }
    }

    #[test]
    fn together_means_within_minutes() {
        let mut reef = grow();
        times(&mut reef, 7, 12.0, true, true, 40.0);
        let lo = reef.iter().map(|c| c.due).fold(f32::MAX, f32::min);
        let hi = reef.iter().map(|c| c.due).fold(0.0, f32::max);
        assert!(hi - lo < 6.0 && lo > 7.0, "{lo} {hi}");
    }
}
