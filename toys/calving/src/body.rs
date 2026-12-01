//! Floating ice in section: each berg (a calved slab, a toppled serac, a bergy bit) a rigid polygon a
//! metre deep into the page, floating by hydrostatics. Its weight acts at its centroid; the sea pushes up on
//! the part under the surface with the weight of the water it displaces, at that part's centroid
//! (Archimedes). So a slab taller than it is wide is unstable upright: tipped a hair, the push moves to the
//! low side faster than the weight does, and it rolls until it lies on its side. For a rectangle in sea water
//! the line is at width/height ≈ 0.75 (MacAyeal et al. 2003; Burton et al. 2012, eq. 27: √(6 r (1 − r)) with
//! r = ρ_ice/ρ_sea). Nothing here sets that number: it falls out of the polygons (SOURCES.md).
//!
//! The water is the sea's surface from `sea.rs` (its slope rocks what floats on it), with drag and added
//! mass so the roll takes seconds, not one. Contacts (the bed, the sill, the glacier's face, one another)
//! are impulses at the vertices that went in, with friction: a berg on the sill grinds.

use crate::sea::{self, Sea};

/// Densities (kg/m³): glacier ice and Disko Bay's water.
pub const RHO_ICE: f32 = 917.0;
pub const RHO_SEA: f32 = 1025.0;
/// Gravity, sped up: the toy's time runs faster than the fjord's (a roll that takes minutes takes seconds).
pub const G: f32 = 9.81 * 70.0;
/// Added mass (a fraction of the displaced water that moves with the berg) and drag.
const ADDED: f32 = 0.35;
const DRAG_LIN: f32 = 0.5;
const DRAG_ANG: f32 = 0.1;
const DRAG_QUAD: f32 = 0.0016;
/// Friction on rock and on ice, and how much a knock bounces.
const MU_ROCK: f32 = 0.55;
const MU_ICE: f32 = 0.05;
const BOUNCE: f32 = 0.08;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// a full-height slab off the front
    Slab,
    /// a serac toppled from the cliff
    Serac,
    /// a bergy bit broken off something
    Bit,
}

#[derive(Clone)]
pub struct Body {
    /// the outline about the centroid, metres, counter-clockwise (y up)
    pub pts: Vec<[f32; 2]>,
    pub pos: [f32; 2],
    pub ang: f32,
    pub vel: [f32; 2],
    pub w: f32,
    /// area (m², a metre deep) and second moment about the centroid per unit mass (m²)
    pub area: f32,
    pub k2: f32,
    pub kind: Kind,
    /// how long each vertex's edge has been under water (for the wet, dark ice a roll turns up)
    pub wet: Vec<f32>,
    pub age: f32,
    pub id: u32,
    /// the submerged area last step (for the water it pushes aside) and its waterline ends
    pub sub: f32,
    pub sub_at: Option<(f32, f32)>,
    /// how fast it is grinding on rock (m/s) and how hard it last hit something
    pub grind: f32,
    /// it touched the bed this step, and how long since it last did (s, counting down)
    pub touched: bool,
    pub aground: f32,
    pub knock: f32,
    /// the potential energy it is letting go (W a metre, smoothed): the roll's power
    pub power: f32,
    /// it has rolled past 45° since it was born
    pub rolled: bool,
    pub start_ang: f32,
}

/// Area, centroid and second moment (about the centroid, per unit area) of a polygon.
pub fn props(pts: &[[f32; 2]]) -> (f32, [f32; 2], f32) {
    let n = pts.len();
    let (mut a, mut cx, mut cy, mut ixx) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
    for i in 0..n {
        let p = pts[i];
        let q = pts[(i + 1) % n];
        let cr = p[0] * q[1] - q[0] * p[1];
        a += cr;
        cx += (p[0] + q[0]) * cr;
        cy += (p[1] + q[1]) * cr;
        ixx += cr
            * (p[0] * p[0] + p[0] * q[0] + q[0] * q[0] + p[1] * p[1] + p[1] * q[1] + q[1] * q[1]);
    }
    a *= 0.5;
    if a.abs() < 1e-6 {
        return (0.0, pts.first().copied().unwrap_or([0.0, 0.0]), 0.0);
    }
    let c = [cx / (6.0 * a), cy / (6.0 * a)];
    let j0 = ixx / 12.0; // about the origin
    let k2 = j0 / a - (c[0] * c[0] + c[1] * c[1]);
    (a, c, k2.max(1.0))
}

/// The part of a polygon below the line through `p` with upward normal `n` (Sutherland–Hodgman).
pub fn clip_below(pts: &[[f32; 2]], p: [f32; 2], n: [f32; 2], out: &mut Vec<[f32; 2]>) {
    out.clear();
    let side = |q: [f32; 2]| (q[0] - p[0]) * n[0] + (q[1] - p[1]) * n[1];
    let m = pts.len();
    for i in 0..m {
        let a = pts[i];
        let b = pts[(i + 1) % m];
        let (sa, sb) = (side(a), side(b));
        if sa <= 0.0 {
            out.push(a);
        }
        if (sa <= 0.0) != (sb <= 0.0) {
            let t = sa / (sa - sb);
            out.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
        }
    }
}

/// Whether `q` is inside the polygon (even–odd).
pub fn inside(pts: &[[f32; 2]], q: [f32; 2]) -> bool {
    let mut c = false;
    let n = pts.len();
    let mut j = n.wrapping_sub(1);
    for i in 0..n {
        let (a, b) = (pts[i], pts[j]);
        if (a[1] > q[1]) != (b[1] > q[1])
            && q[0] < (b[0] - a[0]) * (q[1] - a[1]) / (b[1] - a[1] + 1e-12) + a[0]
        {
            c = !c;
        }
        j = i;
    }
    c
}

fn cross(a: [f32; 2], b: [f32; 2]) -> f32 {
    a[0] * b[1] - a[1] * b[0]
}

impl Body {
    /// A body from an outline in world metres; it starts at rest unless given otherwise.
    pub fn new(world: &[[f32; 2]], kind: Kind, id: u32) -> Body {
        let (area, c, k2) = props(world);
        let mut pts: Vec<[f32; 2]> = world.iter().map(|p| [p[0] - c[0], p[1] - c[1]]).collect();
        if area < 0.0 {
            pts.reverse();
        }
        let n = pts.len();
        Body {
            pts,
            pos: c,
            ang: 0.0,
            vel: [0.0, 0.0],
            w: 0.0,
            area: area.abs(),
            k2,
            kind,
            wet: vec![0.0; n],
            age: 0.0,
            id,
            sub: 0.0,
            sub_at: None,
            grind: 0.0,
            touched: false,
            aground: 0.0,
            knock: 0.0,
            power: 0.0,
            rolled: false,
            start_ang: 0.0,
        }
    }

    pub fn mass(&self) -> f32 {
        RHO_ICE * self.area
    }

    /// The outline in the world.
    pub fn world(&self) -> Vec<[f32; 2]> {
        let (s, c) = self.ang.sin_cos();
        self.pts
            .iter()
            .map(|p| {
                [
                    self.pos[0] + p[0] * c - p[1] * s,
                    self.pos[1] + p[0] * s + p[1] * c,
                ]
            })
            .collect()
    }

    /// The velocity of the world point `q` riding on the body.
    pub fn vel_at(&self, q: [f32; 2]) -> [f32; 2] {
        let r = [q[0] - self.pos[0], q[1] - self.pos[1]];
        [self.vel[0] - self.w * r[1], self.vel[1] + self.w * r[0]]
    }

    /// Its height and width as it lies now (the extent of its outline).
    pub fn extent(&self) -> ([f32; 2], [f32; 2]) {
        let w = self.world();
        let mut lo = [f32::MAX; 2];
        let mut hi = [f32::MIN; 2];
        for p in &w {
            for k in 0..2 {
                lo[k] = lo[k].min(p[k]);
                hi[k] = hi[k].max(p[k]);
            }
        }
        (lo, hi)
    }

    /// Gravity, the sea's push, drag and the water it shoves aside, for one step of `dt`.
    pub fn float(&mut self, sea: &mut Sea, dt: f32, scratch: &mut Vec<[f32; 2]>, upright: bool) {
        let world = self.world();
        let m = self.mass();
        // the surface across the body: its mean height and tilt over the body's width (a berg rides the
        // swell, not the ripple under its middle)
        let x = self.pos[0];
        let (lo, hi) = world
            .iter()
            .fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p[0]), b.max(p[0])));
        let half = ((hi - lo) * 0.5).max(sea::DX);
        let (hl, hm, hr) = (sea.height(x - half), sea.height(x), sea.height(x + half));
        let eta = (hl + 2.0 * hm + hr) * 0.25;
        let slope = ((hr - hl) / (2.0 * half)).clamp(-0.06, 0.06);
        let n = {
            let l = (1.0 + slope * slope).sqrt();
            [-slope / l, 1.0 / l]
        };
        clip_below(&world, [x, eta], n, scratch);
        let (sa, sc, _) = if scratch.len() >= 3 {
            props(scratch)
        } else {
            (0.0, self.pos, 0.0)
        };
        let sa = sa.abs();
        let frac = (sa / self.area).clamp(0.0, 1.0);
        // the waterline's two ends, for the water it shoves aside
        let mut ends: Option<(f32, f32)> = None;
        for q in scratch.iter() {
            let d = (q[0] - x) * n[0] + (q[1] - eta) * n[1];
            if d.abs() < 0.5 {
                ends = Some(match ends {
                    None => (q[0], q[0]),
                    Some((a, b)) => (a.min(q[0]), b.max(q[0])),
                });
            }
        }
        let mut f = [0.0, -m * G];
        let mut tq = 0.0;
        if sa > 0.0 {
            let fb = RHO_SEA * G * sa;
            f[0] += fb * n[0];
            f[1] += fb * n[1];
            let r = [sc[0] - self.pos[0], sc[1] - self.pos[1]];
            tq += cross(r, [fb * n[0], fb * n[1]]);
        }
        // drag, in the water: linear (the wake) and quadratic, on moving and turning
        let size = self.area.sqrt();
        let sp = (self.vel[0] * self.vel[0] + self.vel[1] * self.vel[1]).sqrt();
        let lin = DRAG_LIN * frac * m * (G / size.max(1.0)).sqrt();
        f[0] -= (lin * 0.25 + DRAG_QUAD * RHO_SEA * size * sp * frac) * self.vel[0];
        f[1] -= (lin + DRAG_QUAD * RHO_SEA * size * sp * frac) * self.vel[1];
        let i = m * self.k2;
        tq -= DRAG_ANG * frac * i * (G / size.max(1.0)).sqrt() * self.w;
        let me = m + ADDED * RHO_SEA * sa;
        let ie = i * (1.0 + ADDED * frac);
        self.vel[0] += f[0] / me * dt;
        self.vel[1] += f[1] / me * dt;
        if upright {
            // the roll switched off: it floats and bobs but keeps the way it was born
            self.w += ((self.start_ang - self.ang) * 4.0 - self.w * 3.0) * dt;
        } else {
            self.w += tq / ie * dt;
        }
        self.pos[0] += self.vel[0] * dt;
        self.pos[1] += self.vel[1] * dt;
        self.ang += self.w * dt;
        // the roll's power: its rotational energy (most of what it lets go goes into the water), smoothed
        let roll = 0.5 * ie * self.w * self.w;
        let p = roll / 1.0e9;
        self.power += (p - self.power) * (dt * 6.0).min(1.0);
        // water shoved aside: what went under since last step, and the sides pushing sideways
        if let (Some((a, b)), true) = (ends, self.sub > 0.0) {
            let da = sa - self.sub;
            sea.displace(a, b, da);
            let draft = (sa / (b - a).max(1.0)).min(250.0);
            let vl = self.vel_at([a, eta])[0];
            let vr = self.vel_at([b, eta])[0];
            sea.push(a, -vl * draft * dt);
            sea.push(b, vr * draft * dt);
        }
        self.sub = sa;
        self.sub_at = ends;
        // wet edges: an edge below the surface takes on the dark of wet ice; above, it dries slowly
        let wn = world.len();
        for k in 0..wn {
            let a = world[k];
            let b = world[(k + 1) % wn];
            let mid = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
            if mid[1] < sea.height(mid[0]) {
                self.wet[k] = 1.0;
            } else {
                self.wet[k] = (self.wet[k] - dt * 0.05).max(0.0);
            }
        }
        self.age += dt;
        let turned = (self.ang - self.start_ang).abs();
        if turned > std::f32::consts::FRAC_PI_4 {
            self.rolled = true;
        }
        if !self.vel[0].is_finite() || !self.w.is_finite() || !self.pos[1].is_finite() {
            self.vel = [0.0, 0.0];
            self.w = 0.0;
            self.pos[1] = 0.0;
        }
    }

    /// An impulse `j` (N·s a metre) at the world point `q`.
    pub fn kick(&mut self, q: [f32; 2], j: [f32; 2]) {
        let m = self.mass();
        let r = [q[0] - self.pos[0], q[1] - self.pos[1]];
        self.vel[0] += j[0] / m;
        self.vel[1] += j[1] / m;
        self.w += cross(r, j) / (m * self.k2);
    }

    /// Pushes the vertex at `q` out of something fixed along `n` by `depth`, cancelling its approach and
    /// rubbing with friction `mu`; returns the slip speed (for the grinding).
    pub fn contact_fixed(&mut self, q: [f32; 2], n: [f32; 2], depth: f32, mu: f32) -> f32 {
        let m = self.mass();
        let i = m * self.k2;
        let r = [q[0] - self.pos[0], q[1] - self.pos[1]];
        let v = self.vel_at(q);
        let vn = v[0] * n[0] + v[1] * n[1];
        let t = [-n[1], n[0]];
        let vt = v[0] * t[0] + v[1] * t[1];
        let mut slip = vt.abs();
        if vn < 0.0 {
            let rn = cross(r, n);
            let jn = -(1.0 + BOUNCE) * vn / (1.0 / m + rn * rn / i);
            self.kick(q, [n[0] * jn, n[1] * jn]);
            let rt = cross(r, t);
            let jt = (-vt / (1.0 / m + rt * rt / i)).clamp(-mu * jn, mu * jn);
            self.kick(q, [t[0] * jt, t[1] * jt]);
            self.knock = self.knock.max(-vn);
            slip = (vt + jt * (1.0 / m + rt * rt / i)).abs();
        }
        // and out of it, a part of the way each step (so a resting berg doesn't jitter)
        self.pos[0] += n[0] * depth * 0.3;
        self.pos[1] += n[1] * depth * 0.3;
        slip
    }

    /// The bed and the glacier's face under and behind it.
    pub fn touch_ground(&mut self, bed: impl Fn(f32) -> f32, face: impl Fn(f32) -> f32) -> f32 {
        let mut grind = 0.0f32;
        self.touched = false;
        let corners = self.world();
        // the corners, and points along each edge (a flat bottom can sit on a crest between its corners)
        let mut world = Vec::with_capacity(corners.len() * 4);
        for (i, &a) in corners.iter().enumerate() {
            let c = corners[(i + 1) % corners.len()];
            world.push(a);
            let len = ((c[0] - a[0]).powi(2) + (c[1] - a[1]).powi(2)).sqrt();
            let n = ((len / 30.0) as usize).min(12);
            for k in 1..n {
                let f = k as f32 / n as f32;
                world.push([a[0] + (c[0] - a[0]) * f, a[1] + (c[1] - a[1]) * f]);
            }
        }
        for q in world {
            let b = bed(q[0]);
            if q[1] < b {
                let eps = 4.0;
                let s = (bed(q[0] + eps) - bed(q[0] - eps)) / (2.0 * eps);
                let l = (1.0 + s * s).sqrt();
                let slip = self.contact_fixed(q, [-s / l, 1.0 / l], b - q[1], MU_ROCK);
                self.touched = true;
                grind = grind.max(slip);
            }
            let fx = face(q[1]);
            if q[0] > fx {
                self.contact_fixed(q, [-1.0, 0.0], q[0] - fx, MU_ICE);
            }
        }
        grind
    }
}

/// The convex hull of a polygon (counter-clockwise), for contacts between bergs.
pub fn hull(pts: &[[f32; 2]]) -> Vec<[f32; 2]> {
    let mut p: Vec<[f32; 2]> = pts.to_vec();
    p.sort_by(|a, b| {
        a[0].partial_cmp(&b[0])
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a[1].partial_cmp(&b[1]).unwrap_or(std::cmp::Ordering::Equal))
    });
    if p.len() < 3 {
        return p;
    }
    let turn = |o: [f32; 2], a: [f32; 2], b: [f32; 2]| {
        cross([a[0] - o[0], a[1] - o[1]], [b[0] - o[0], b[1] - o[1]])
    };
    let mut h: Vec<[f32; 2]> = Vec::with_capacity(p.len() * 2);
    for &q in &p {
        while h.len() >= 2 && turn(h[h.len() - 2], h[h.len() - 1], q) <= 0.0 {
            h.pop();
        }
        h.push(q);
    }
    let lower = h.len() + 1;
    for &q in p.iter().rev().skip(1) {
        while h.len() >= lower && turn(h[h.len() - 2], h[h.len() - 1], q) <= 0.0 {
            h.pop();
        }
        h.push(q);
    }
    h.pop();
    h
}

/// How far two convex outlines overlap along their best separating axis: (depth, normal from `a` to `b`).
fn overlap(a: &[[f32; 2]], b: &[[f32; 2]]) -> Option<(f32, [f32; 2])> {
    let mut best = (f32::MAX, [0.0, 1.0]);
    for poly in [a, b] {
        let n = poly.len();
        for k in 0..n {
            let e0 = poly[k];
            let e1 = poly[(k + 1) % n];
            let d = [e1[0] - e0[0], e1[1] - e0[1]];
            let l = (d[0] * d[0] + d[1] * d[1]).sqrt();
            if l < 1e-3 {
                continue;
            }
            let ax = [d[1] / l, -d[0] / l];
            let span = |q: &[[f32; 2]]| {
                q.iter().fold((f32::MAX, f32::MIN), |(lo, hi), p| {
                    let v = p[0] * ax[0] + p[1] * ax[1];
                    (lo.min(v), hi.max(v))
                })
            };
            let (alo, ahi) = span(a);
            let (blo, bhi) = span(b);
            let o = ahi.min(bhi) - alo.max(blo);
            if o <= 0.0 {
                return None;
            }
            if o < best.0 {
                // the normal points from a toward b
                let ca = (alo + ahi) * 0.5;
                let cb = (blo + bhi) * 0.5;
                best = (o, if cb >= ca { ax } else { [-ax[0], -ax[1]] });
            }
        }
    }
    Some(best)
}

/// Two bergs that overlap pushed apart (their hulls): an impulse at the middle of the overlap, with friction,
/// and each moved out part of the way.
/// Two bergs in contact: an impulse at their overlap's middle and a push apart. A berg `held` (aground)
/// gives as if thirty times as heavy.
pub fn touch_pair(a: &mut Body, b: &mut Body, held: [bool; 2]) {
    let (alo, ahi) = a.extent();
    let (blo, bhi) = b.extent();
    if ahi[0] < blo[0] || bhi[0] < alo[0] || ahi[1] < blo[1] || bhi[1] < alo[1] {
        return;
    }
    let ha = hull(&a.world());
    let hb = hull(&b.world());
    let Some((depth, n0)) = overlap(&ha, &hb) else {
        return;
    };
    // bergs side by side in the fjord shove each other along it, never up onto one another: the contact
    // is taken along the water, from a toward b
    let side = if n0[0].abs() > 1e-3 {
        n0[0].signum()
    } else {
        (b.pos[0] - a.pos[0]).signum()
    };
    let n = [side, 0.0];
    let depth = depth / n0[0].abs().max(0.3);
    let mut inter = Vec::new();
    // the overlap's middle: the hull of b clipped by each edge of a
    let mut cur = hb.clone();
    let m = ha.len();
    for k in 0..m {
        let e0 = ha[k];
        let e1 = ha[(k + 1) % m];
        let d = [e1[0] - e0[0], e1[1] - e0[1]];
        let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-6);
        clip_below(&cur, e0, [d[1] / l, -d[0] / l], &mut inter);
        std::mem::swap(&mut cur, &mut inter);
        if cur.len() < 3 {
            break;
        }
    }
    let p = if cur.len() >= 3 {
        props(&cur).1
    } else {
        [(a.pos[0] + b.pos[0]) * 0.5, (a.pos[1] + b.pos[1]) * 0.5]
    };
    let ma = a.mass();
    let mb = b.mass();
    // inverse masses and inertias: one that's held gives as if it were thirty times as heavy
    let (wa, wb) = (
        if held[0] { 0.033 } else { 1.0 },
        if held[1] { 0.033 } else { 1.0 },
    );
    let (ima, imb) = (wa / ma, wb / mb);
    let (iia, iib) = (wa / (ma * a.k2), wb / (mb * b.k2));
    let ra = [p[0] - a.pos[0], p[1] - a.pos[1]];
    let rb = [p[0] - b.pos[0], p[1] - b.pos[1]];
    let va = a.vel_at(p);
    let vb = b.vel_at(p);
    let rel = [vb[0] - va[0], vb[1] - va[1]];
    let vn = rel[0] * n[0] + rel[1] * n[1];
    if vn < 0.0 {
        let rna = cross(ra, n);
        let rnb = cross(rb, n);
        let j = -(1.0 + BOUNCE) * vn / (ima + imb + rna * rna * iia + rnb * rnb * iib).max(1e-12);
        b.kick(p, [n[0] * j * wb, n[1] * j * wb]);
        a.kick(p, [-n[0] * j * wa, -n[1] * j * wa]);
        let t = [-n[1], n[0]];
        let vt = rel[0] * t[0] + rel[1] * t[1];
        let rta = cross(ra, t);
        let rtb = cross(rb, t);
        let jt = (-vt / (ima + imb + rta * rta * iia + rtb * rtb * iib).max(1e-12))
            .clamp(-MU_ICE * j, MU_ICE * j);
        b.kick(p, [t[0] * jt * wb, t[1] * jt * wb]);
        a.kick(p, [-t[0] * jt * wa, -t[1] * jt * wa]);
        a.knock = a.knock.max(-vn);
        b.knock = b.knock.max(-vn);
    }
    let push = depth.min(40.0) * 0.25;
    let share = ma / wa / (ma / wa + mb / wb);
    b.pos[0] += n[0] * push * share;
    b.pos[1] += n[1] * push * share;
    a.pos[0] -= n[0] * push * (1.0 - share);
    a.pos[1] -= n[1] * push * (1.0 - share);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(w: f32, h: f32) -> Vec<[f32; 2]> {
        vec![[0.0, 0.0], [w, 0.0], [w, h], [0.0, h]]
    }

    fn settle(w: f32, h: f32, tilt: f32) -> f32 {
        let mut sea = Sea::new();
        let mut b = Body::new(&rect(w, h), Kind::Slab, 1);
        b.pos = [500.0, h * 0.5 - h * RHO_ICE / RHO_SEA];
        b.ang = tilt;
        b.start_ang = 0.0;
        let mut s = Vec::new();
        for _ in 0..(240 * 40) {
            b.float(&mut sea, 1.0 / 240.0, &mut s, false);
            sea.calm();
        }
        b.ang
    }

    #[test]
    fn a_rectangle_props() {
        let (a, c, k2) = props(&rect(2.0, 4.0));
        assert!((a - 8.0).abs() < 1e-4);
        assert!((c[0] - 1.0).abs() < 1e-4 && (c[1] - 2.0).abs() < 1e-4);
        assert!((k2 - (4.0 + 16.0) / 12.0).abs() < 1e-3);
    }

    #[test]
    fn a_tall_slab_rolls_and_a_wide_one_does_not() {
        // narrower than 0.75 of its height: rolls onto its side
        let a = settle(200.0, 600.0, 0.02).abs();
        assert!(
            (a - std::f32::consts::FRAC_PI_2).abs() < 0.3,
            "tall slab ended at {a}"
        );
        // wider than 0.75: rocks back upright
        let b = settle(540.0, 600.0, 0.05).abs();
        assert!(b < 0.2, "wide slab ended at {b}");
    }
}
