//! The star projector. Every light in the grotto is thrown on the rock the way the Morrison Planetarium's
//! Academy Projector threw its stars on the dome for Vortex: a lamp inside a sphere of 32 star cells, each cell a
//! plate pierced with holes and a lens that images the plate on the dome. A hole's size is its star's
//! brightness (Zeiss punched them from 0.023 to 0.452 mm), so here each larva is one hole, opened as wide as its
//! light: a hungry larva is a big hole, a fed or startled one a pinprick (SOURCES.md: the opening and closing is
//! this toy's; the holes, the cells and the optics are the apparatus').
//!
//! What the optics do to each point, worked out per hole every frame:
//! - its spot is the hole imaged at the rock's distance `r` (magnified r/F), blurred where the rock is nearer or
//!   farther than the lens is focused, and stretched where the beam meets the rock at a slant;
//! - its light is the hole's area, less the lens's cos⁴ fall-off toward the edge of its cell's field (the faint
//!   seams between cells are real), and seen from the boat as the rock returns it;
//! - the rock round each spot catches a little of it (`halo`), and the whole dome a little of everything,
//!   which is why planetarium blacks are never black.
//!
//! The stream mirrors it all: each spot again, reflected, as strong as water reflects at that angle, tilted by
//! the ripples (`water.rs`).

use crate::cave::{self, add, cross, dot, len, mul, norm, sub, Camera, Hit, V3};
use crate::colony::{Colony, Rng, State, SNARES};
use crate::water::Water;

/// The sphere of star cells stands in the stream at the middle of the chamber, as a planetarium's projector
/// stands at the middle of its dome.
pub const CENTRE: V3 = [0.0, 0.7, 4.0];
/// How many larvae (holes) the colony has.
pub const HOLES: usize = 5200;
/// The holes' diameters (m): Zeiss' smallest and largest.
const HOLE_MIN: f32 = 0.023e-3;
const HOLE_MAX: f32 = 0.452e-3;
/// Each cell's lens: focal length, aperture, and the distance it is focused at (m).
const LENS_F: f32 = 0.45;
const LENS_APERTURE: f32 = 0.006;
const LENS_FOCUS: f32 = 6.0;
/// The glowworms' light: blue-green, about 487 nm (linear RGB).
pub const GLOW: [f32; 3] = [0.05, 0.62, 0.78];
/// The rock's share of a spot's light caught round it, and how far round (m).
const HALO: f32 = 0.2;
/// How bright a spot is seen at a metre (its light, in the composite's units).
const BRIGHT: f32 = 900.0;
/// A larva's own spot at a metre: lower than BRIGHT, so that a hole half closed reads as half the light and the
/// darkness of a disturbance shows, rather than every spot burnt to white.
const SPOT: f32 = 240.0;
/// Larvae nearer the eye than this have their snares drawn (m).
const SNARES_NEAR: f32 = 11.0;
/// The least of a spot's light the stream gives back, whatever the Fresnel term: the mirror is thrown as a
/// second projection of the same plate, so the colony shows again upside down (a reading; still water in the
/// dark reads this bright to an eye adapted to it).
const MIRROR: f32 = 0.45;

/// One splat for the GPU (`dome.wgsl`): a gaussian ellipse on the screen, centre `c` (pixels), its covariance
/// `cov` (xx, xy, yy, pixels squared), its peak colour `rgb`.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable, Debug, Default)]
pub struct Spot {
    pub c: [f32; 2],
    pub _pad: [f32; 2],
    pub cov: [f32; 4],
    pub rgb: [f32; 4],
}

/// One hole in a star plate: where its beam lands on the rock and what the optics do there.
pub struct Hole {
    pub p: V3,
    /// the rock's normal there, and the beam's stretch direction along the rock
    n: V3,
    t1: V3,
    t2: V3,
    /// throw (m), the beam's slant (cosine of incidence), the cell lens' fall-off there
    r: f32,
    slant: f32,
    vignette: f32,
}

/// The 32 star cells' axes: the faces of a truncated icosahedron (12 pentagons on the icosahedron's
/// vertices, 20 hexagons on the dodecahedron's).
pub fn cells() -> Vec<V3> {
    let g = (1.0 + 5.0f32.sqrt()) * 0.5;
    let mut v = Vec::with_capacity(32);
    for &(a, b) in &[(1.0, g), (-1.0, g), (1.0, -g), (-1.0, -g)] {
        v.push(norm([0.0, a, b]));
        v.push(norm([a, b, 0.0]));
        v.push(norm([b, 0.0, a]));
    }
    for &x in &[1.0f32, -1.0] {
        for &y in &[1.0f32, -1.0] {
            for &z in &[1.0f32, -1.0] {
                v.push(norm([x, y, z]));
            }
        }
    }
    let ig = 1.0 / g;
    for &(a, b) in &[(g, ig), (-g, ig), (g, -ig), (-g, -ig)] {
        v.push(norm([0.0, a, b]));
        v.push(norm([a, b, 0.0]));
        v.push(norm([b, 0.0, a]));
    }
    v
}

/// How thickly the larvae hang at `p`.
/// The colony follows the rock: thick along the cracks (two wandering families of them) and where the vault
/// meets its walls, thin on the bulges between, none on the bare patches. So the lights draw the ceiling's
/// shape, as a planetarium's outlines draw a constellation.
fn density(p: V3, rng: &mut Rng) -> f32 {
    let c1 = (p[0] * 1.05 + p[2] * 0.33 + (p[2] * 0.47).sin() * 1.6).sin();
    let c2 = (p[2] * 0.82 - p[0] * 0.55 + (p[0] * 0.9 + 1.0).sin() * 1.2).sin();
    let crack = (-(c1 / 0.22).powi(2))
        .exp()
        .max(0.8 * (-(c2 / 0.17).powi(2)).exp());
    let (w, h) = cave::vault(p[2]);
    let edge =
        ((p[0].abs() / w - 0.55) / 0.3).clamp(0.0, 1.0) * (1.0 - (p[1] / h).clamp(0.0, 1.0) * 0.4);
    let bare = (((p[0] * 0.7 + 3.0).sin() * (p[2] * 0.37 + 1.0).sin()) * 3.0 - 1.8).clamp(0.0, 1.0);
    let far = 1.0 - 0.85 * ((p[2] - 9.0) / 14.0).clamp(0.0, 1.0);
    let near = ((p[2] + 3.0) / 3.0).clamp(0.0, 1.0);
    // straight overhead of the boat's course the colony is thickest: the sight the grotto is known for
    let overhead = (-((p[2] - 3.0) / 6.0).powi(2)).exp();
    let base = 0.04 + 0.5 * overhead;
    ((crack * 1.3 + edge * 0.9 + base * rng.unit()) * (1.0 - bare * (1.0 - 0.6 * overhead)))
        .min(1.0)
        * far
        * near
}

pub struct Projector {
    pub holes: Vec<Hole>,
    /// the light the whole dome returns, from every spot (dome.wgsl's floor)
    pub ambient: f32,
}

impl Projector {
    /// The holes, pierced where larvae hang: sampled over the vault, kept as thickly as `density` says.
    pub fn new(seed: u32) -> Projector {
        let mut rng = Rng(seed | 1);
        let axes = cells();
        let mut holes = Vec::with_capacity(HOLES);
        let mut tries = 0;
        while holes.len() < HOLES && tries < HOLES * 40 {
            tries += 1;
            let z = rng.range(-4.0, cave::END_Z - 1.0);
            let phi = rng.range(0.12, std::f32::consts::PI - 0.12);
            let from = [0.0, 0.3, z];
            let d = norm([phi.cos(), phi.sin(), rng.range(-0.05, 0.05)]);
            let Hit::Rock(p) = cave::cast(from, d) else {
                continue;
            };
            if p[1] < 0.35 || rng.unit() > density(p, &mut rng) {
                continue;
            }
            if let Some(h) = Hole::at(p, &axes) {
                holes.push(h);
            }
        }
        Projector {
            holes,
            ambient: 0.0,
        }
    }

    pub fn places(&self) -> Vec<V3> {
        self.holes.iter().map(|h| h.p).collect()
    }
}

impl Hole {
    fn at(p: V3, axes: &[V3]) -> Option<Hole> {
        let beam = sub(p, CENTRE);
        let r = len(beam);
        let d = norm(beam);
        let n = cave::normal(p);
        let slant = dot(d, n).abs().max(0.2);
        let mut t1 = sub(d, mul(n, dot(d, n)));
        if len(t1) < 1e-4 {
            t1 = cross(n, [1.0, 0.0, 0.0]);
        }
        let t1 = norm(t1);
        let t2 = norm(cross(n, t1));
        // the cell whose axis is nearest the beam, and its lens' cos⁴ fall-off
        let c = axes.iter().map(|a| dot(*a, d)).fold(-1.0f32, f32::max);
        if !r.is_finite() || r < 0.2 {
            return None;
        }
        Some(Hole {
            p,
            n,
            t1,
            t2,
            r,
            slant,
            vignette: c.clamp(0.0, 1.0).powi(4),
        })
    }

    /// The spot's size on the rock (one sigma, m) for a hole opened to `glow`.
    fn sigma(&self, glow: f32) -> f32 {
        let hole = HOLE_MIN + (HOLE_MAX - HOLE_MIN) * glow.max(0.0).sqrt();
        let image = hole * self.r / LENS_F;
        let blur = LENS_APERTURE * (self.r - LENS_FOCUS).abs() / LENS_FOCUS;
        0.5 * (image * image + blur * blur).sqrt() + 0.004
    }
}

/// What a frame needs drawn: the spots on the full-size target, the rock's halos on the small one.
#[derive(Default)]
pub struct Frame {
    pub spots: Vec<Spot>,
    pub halos: Vec<Spot>,
}

/// Whether a screen point is beyond the screen by more than `margin` pixels.
fn off(cam: &Camera, c: [f32; 2], margin: f32) -> bool {
    c[0] < -margin || c[1] < -margin || c[0] > cam.cx * 2.0 + margin || c[1] > cam.cy * 2.0 + margin
}

/// A world ellipse (centre, two axis vectors) on the screen as a splat, its total light `e`.
fn splat(cam: &Camera, p: V3, a: V3, b: V3, e: [f32; 3], floor: f32) -> Option<Spot> {
    let (c, _) = cam.project(p)?;
    if off(cam, c, 200.0) {
        return None;
    }
    let (pa, _) = cam.project(add(p, a))?;
    let (pb, _) = cam.project(add(p, b))?;
    let a = [pa[0] - c[0], pa[1] - c[1]];
    let b = [pb[0] - c[0], pb[1] - c[1]];
    flat(c, a, b, e, floor)
}

/// A splat from screen axes: its peak is its light spread over its area, so a pinprick is as bright in sum
/// as the same light spread wide.
fn flat(c: [f32; 2], a: [f32; 2], b: [f32; 2], e: [f32; 3], floor: f32) -> Option<Spot> {
    let sxx = a[0] * a[0] + b[0] * b[0] + floor * floor;
    let syy = a[1] * a[1] + b[1] * b[1] + floor * floor;
    let sxy = a[0] * a[1] + b[0] * b[1];
    let det = (sxx * syy - sxy * sxy).max(1e-6);
    let k = 1.0 / (std::f32::consts::TAU * det.sqrt());
    if !(c[0].is_finite() && c[1].is_finite() && k.is_finite()) || sxx.max(syy) > 4.0e5 {
        return None;
    }
    Some(Spot {
        c,
        _pad: [0.0; 2],
        cov: [sxx, sxy, syy, 0.0],
        rgb: [e[0] * k, e[1] * k, e[2] * k, 0.0],
    })
}

/// Water's reflectance at a ray's cosine to the vertical (Schlick, n = 1.33).
fn fresnel(cos: f32) -> f32 {
    0.02 + 0.98 * (1.0 - cos.clamp(0.0, 1.0)).powi(5)
}

impl Projector {
    /// Works out every spot, halo, snare and midge for this frame, seen from `cam`.
    pub fn frame(&mut self, colony: &Colony, cam: &Camera, water: &Water, t: f32, out: &mut Frame) {
        out.spots.clear();
        out.halos.clear();
        let mut total = 0.0;
        for (h, l) in self.holes.iter().zip(&colony.larvae) {
            let glow = l.glow.max(0.0);
            let flux = glow * h.vignette;
            total += flux;
            if flux < 1e-4 {
                continue;
            }
            let s = h.sigma(glow);
            let to_eye = sub(cam.at, h.p);
            let d2 = dot(to_eye, to_eye).max(0.25);
            let facing = dot(h.n, norm(to_eye)).abs().max(0.25);
            let e = flux * facing * SPOT / d2;
            let col = mul(GLOW, e);
            let (a, b) = (mul(h.t1, s / h.slant), mul(h.t2, s));
            if let Some(sp) = splat(cam, h.p, a, b, col, 0.6) {
                out.spots.push(sp);
            }
            let hr = 0.1 + 0.12 * glow;
            if let Some(sp) = splat(cam, h.p, mul(h.t1, hr), mul(h.t2, hr), mul(col, HALO), 1.0) {
                out.halos.push(sp);
            }
            self.mirror(cam, water, h.p, (a, b), col, t, out);
        }
        self.ambient = total / self.holes.len().max(1) as f32;
        if colony.on[SNARES] {
            snares(colony, cam, water, t, &mut out.spots);
        }
        midges(colony, cam, water, t, &mut out.spots);
    }

    /// A spot's reflection in the stream: seen where the ray to its mirror image meets the water, as strong
    /// as the water reflects there, moved as far as the ripples tilt the mirror.
    #[allow(clippy::too_many_arguments)] // a spot's whole description; a struct would only rename these
    fn mirror(
        &self,
        cam: &Camera,
        water: &Water,
        p: V3,
        (a, b): (V3, V3),
        col: V3,
        t: f32,
        out: &mut Frame,
    ) {
        if let Some((m, a, b, k)) = reflect(cam, water, p, (a, b), t) {
            if let Some(sp) = splat(cam, m, a, b, mul(col, k), 0.7) {
                out.spots.push(sp);
            }
        }
    }
}

/// Where the mirror shows `p` (its virtual image, moved by the ripples' tilt), its axes mirrored, and how much
/// of its light the water returns.
fn reflect(
    cam: &Camera,
    water: &Water,
    p: V3,
    (a, b): (V3, V3),
    t: f32,
) -> Option<(V3, V3, V3, f32)> {
    let m = [p[0], -p[1], p[2]];
    let down = sub(m, cam.at);
    if down[1] >= -1e-3 {
        return None;
    }
    let k = cam.at[1] / -down[1];
    let w = add(cam.at, mul(down, k));
    let cos = (-down[1] / len(down)).abs();
    let s = water.slope(w[0], w[2], t);
    let reach = len(sub(m, w));
    let m = add(m, [2.0 * s[0] * reach, 0.0, 2.0 * s[1] * reach]);
    let flip = |v: V3| [v[0], -v[1], v[2]];
    Some((m, flip(a), flip(b), MIRROR + (1.0 - MIRROR) * fresnel(cos)))
}

/// The snares of the larvae near the eye: each a faint thread and its droplets, lit by the larva above
/// (a droplet glints as brightly as the light it hangs under).
/// Each is drawn twice: as it hangs, and upside down in the stream, where the mirror shows it.
fn snares(colony: &Colony, cam: &Camera, water: &Water, t: f32, out: &mut Vec<Spot>) {
    let none = [0.0; 3];
    for l in &colony.larvae {
        let d = len(sub(l.p, cam.at));
        if d > SNARES_NEAR || l.glow < 0.02 {
            continue;
        }
        let fade = 1.0 - (d / SNARES_NEAR).powi(2);
        let lit = l.glow * fade * BRIGHT * 0.03 / (d * d).max(0.5);
        // four of its threads show: a curtain of a dozen under every light reads as rain
        for k in l.first..l.first + (l.count as u32).min(4) {
            let th = &colony.threads[k as usize];
            let (a, b) = ends(l.p, th, t);
            strand(cam, (a, b), lit, th, d, out);
            if let (Some((ma, _, _, ka)), Some((mb, _, _, _))) = (
                reflect(cam, water, a, (none, none), t),
                reflect(cam, water, b, (none, none), t),
            ) {
                let dm = len(sub(ma, cam.at));
                strand(cam, (ma, mb), lit * ka * (d / dm).powi(2), th, dm, out);
            }
        }
    }
}

/// Where a thread hangs from and to now, swaying.
fn ends(top: V3, th: &crate::colony::Thread, t: f32) -> (V3, V3) {
    let sway =
        (t * 0.6 + th.phase).sin() * 0.01 * th.len + th.shake * (t * 29.0 + th.phase).sin() * 0.012;
    let a = add(top, [th.off[0], -0.003, th.off[1]]);
    (a, add(a, [sway, -th.len, sway * 0.5]))
}

fn hash(a: u32, b: u32) -> f32 {
    let mut x = a.wrapping_mul(0x9E37_79B9) ^ b.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x & 0xFFFF) as f32 / 65535.0
}

/// A thread from `a` (at its larva) to `b`, `d` from the eye: a hair of silk and its droplets.
fn strand(
    cam: &Camera,
    (a, b): (V3, V3),
    lit: f32,
    th: &crate::colony::Thread,
    d: f32,
    out: &mut Vec<Spot>,
) {
    let (Some((pa, _)), Some((pb, _))) = (cam.project(a), cam.project(b)) else {
        return;
    };
    if off(cam, pa, 40.0) && off(cam, pb, 40.0) {
        return;
    }
    let mid = [(pa[0] + pb[0]) * 0.5, (pa[1] + pb[1]) * 0.5];
    let half = [(pb[0] - pa[0]) * 0.5, (pb[1] - pa[1]) * 0.5];
    let hl = (half[0] * half[0] + half[1] * half[1]).sqrt();
    if hl < 0.5 {
        return;
    }
    // the silk itself, a hair of light
    let e = mul(GLOW, lit * hl * 0.004);
    let across = [-half[1] / hl * 0.35, half[0] / hl * 0.35];
    if let Some(s) = flat(mid, mul2(half, 0.6), across, e, 0.0) {
        out.push(s);
    }
    // its droplets, gathered toward the bottom where the silk is fresh, each as faint as the next (a gradient
    // down from the light would read as a comet's tail)
    let beads = ((th.len / 0.04) as u32).clamp(2, 5);
    let id = (th.phase * 1000.0) as u32;
    for i in 0..beads {
        let u = 0.45 + 0.55 * (i as f32 + 0.3 + 0.5 * hash(id, i)) / beads as f32;
        let size = 0.6 + 0.9 * hash(i, id);
        let e = mul(GLOW, lit * size * 0.07);
        let c = [pa[0] + (pb[0] - pa[0]) * u, pa[1] + (pb[1] - pa[1]) * u];
        let r = (0.0012 * size * cam.focal / d).max(0.0);
        if let Some(s) = flat(c, [r, 0.0], [0.0, r], [e[0], e[1] + 0.02 * lit, e[2]], 0.65) {
            out.push(s);
        }
    }
}

fn mul2(a: [f32; 2], k: f32) -> [f32; 2] {
    [a[0] * k, a[1] * k]
}

/// The midges as the planetarium's comet projector throws comets, but tiny: a pale speck and the short trail
/// of where it just was, and their reflections over the water.
fn midges(colony: &Colony, cam: &Camera, water: &Water, t: f32, out: &mut Vec<Spot>) {
    for m in &colony.midges {
        let caught = matches!(m.state, State::Caught { .. });
        let tail = if caught {
            [0.0, 0.004, 0.0]
        } else {
            mul(m.v, -0.015)
        };
        let fade = (m.age / 0.5).min(1.0) * if caught { 0.8 } else { 1.0 };
        let col = [0.5 * fade, 0.8 * fade, 0.85 * fade];
        let d2 = dot(sub(m.p, cam.at), sub(m.p, cam.at)).max(0.3);
        let e = mul(col, BRIGHT * 0.025 / d2);
        let mid = add(m.p, mul(tail, 0.5));
        let half = mul(tail, 0.5);
        let side = mul(norm(cross(tail, cam.f)), 0.0008);
        if let Some(s) = splat(cam, mid, half, side, e, 0.7) {
            out.push(s);
        }
        // a caught midge is a knot on its thread, a speck smaller than the light that lured it
        let (r, k) = if caught { (0.0018, 1.2) } else { (0.0012, 0.8) };
        if let Some(s) = splat(cam, m.p, [r, 0.0, 0.0], [0.0, r, 0.0], mul(e, k), 0.7) {
            out.push(s);
        }
        if let Some((mp, a, b, k)) = reflect(cam, water, m.p, (half, side), t) {
            if let Some(s) = splat(cam, add(mp, [0.0, 0.0, 0.0]), a, b, mul(e, k), 0.7) {
                out.push(s);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thirty_two_cells_spread_over_the_sphere() {
        let c = cells();
        assert_eq!(c.len(), 32);
        for (i, a) in c.iter().enumerate() {
            for b in &c[i + 1..] {
                assert!(dot(*a, *b) < 0.95);
            }
        }
    }

    #[test]
    fn holes_hang_on_the_rock_above_the_water() {
        let p = Projector::new(3);
        assert!(p.holes.len() > HOLES / 2, "{}", p.holes.len());
        for h in &p.holes {
            assert!(h.p[1] > 0.3 && h.vignette > 0.3 && h.r > 0.2);
        }
    }

    #[test]
    fn a_hungry_hole_is_bigger() {
        let p = Projector::new(3);
        let h = &p.holes[0];
        assert!(h.sigma(1.0) > h.sigma(0.05));
    }
}
