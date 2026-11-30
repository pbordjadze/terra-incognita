//! What each thing looks like, built into the frame's mesh: the traps (lobes, teeth, trigger hairs,
//! petioles), the insects, the savanna's plants, the probe.

use crate::bugs::{Bug, Kind};
use crate::mesh::{
    self, Mesh, Vert, D_AMBER, D_CARMINE, D_GOLD, D_GREEN, D_LOBE, D_NONE, D_YELLOW,
};
use crate::scene::{self, hash, V3};
use crate::trap::{self, Trap, HAIRS};

/// Lobe grid: along the midrib, out from it (the last ring is the rim band, left green).
const NS: usize = 16;
const RHO: [f32; 8] = [0.0, 0.16, 0.32, 0.48, 0.64, 0.78, 0.87, 1.0];
/// Teeth along each lobe's rim.
const TEETH: usize = 19;

/// A lobe's inner grey under the orthochromatic stock (its red photographs dark) and its outer (green).
const LUM_IN: f32 = 0.44;
const LUM_OUT: f32 = 0.56;

pub fn trap(m: &mut Mesh, tr: &Trap) {
    let fr = tr.frame();
    let eye = m.cam.eye;
    let dead = tr.dead;
    // the count, as the colourist cut it: the touched hairs gold while open, and along the jaw's teeth
    // a fifth more turned gold for each touch (the calcium isn't in the picture; this is the toy's own)
    let (n, k) = tr.marks();
    let gold = if k > 0.05 {
        (n.min(trap::SEAL_AT) as usize, (3.0 * k).ceil() as usize)
    } else {
        (0, 0)
    };
    let open_count = n > 0 && k > 0.05 && tr.is_open();
    for lobe in 0..2 {
        let mut grid = vec![[Vert::default(); RHO.len()]; NS + 1];
        for (i, row) in grid.iter_mut().enumerate() {
            let s = -1.0 + 2.0 * i as f32 / NS as f32;
            for (j, &rho) in RHO.iter().enumerate() {
                let (p, n_in) = tr.lobe_point(&fr, lobe, s, rho);
                // the surface's own normal, from its neighbours (cupping bends it)
                let (pa, _) = tr.lobe_point(&fr, lobe, (s + 0.04).min(1.0), rho);
                let (pb, _) = tr.lobe_point(&fr, lobe, s, (rho + 0.04).min(1.0));
                let mut n = scene::cross(scene::sub(pa, p), scene::sub(pb, p));
                if scene::dot(n, n_in) < 0.0 {
                    n = scene::mul(n, -1.0);
                }
                let n = if scene::dot(n, n) < 1e-10 { n_in } else { n };
                let face = scene::dot(n, scene::sub(eye, p));
                let glow = 1.0 - dead * 0.75;
                let lin = LUM_IN * mesh::light(n) * glow;
                let lout = LUM_OUT * mesh::light(scene::mul(n, -1.0)) * glow;
                let Some(sp) = m.cam.project(p) else {
                    return;
                };
                *row.get_mut(j).unwrap() = Vert {
                    pos: sp,
                    lum: lin,
                    alt: lout,
                    uv: [s, rho],
                    mat: mesh::M_LOBE,
                    dye: if dead > 0.5 { 0.0 } else { D_LOBE },
                    face,
                };
            }
        }
        for i in 0..NS {
            for j in 0..RHO.len() - 1 {
                m.quad(
                    grid[i][j],
                    grid[i + 1][j],
                    grid[i + 1][j + 1],
                    grid[i][j + 1],
                );
            }
        }
        teeth(m, tr, &fr, lobe, gold);
        hairs(m, tr, &fr, lobe, open_count);
    }
}

fn teeth(m: &mut Mesh, tr: &Trap, fr: &scene::Frame, lobe: usize, gold: (usize, usize)) {
    let len = 0.27 * tr.leaf.length * (0.4 + 0.6 * tr.grown);
    // the cilia: long pale green spikes, broad at the rim, fringing the mouth (the colourist's green
    // runs out along them)
    let lum = 0.74 * (1.0 - 0.6 * tr.dead);
    let dye = if tr.dead > 0.5 { D_NONE } else { D_GREEN };
    for k in 0..TEETH {
        let s = -0.9 + 1.8 * (k as f32 + 0.5 * lobe as f32) / (TEETH as f32 - 0.5);
        let (rim, n_in) = tr.lobe_point(fr, lobe, s, 1.0);
        let (inner, _) = tr.lobe_point(fr, lobe, s, 0.9);
        let out = scene::norm(scene::sub(rim, inner));
        // shut, the teeth curl toward the other lobe and cross; sealed, they stand straight up
        let curl = 0.75 * (1.0 - tr.cup).clamp(0.0, 2.0) * 0.5 + 0.3;
        let dir = scene::norm(scene::madd(out, n_in, curl));
        let dir = scene::norm(scene::add(
            scene::mul(dir, 1.0 - tr.upright),
            scene::mul(fr.u, tr.upright),
        ));
        let mid = scene::madd(rim, dir, 0.55 * len);
        let tip = scene::madd(scene::madd(rim, dir, len), n_in, 0.08 * len);
        // the teeth in five groups of three, a plain tooth between: a group gold for each touch held,
        // its teeth turning back one by one as the calcium falls
        let (group, within) = (k / 4, k % 4);
        if group < gold.0 && within < gold.1.min(3) {
            m.line(rim, mid, 0.1, 0.06, 0.82, D_GOLD, 2.4);
            m.line(mid, tip, 0.06, 0.015, 0.84, D_GOLD, 1.6);
        } else {
            m.line(rim, mid, 0.08, 0.04, lum, dye, 2.0);
            m.line(mid, tip, 0.05, 0.01, lum * 1.05, dye, 1.2);
        }
    }
}

fn hairs(m: &mut Mesh, tr: &Trap, fr: &scene::Frame, lobe: usize, counting: bool) {
    if tr.grown < 0.7 || tr.dead > 0.3 {
        return;
    }
    for (i, h) in HAIRS.iter().enumerate() {
        let (p, n_in) = tr.lobe_point(fr, lobe, h[0], h[1]);
        let bend = tr.bend[lobe][i];
        // a touched hair bows over, then springs back up
        let over = scene::norm(scene::madd(n_in, fr.x, 1.6 * bend));
        let tip = scene::madd(p, over, 0.2 * tr.leaf.length / 3.0);
        if counting && tr.lit[lobe][i] {
            // a counted hair: stencilled gold, and a dab of gold where it stands on the lobe
            m.line(p, tip, 0.07, 0.035, 0.9, D_GOLD, 2.4);
            let at = |ds: f32, dr: f32| {
                let (q, n) = tr.lobe_point(fr, lobe, h[0] + ds, (h[1] + dr).clamp(0.0, 1.0));
                m.at(scene::madd(q, n, 0.03), 0.62, D_GOLD, mesh::M_FLAT)
            };
            if let (Some(a), Some(b), Some(c), Some(d)) = (
                at(-0.09, -0.12),
                at(0.09, -0.12),
                at(0.09, 0.12),
                at(-0.09, 0.12),
            ) {
                m.quad(a, b, c, d);
            }
        } else {
            m.line(p, tip, 0.03, 0.01, 0.6, D_NONE, 1.2);
        }
    }
}

pub fn petiole(m: &mut Mesh, tr: &Trap) {
    let leaf = &tr.leaf;
    let a = leaf.heart;
    let b = leaf.neck();
    let d = scene::norm(scene::sub(b, a));
    let side = scene::norm(scene::cross(d, [0.0, 1.0, 0.0]));
    const N: usize = 10;
    let lum = 0.5 * (1.0 - 0.6 * tr.dead) * mesh::light([0.0, 1.0, 0.1]);
    let mut prev: Option<(Vert, Vert)> = None;
    for i in 0..=N {
        let u = i as f32 / N as f32;
        // a winged blade, narrow at the heart, broad, then pinched at the trap
        let w = leaf.width * (0.08 + 0.42 * (std::f32::consts::PI * u.powf(0.7)).sin());
        let w = if u > 0.92 { w * 0.4 } else { w };
        let c = scene::add(
            scene::add(scene::mul(a, 1.0 - u), scene::mul(b, u)),
            [0.0, 0.05, 0.0],
        );
        let (Some(l), Some(r)) = (
            m.at(
                scene::madd(c, side, -w * 0.5),
                lum * 0.93,
                D_GREEN,
                mesh::M_FLAT,
            ),
            m.at(scene::madd(c, side, w * 0.5), lum, D_GREEN, mesh::M_FLAT),
        ) else {
            continue;
        };
        if let Some((pl, pr)) = prev {
            m.quad(pl, pr, r, l);
        }
        prev = Some((l, r));
    }
}

/// An insect: its body's parts as ellipses, its legs stepping, a shadow under it on the ground.
pub fn bug(m: &mut Mesh, b: &Bug, traps: &[Trap], t: f32) {
    if b.gone || b.fade <= 0.0 {
        return;
    }
    let (p, f, up) = b.place(traps, t);
    // inside a shut trap it is hidden by the lobes (drawn anyway; the depth test hides it)
    let side = scene::norm(scene::cross(f, up));
    let k = b.kind.size();
    let husk = b.husk || b.dead;
    let dark = if husk { 0.42 } else { 1.0 };
    let dye = if husk { D_NONE } else { D_AMBER };
    let on_ground = matches!(b.on, crate::bugs::On::Ground { .. });
    if on_ground {
        m.ellipse(
            [p[0] + 0.12 * k, 0.01, p[2] + 0.05],
            f,
            0.55 * k,
            0.28 * k,
            0.16,
            D_NONE,
            mesh::M_FLAT,
        );
    }
    let at = Pose {
        p,
        f,
        up,
        side,
        k,
        dark,
    };
    legs(m, b, &at);
    if matches!(b.kind, Kind::Fly | Kind::Bee) {
        wings(m, b, &at);
    }
    body(m, b, &at, husk, dye);
}

/// Where an insect is drawn: its place, forward, up and side, its size and how dark.
struct Pose {
    p: V3,
    f: V3,
    up: V3,
    side: V3,
    k: f32,
    dark: f32,
}

/// The legs, stepping (and an ant's feelers).
fn legs(m: &mut Mesh, b: &Bug, at: &Pose) {
    let Pose {
        p,
        f,
        up,
        side,
        k,
        dark,
    } = *at;
    let stride = (b.gait * 6.0).sin();
    let legs = match b.kind {
        Kind::Spider => 4,
        Kind::Bee | Kind::Fly if b.flying() => 0,
        _ => 3,
    };
    let leg_len = match b.kind {
        Kind::Spider => 0.62,
        Kind::Ant => 0.42,
        _ => 0.36,
    } * k;
    for i in 0..legs {
        let along = (0.26 - 0.2 * i as f32) * k;
        for s in [-1.0f32, 1.0] {
            let phase = if (i % 2 == 0) == (s > 0.0) {
                stride
            } else {
                -stride
            };
            let root = scene::madd(p, f, along);
            let knee = scene::madd(
                scene::madd(
                    scene::madd(root, side, s * leg_len * 0.55),
                    up,
                    0.25 * leg_len,
                ),
                f,
                0.12 * k * phase,
            );
            let foot = scene::madd(
                scene::madd(scene::madd(root, side, s * leg_len), up, -0.05 * leg_len),
                f,
                0.2 * k * phase + (i as f32 - 1.0) * 0.18 * k,
            );
            m.line(root, knee, 0.03 * k, 0.025 * k, 0.12 * dark, D_NONE, 1.0);
            m.line(knee, foot, 0.025 * k, 0.015 * k, 0.12 * dark, D_NONE, 1.0);
        }
    }
    if b.kind == Kind::Ant {
        let head = scene::madd(p, f, 0.44 * k);
        for s in [-1.0f32, 1.0] {
            let tip = scene::madd(
                scene::madd(scene::madd(head, f, 0.22 * k), side, s * 0.14 * k),
                up,
                0.08 * k,
            );
            m.line(head, tip, 0.02 * k, 0.012 * k, 0.12, D_NONE, 1.0);
        }
    }
}

/// Wings: blurred into a pale disc in flight, folded back at rest.
fn wings(m: &mut Mesh, b: &Bug, at: &Pose) {
    let Pose {
        p, f, up, side, k, ..
    } = *at;
    let beat = if b.flying() { 1.0 } else { 0.0 };
    for s in [-1.0f32, 1.0] {
        let c = scene::madd(
            scene::madd(
                scene::madd(p, side, s * (0.18 + 0.12 * beat) * k),
                f,
                -0.12 * k,
            ),
            up,
            0.1 * k,
        );
        let wf = scene::norm(scene::madd(
            scene::mul(f, -1.0),
            side,
            s * (0.4 + 0.8 * beat),
        ));
        m.ellipse(c, wf, 0.34 * k, 0.15 * k, 0.78, D_NONE, mesh::M_FLAT);
    }
}

/// The body's parts, as ellipses.
fn body(m: &mut Mesh, b: &Bug, at: &Pose, husk: bool, dye: f32) {
    let Pose { p, f, up, k, .. } = *at;
    let parts: &[(f32, f32, f32, f32)] = match b.kind {
        // (along the body, half-length, half-width, grey) as a share of its length
        Kind::Ant => &[
            (0.36, 0.11, 0.09, 0.06),
            (0.12, 0.15, 0.07, 0.07),
            (-0.22, 0.2, 0.13, 0.05),
        ],
        Kind::Spider => &[(0.18, 0.18, 0.15, 0.1), (-0.2, 0.26, 0.22, 0.07)],
        Kind::Beetle => &[
            (0.38, 0.1, 0.12, 0.12),
            (0.24, 0.1, 0.2, 0.14),
            (-0.1, 0.36, 0.26, 0.1),
        ],
        Kind::Fly => &[
            (0.36, 0.12, 0.14, 0.3),
            (0.12, 0.17, 0.15, 0.2),
            (-0.22, 0.24, 0.15, 0.22),
        ],
        Kind::Bee => &[
            (0.36, 0.11, 0.13, 0.32),
            (0.12, 0.17, 0.16, 0.42),
            (-0.22, 0.24, 0.16, 0.48),
        ],
    };
    for (i, &(along, a, w, lum)) in parts.iter().enumerate() {
        let c = scene::madd(scene::madd(p, f, along * k), up, 0.08 * k);
        let body_dye = if b.kind == Kind::Bee && i > 0 {
            D_GREEN
        } else if b.kind == Kind::Fly && i == 0 && !husk {
            D_CARMINE
        } else {
            dye
        };
        let l = if husk { (lum * 2.6).min(0.52) } else { lum };
        m.ellipse(c, f, a * k, w * k, l, body_dye, mesh::M_BODY);
    }
}

/// A wiregrass blade: base (x, z), height, lean (x, z per cm up), sway phase, grey.
type Blade = ([f32; 2], f32, [f32; 2], f32, f32);

/// The savanna's plants, placed once.
pub struct Plants {
    /// Wiregrass blades: base (x, z), height, lean (x, z per cm up), sway phase, grey.
    blades: Vec<Blade>,
    /// Pitcher plants: base (x, z), height, mouth radius.
    pitchers: Vec<([f32; 2], f32, f32)>,
    /// Pine needles on the sand: two ends.
    needles: Vec<(V3, V3)>,
}

impl Plants {
    pub fn new() -> Plants {
        let mut blades = Vec::new();
        // wiregrass grows in bunches: blades fanning out of one crown
        for c in 0..16u32 {
            let x = (hash(c * 11 + 1) - 0.5) * 70.0;
            let z = 26.0 + hash(c * 11 + 2).powf(0.8) * 55.0;
            let n = 6 + (hash(c * 11 + 3) * 7.0) as u32;
            for i in 0..n {
                let k = c * 31 + i;
                let a = (hash(k * 5 + 4) - 0.5) * 2.2;
                let h = 5.0 + hash(k * 5 + 5) * 8.0 + z * 0.06;
                let lean = [a.sin() * 0.8, (hash(k * 5 + 6) - 0.5) * 0.4];
                blades.push((
                    [x + 0.3 * a, z],
                    h,
                    lean,
                    hash(k * 5 + 7) * std::f32::consts::TAU,
                    0.45 + 0.3 * hash(k * 5 + 8),
                ));
            }
        }
        let pitchers = vec![
            ([-14.0, 34.0], 52.0, 2.6),
            ([-10.5, 39.0], 64.0, 2.8),
            ([-17.5, 42.0], 46.0, 2.4),
            ([15.0, 46.0], 58.0, 2.7),
            ([18.5, 40.0], 44.0, 2.3),
        ];
        let mut needles = Vec::new();
        for i in 0..40u32 {
            let x = (hash(2000 + i) - 0.5) * 26.0;
            let z = -2.0 + hash(2100 + i) * 24.0;
            let a = hash(2200 + i) * std::f32::consts::TAU;
            let l = 3.0 + hash(2300 + i) * 6.0;
            let p = [x, 0.03, z];
            needles.push((p, [x + a.cos() * l, 0.03, z + a.sin() * l * 0.6]));
        }
        Plants {
            blades,
            pitchers,
            needles,
        }
    }

    pub fn draw(&self, m: &mut Mesh, t: f32, wind: f32) {
        for &(a, b) in &self.needles {
            m.line(a, b, 0.05, 0.05, 0.36, D_NONE, 1.0);
        }
        for &(b, h, lean, ph, lum) in &self.blades {
            let sway = wind * (0.6 * (t * 1.3 + ph).sin() + 0.4 * (t * 2.9 + ph * 1.7).sin());
            let mut prev: V3 = [b[0], 0.0, b[1]];
            const N: usize = 6;
            for i in 1..=N {
                let u = i as f32 / N as f32;
                let y = h * u;
                // wiregrass arches: up from the crown, then out and over at the tip
                let bendk = u * u;
                let out = h * (0.15 * u + 0.75 * bendk);
                let p = [
                    b[0] + (lean[0] + 0.04 * sway) * out,
                    y * (1.0 - 0.45 * bendk),
                    b[1] + lean[1] * out,
                ];
                m.line(
                    prev,
                    p,
                    0.08 * (1.0 - 0.6 * u) + 0.02,
                    0.08 * (1.0 - 0.6 * u),
                    lum,
                    D_GREEN,
                    1.0,
                );
                prev = p;
            }
        }
        for &(b, h, r) in &self.pitchers {
            pitcher(m, b, h, r);
        }
    }
}

impl Default for Plants {
    fn default() -> Self {
        Plants::new()
    }
}

fn pitcher(m: &mut Mesh, b: [f32; 2], h: f32, r: f32) {
    const N: usize = 9;
    let lum = 0.44;
    let mut prev: Option<(Vert, Vert)> = None;
    for i in 0..=N {
        let u = i as f32 / N as f32;
        // a slender trumpet widening to its mouth, seen from the side
        let w = r * (0.12 + 0.88 * u.powf(1.6));
        let c = [b[0], h * u, b[1]];
        let (Some(l), Some(rr)) = (
            m.at([c[0] - w, c[1], c[2]], lum * 0.86, D_YELLOW, mesh::M_FLAT),
            m.at([c[0] + w, c[1], c[2]], lum, D_YELLOW, mesh::M_FLAT),
        ) else {
            continue;
        };
        if let Some((pl, pr)) = prev {
            m.quad(pl, pr, rr, l);
        }
        prev = Some((l, rr));
    }
    // the hood over the mouth
    let top = [b[0], h + r * 0.4, b[1]];
    m.ellipse(
        top,
        [0.0, 1.0, 0.0],
        r * 1.1,
        r * 1.05,
        lum * 1.1,
        D_YELLOW,
        mesh::M_FLAT,
    );
}

/// The flower stalk from the hero rosette's heart, its white flowers, high above the traps.
pub fn flowers(m: &mut Mesh, t: f32, wind: f32) {
    let base = scene::BACK_HEART;
    let top = crate::FLOWERS;
    let sway = wind * 0.5 * (t * 1.1).sin();
    let mut prev = base;
    for i in 1..=8 {
        let u = i as f32 / 8.0;
        let p = [
            base[0] + (top[0] - base[0]) * u + sway * u * u,
            base[1] + (top[1] - base[1]) * u,
            base[2] + (top[2] - base[2]) * u,
        ];
        m.line(prev, p, 0.16, 0.12, 0.5, D_GREEN, 1.2);
        prev = p;
    }
    let heads: [(f32, f32, f32); 5] = [
        (0.0, 0.0, 0.0),
        (1.3, -0.5, 0.4),
        (-1.2, -0.7, -0.3),
        (0.6, 0.9, 0.8),
        (-0.5, 0.6, -0.9),
    ];
    for (i, &(dx, dy, dz)) in heads.iter().enumerate() {
        let c = [top[0] + dx + sway, top[1] + dy, top[2] + dz];
        m.line(prev, c, 0.06, 0.05, 0.5, D_GREEN, 1.0);
        for k in 0..5 {
            let a = k as f32 / 5.0 * std::f32::consts::TAU + i as f32;
            let d = [a.cos(), 0.35 * a.sin(), a.sin() * 0.6];
            m.ellipse(
                scene::madd(c, d, 0.5),
                d,
                0.5,
                0.33,
                0.93,
                D_NONE,
                mesh::M_PETAL,
            );
        }
        m.ellipse(c, [1.0, 0.0, 0.0], 0.22, 0.22, 0.55, D_YELLOW, mesh::M_FLAT);
    }
}

/// The probe: a fine bristle on a holder, down from out of frame to where the finger is.
pub fn probe(m: &mut Mesh, at: [f32; 2], depth: f32, w: f32, h: f32) {
    let tip = [at[0], at[1], depth];
    let root = [w * 1.02, h * 1.05, depth * 0.6];
    let holder = [
        at[0] + (root[0] - at[0]) * 0.45,
        at[1] + (root[1] - at[1]) * 0.45,
        depth * 0.8,
    ];
    // a dry grass straw, as a naturalist touches a trap's hairs
    m.line_px(root, holder, 0.14, 0.1, 0.62, D_YELLOW, 3.0);
    m.line_px(holder, tip, 0.1, 0.03, 0.58, D_YELLOW, 1.6);
}

/// A dent the probe left in the sand, `age` seconds ago: a dark pit with a pale rim, filling in.
pub fn dimple(m: &mut Mesh, g: V3, age: f32) {
    let k = 1.0 - (age / 6.0).clamp(0.0, 1.0);
    if k <= 0.0 {
        return;
    }
    // a fingertip's dent: a pale rim of thrown sand, the hollow in shadow, and grains flung out at first
    let r = 0.45;
    let flat = |c: V3, a: f32, lum: f32, m: &mut Mesh| {
        m.ellipse(c, [1.0, 0.0, 0.0], a, a * 0.9, lum, D_NONE, mesh::M_FLAT)
    };
    flat([g[0], 0.02, g[2]], r * 1.3, 0.7, m);
    flat([g[0] + 0.05, 0.03, g[2] - 0.02], r, 0.62 - 0.32 * k, m);
    flat([g[0] - 0.12, 0.04, g[2] + 0.05], r * 0.55, 0.5 - 0.3 * k, m);
    let fly = (age / 0.35).min(1.0);
    for i in 0..10u32 {
        let a = hash(4100 + i) * std::f32::consts::TAU;
        let d = r * (1.2 + 1.3 * hash(4200 + i)) * (0.4 + 0.6 * fly);
        let up = 0.6 * (fly * std::f32::consts::PI).sin();
        let c = [g[0] + a.cos() * d, 0.04 + up, g[2] + a.sin() * d * 0.7];
        flat(
            c,
            0.07 + 0.05 * hash(4300 + i),
            0.25 + 0.5 * hash(4400 + i),
            m,
        );
    }
}
