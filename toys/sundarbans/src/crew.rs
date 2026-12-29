//! The boat, its crew and the combs, as a patua paints a story's people: large, flat and in profile, each
//! with the pat's one big almond eye, outlined in soot and filled with a few pigments, the creeks' map
//! only their ground. The crew act out the go: they row; the bow man stands with a smoking torch of leaves
//! held up to the comb while the bees leave it; he holds the cut comb up over his head going home; on the
//! ebb the steersman points back down the creek to the river; on the mud they sit with their heads down.

use crate::figures::{
    figure, Brush, Place, CHALK, CLAY, GREY, INDIGO, INK, SKIN, TURMERIC, VERMILION, WOOD,
};
use crate::go::{Go, Hive, Phase};
use toy_kit::paint::Painter;

/// A point in the boat's own units.
type P = [f32; 2];

/// How a crewman stands.
#[derive(Clone, Copy, PartialEq)]
enum Pose {
    /// pulling an oar, at this point of the stroke (-1..1) and this hard (0..1)
    Row(f32, f32),
    /// standing with the torch held up toward this local point
    Torch([f32; 2]),
    /// the cut comb held up over his head
    Comb,
    /// sat on the mud, head down
    Sit,
    /// steering, his free arm pointing this way (local, unit) if it points
    Steer(Option<[f32; 2]>),
}

/// The boat's frame: its middle on the screen, its unit, which way it faces, how far it lists.
struct Frame {
    at: [f32; 2],
    s: f32,
    dir: f32,
    list: f32,
}

impl Frame {
    fn q(&self, x: f32, y: f32) -> [f32; 2] {
        let (sn, cs) = self.list.sin_cos();
        let x = x * self.s * self.dir;
        let y = y * self.s;
        [
            self.at[0] + x * cs - y * sn * self.dir,
            self.at[1] + x * sn * self.dir + y * cs,
        ]
    }
    /// A screen direction in the boat's own (x forward), unit.
    fn local(&self, d: [f32; 2]) -> [f32; 2] {
        let l = d[0].hypot(d[1]).max(1e-3);
        [d[0] / l * self.dir, d[1] / l]
    }
}

/// The boat's unit: cells a unit.
pub const UNIT: f32 = 3.2;

/// The boat, its crew, the honey aboard; and the torch's tip (px) while it smokes a comb.
pub fn boat(p: &mut Painter, pl: &Place, go: &Go, t: f32) -> Option<[f32; 2]> {
    let b = go.boat;
    let f = Frame {
        at: pl.px(b.p),
        s: pl.s * UNIT,
        dir: if b.heading.cos() < -0.15 { -1.0 } else { 1.0 },
        list: b.list * 0.42,
    };
    let oar = (b.oar * std::f32::consts::TAU).sin();
    let smoking = go
        .hives
        .iter()
        .filter(|h| !h.taken && h.smoke > 0.05)
        .max_by(|a, b| a.smoke.total_cmp(&b.smoke));
    let ebbing = go.rate < 0.0 && !go.map.in_river(b.p);
    let stranded = matches!(go.phase, Phase::Stranded { afloat: None, .. });
    let home = matches!(go.phase, Phase::Home { .. });
    let bow = if stranded {
        Pose::Sit
    } else if home {
        Pose::Comb
    } else if let Some(h) = smoking {
        let d = f.local([h.p[0] - b.p[0], h.p[1] - b.p[1]]);
        Pose::Torch(d)
    } else {
        Pose::Row(oar, b.pull)
    };
    let mid = if stranded {
        Pose::Sit
    } else {
        Pose::Row((oar + 0.6).sin(), b.pull)
    };
    let stern = if stranded {
        Pose::Sit
    } else if ebbing && !home {
        let d = go.map.up_at(b.p);
        Pose::Steer(Some(f.local([-d[0], -d[1]])))
    } else {
        Pose::Steer(None)
    };
    hull_back(p, &f, go, stranded);
    let crew = [(0.95, bow), (0.05, mid), (-1.25, stern)];
    let mut tip = None;
    for (x, pose) in crew {
        if let Some(q) = man(p, &f, x, pose, t) {
            tip = Some(q);
        }
    }
    hull_front(p, &f, go.combs);
    if b.pull > 0.2 && b.list < 0.1 {
        let k = (t * 2.0).fract();
        p.ring(
            f.q(2.3, 0.45),
            f.s * (0.15 + 0.5 * k),
            f.s * 0.04,
            0.7,
            [CHALK[0], CHALK[1], CHALK[2], 1.0 - k],
        );
    }
    tip
}

/// The hull's upper line (the gunwale) and its keel, both curving up into the high ends (local units).
fn gunwale(x: f32) -> f32 {
    let u = x / 2.0;
    0.0 - 0.75 * u.powi(4)
}
fn keel(x: f32) -> f32 {
    let u = x / 2.0;
    0.5 - 0.45 * u * u - 0.2 * u.powi(6)
}

/// The shelter of golpata thatch, behind the crew.
fn hull_back(p: &mut Painter, f: &Frame, go: &Go, stranded: bool) {
    let s = f.s;
    figure(p, s * 0.45, |p, b| {
        b.line(p, f.q(-0.75, -0.25), f.q(-0.2, -0.25), s * 0.36, CLAY);
    });
    for k in 0..6 {
        let x = -0.85 + k as f32 * 0.14;
        p.line(f.q(x, -0.55), f.q(x + 0.05, 0.05), s * 0.025, 0.6, INK);
    }
    // pots of honey on the shelter's roof, one a comb
    for k in 0..go.combs.min(4) {
        let x = -0.7 + k as f32 * 0.17;
        figure(p, s * 0.4, |p, b| {
            b.disc(p, f.q(x, -0.72), s * 0.1, [0.62, 0.30, 0.16, 1.0]);
        });
    }
    let _ = stranded;
}

/// The hull, over the crew's legs: wood, a painted band of vermilion and turmeric, the eye at the bow.
fn hull_front(p: &mut Painter, f: &Frame, _combs: u32) {
    let s = f.s;
    let n = 12;
    figure(p, s * 0.5, |p, b| {
        for i in 0..n {
            let x0 = -2.0 + 4.0 * i as f32 / n as f32;
            let x1 = -2.0 + 4.0 * (i + 1) as f32 / n as f32;
            let m0 = (gunwale(x0) + keel(x0)) * 0.5;
            let m1 = (gunwale(x1) + keel(x1)) * 0.5;
            let r = ((keel(x0) - gunwale(x0)).max(0.08) * 0.5).max(0.06) * s;
            b.line(p, f.q(x0, m0), f.q(x1, m1), r, WOOD);
        }
    });
    for i in 0..n {
        let x0 = -1.6 + 3.2 * i as f32 / n as f32;
        let x1 = -1.6 + 3.2 * (i + 1) as f32 / n as f32;
        let y = |x: f32| gunwale(x) + 0.12;
        p.line(f.q(x0, y(x0)), f.q(x1, y(x1)), s * 0.05, 0.6, VERMILION);
        p.line(
            f.q(x0, y(x0) + 0.13),
            f.q(x1, y(x1) + 0.13),
            s * 0.035,
            0.6,
            TURMERIC,
        );
    }
    for k in 0..7 {
        let x = -1.2 + k as f32 * 0.4;
        p.disc(f.q(x, gunwale(x) + 0.32), s * 0.035, 0.6, CHALK);
    }
    // the boat's eye at the bow, as the rivers' boats are painted
    let e = f.q(1.55, gunwale(1.55) + 0.16);
    p.disc(e, s * 0.09, 0.6, CHALK);
    p.disc(e, s * 0.045, 0.6, INK);
}

/// One crewman, his hip at `x` along the boat; returns the torch's tip if he holds one.
fn man(p: &mut Painter, f: &Frame, x: f32, pose: Pose, t: f32) -> Option<[f32; 2]> {
    let s = f.s;
    let sitting = pose == Pose::Sit;
    let standing = matches!(pose, Pose::Torch(_) | Pose::Comb);
    let hip_y = if standing {
        -0.4
    } else if sitting {
        0.0
    } else {
        -0.15
    };
    let lean = match pose {
        Pose::Row(o, pull) => -0.22 * o * pull,
        Pose::Sit => 0.18,
        _ => 0.0,
    };
    let tall = if standing { 1.05 } else { 0.85 };
    let hip = [x, hip_y];
    let neck = [x + lean, hip_y - tall];
    let bow_head = if sitting { 0.16 } else { 0.0 };
    let head = [neck[0] + 0.08 + bow_head, neck[1] - 0.26 + bow_head * 0.6];
    let sh = [neck[0], neck[1] + 0.1];
    // the hands and what they hold
    let (hands, held): ([P; 2], Option<(P, P)>) = match pose {
        Pose::Row(o, pull) => {
            let g = [x + 0.38 - 0.3 * o * pull, hip_y - 0.32];
            (
                [g, [g[0] - 0.05, g[1] + 0.04]],
                Some((g, [g[0] - 0.7, 0.95])),
            )
        }
        Pose::Torch(d) => {
            let up = [d[0] * 0.5 + 0.25, d[1].min(-0.4) * 0.8 - 0.3];
            let g = [sh[0] + up[0] * 0.75, sh[1] + up[1] * 0.75];
            (
                [g, [sh[0] + 0.25, sh[1] + 0.3]],
                Some((g, [g[0] + up[0] * 0.8, g[1] + up[1] * 0.8])),
            )
        }
        Pose::Comb => {
            let a = [head[0] - 0.3, head[1] - 0.4];
            let c = [head[0] + 0.3, head[1] - 0.4];
            ([a, c], None)
        }
        Pose::Sit => ([[x + 0.32, hip_y - 0.1], [x + 0.28, hip_y - 0.05]], None),
        Pose::Steer(point) => {
            let g = [x - 0.3, hip_y - 0.45];
            let free = point
                .map(|d| [sh[0] + d[0] * 0.7, sh[1] + d[1] * 0.55])
                .unwrap_or([x + 0.15, hip_y - 0.2]);
            ([g, free], Some((g, [x - 0.9, 0.85])))
        }
    };
    let mut tip = None;
    figure(p, s * 0.42, |p, b| {
        if let Some((a, z)) = held {
            let col = if matches!(pose, Pose::Torch(_)) {
                WOOD
            } else {
                [0.55, 0.36, 0.18, 1.0]
            };
            b.line(p, f.q(a[0], a[1]), f.q(z[0], z[1]), s * 0.05, col);
        }
        for h in hands {
            b.line(p, f.q(sh[0], sh[1]), f.q(h[0], h[1]), s * 0.09, SKIN);
        }
        // the dhoti, white with a red border, then the bare body
        b.disc(p, f.q(hip[0], hip[1]), s * 0.24, CHALK);
        b.line(
            p,
            f.q(hip[0], hip[1]),
            f.q(neck[0], neck[1]),
            s * 0.19,
            SKIN,
        );
        b.disc(p, f.q(head[0], head[1]), s * 0.25, SKIN);
        // the hair, knotted behind
        b.disc(p, f.q(head[0] - 0.26, head[1] - 0.06), s * 0.12, INK);
        if pose == Pose::Comb {
            comb_held(p, f, b, [head[0], head[1] - 0.55]);
        }
    });
    p.line(
        f.q(hip[0] - 0.2, hip[1] + 0.1),
        f.q(hip[0] + 0.2, hip[1] + 0.1),
        s * 0.035,
        0.6,
        VERMILION,
    );
    // the gamchha headcloth, red, and the pat's big eye: a long white almond, its black at the front
    p.line(
        f.q(head[0] - 0.22, head[1] - 0.15),
        f.q(head[0] + 0.16, head[1] - 0.2),
        s * 0.08,
        0.6,
        VERMILION,
    );
    p.line(
        f.q(head[0] + 0.02, head[1] - 0.02),
        f.q(head[0] + 0.19, head[1] - 0.03),
        s * 0.055,
        0.6,
        CHALK,
    );
    p.disc(f.q(head[0] + 0.14, head[1] - 0.025), s * 0.04, 0.6, INK);
    p.line(
        f.q(head[0] + 0.0, head[1] - 0.09),
        f.q(head[0] + 0.2, head[1] - 0.1),
        s * 0.02,
        0.6,
        INK,
    );
    if let (Pose::Torch(_), Some((_, z))) = (pose, held) {
        let q = f.q(z[0], z[1]);
        let flick = 0.8 + 0.2 * (t * 17.0).sin();
        p.glow(q, q, s * 0.5, s * 0.5, [1.0, 0.6, 0.2, 0.35]);
        figure(p, s * 0.3, |p, b| {
            b.disc(p, q, s * 0.13 * flick, VERMILION);
        });
        p.disc([q[0], q[1] - s * 0.03], s * 0.07 * flick, 0.6, TURMERIC);
        tip = Some(q);
    }
    tip
}

/// A cut comb held up over the head, its honey showing.
fn comb_held(p: &mut Painter, f: &Frame, b: Brush, c: [f32; 2]) {
    let s = f.s;
    for k in 0..4 {
        let u = k as f32 / 4.0;
        let w = 0.35 * (1.0 - u * u).sqrt();
        b.line(
            p,
            f.q(c[0] - w, c[1] + u * 0.3),
            f.q(c[0] + w, c[1] + u * 0.3),
            s * 0.06,
            TURMERIC,
        );
    }
}

/// A giant honey bee's comb: one great half-moon of wax hung under a branch, covered by its bees in a
/// living curtain. The smoke drives them off it from below, showing the honey; the bees swarm round.
pub fn hive(p: &mut Painter, pl: &Place, h: &Hive, t: f32) {
    let s = pl.s;
    let c = pl.px(h.p);
    let r = s * 2.8 * h.size;
    let top = c[1] - r * 0.55;
    figure(p, s, |p, b| {
        b.line(
            p,
            [c[0] - r * 1.25, top - r * 0.05],
            [c[0] + r * 1.15, top - r * 0.22],
            s * 0.3,
            WOOD,
        );
        b.line(
            p,
            [c[0] + r * 0.6, top - r * 0.14],
            [c[0] + r * 0.95, top - r * 0.5],
            s * 0.16,
            WOOD,
        );
    });
    if h.taken {
        figure(p, s, |p, b| {
            b.line(
                p,
                [c[0] - r * 0.4, top + s * 0.2],
                [c[0] + r * 0.4, top + s * 0.2],
                s * 0.3,
                CHALK,
            );
        });
        return;
    }
    let pulse = 0.5 + 0.5 * (t * 2.2 + h.p[0]).sin();
    p.glow(
        c,
        c,
        r * 1.5,
        r * 1.5,
        [1.0, 0.75, 0.25, 0.16 + 0.1 * pulse],
    );
    let bare = (h.smoke / 2.4).min(1.0);
    let rows = 9;
    let dy = r * 1.05 / rows as f32;
    // the comb's shape, rows of wax under the branch
    figure(p, s, |p, b| {
        for k in 0..rows {
            let y = top + (k as f32 + 0.5) * dy;
            let u = (y - top) / (r * 1.1);
            let w = r * (1.0 - u * u).max(0.0).sqrt();
            let shown = (k as f32 + 0.5) / rows as f32 > 1.0 - bare;
            let col = if shown {
                TURMERIC
            } else {
                [0.30, 0.18, 0.07, 1.0]
            };
            b.line(p, [c[0] - w, y], [c[0] + w, y], dy * 0.75, col);
        }
    });
    for k in 0..rows {
        let y = top + (k as f32 + 0.5) * dy;
        let u = (y - top) / (r * 1.1);
        let w = r * (1.0 - u * u).max(0.0).sqrt();
        let shown = (k as f32 + 0.5) / rows as f32 > 1.0 - bare;
        let n = (w * 2.0 / (dy * 0.9)) as i32;
        for j in 0..n {
            let x = c[0] - w + (j as f32 + 0.5) * dy * 0.9 + (k % 2) as f32 * dy * 0.4;
            if x > c[0] + w - dy * 0.3 {
                continue;
            }
            if shown {
                // the honey's cells
                p.ring([x, y], dy * 0.26, dy * 0.08, 0.6, [0.62, 0.38, 0.08, 1.0]);
            } else {
                // the bees on it, a living curtain: their dark bodies and the glint of their bands
                let jig = ((t * 6.0 + j as f32 * 1.7 + k as f32).sin()) * dy * 0.1;
                p.disc([x + jig, y], dy * 0.16, 0.5, TURMERIC);
                p.disc([x + jig + dy * 0.12, y - dy * 0.1], dy * 0.1, 0.5, CHALK);
            }
        }
    }
    // the bees in the air: a few always, a swarm in the smoke
    let flying = 8 + (bare * 26.0) as usize;
    for k in 0..flying {
        let kf = k as f32;
        let a = t * (1.0 + 0.13 * (kf % 7.0)) * if k % 2 == 0 { 1.0 } else { -1.0 } + kf * 2.3;
        let rad = r * (1.15 + 0.3 * (kf * 1.7).sin()) + bare * r * (0.5 + (kf * 0.37).fract());
        let q = [c[0] + a.cos() * rad, c[1] + a.sin() * rad * 0.75];
        let bs = s * 0.22;
        p.disc([q[0] - bs * 0.4, q[1] - bs * 0.7], bs * 0.55, 0.6, CHALK);
        p.disc([q[0] + bs * 0.4, q[1] - bs * 0.7], bs * 0.55, 0.6, CHALK);
        p.line([q[0] - bs, q[1]], [q[0] + bs, q[1]], bs * 0.55, 0.6, INK);
        p.line(
            [q[0] - bs * 0.2, q[1]],
            [q[0] + bs * 0.3, q[1]],
            bs * 0.4,
            0.6,
            TURMERIC,
        );
    }
}

/// The smoke of a torch of leaves rising to a comb, as the pat paints a cloud: a few great curled
/// billows sharing one soot outline.
pub fn smoke(p: &mut Painter, pl: &Place, from: [f32; 2], to: [f32; 2], amount: f32, t: f32) {
    let s = pl.s;
    let b = pl.px(to);
    let n = 9;
    let reach = 0.35 + 0.65 * amount.min(1.0);
    let mut puffs = [([0.0f32; 2], 0.0f32, 0.0f32); 9];
    for (k, puff) in puffs.iter_mut().enumerate() {
        let u = ((t * 0.45 + k as f32 / n as f32) % 1.0) * reach;
        let curl = (t * 1.3 + k as f32 * 1.9).sin() * s * 0.9 * u;
        let q = [
            from[0] + (b[0] - from[0]) * u + curl,
            from[1] + (b[1] + s * 2.0 - from[1]) * u - (u * (1.0 - u)) * s * 5.0,
        ];
        let r = s * (0.45 + 1.6 * u);
        *puff = (q, r, 1.0 - (u / reach.max(1e-3)).powi(3));
    }
    figure(p, s, |p, br| {
        for &(q, r, a) in &puffs {
            let col = if br.outline {
                [INK[0], INK[1], INK[2], 0.55 * a]
            } else {
                [GREY[0] + 0.2, GREY[1] + 0.2, GREY[2] + 0.2, 0.85 * a]
            };
            p.disc(q, if br.outline { r + br.w } else { r }, 0.8, col);
        }
    });
    // the pat's curls drawn into each billow
    for &(q, r, a) in &puffs {
        p.ring(
            [q[0] + r * 0.2, q[1] - r * 0.15],
            r * 0.45,
            s * 0.06,
            0.6,
            [INDIGO[0], INDIGO[1], INDIGO[2], 0.35 * a],
        );
    }
}
