//! One drawing: everything in the scene at a moment, drawn with the pen onto a sheet traced over the last
//! (`trace.rs`). The scenery (the far bank's poplars and willows, the sun, the water's ripples, the twig)
//! is drawn again on every sheet as Cohl redrew his, so it boils too.

use crate::evening::{hash, hour_of, smooth, sun, Rng};
use crate::events::{Event, Events, Shade, What, FISH_S, GULL_S};
use crate::glyph::{self, FlyLook};
use crate::swarm::{Form, Kind, Pose, Swarm, CURRENT};
use crate::trace::{Pen, Tracer, Xf};
use crate::view::{View, EYE, FAR_BANK};

/// The figures drawn about twice life size, so a three-centimetre fly reads on a phone (drawn).
pub const G: f64 = 2.2;
const RIPPLES: usize = 64;
/// The wings on the water at the evening's end, as drawn.
const CARPET: usize = 700;

/// The far bank, drawn once an evening: each tree's outline in world metres (x, height), at the bank.
pub struct Bank {
    trees: Vec<Vec<[f64; 2]>>,
    /// The canopy's top along x, sampled every metre from `x0`.
    top: Vec<f64>,
    x0: f64,
}

impl Bank {
    pub fn new(day: u64) -> Bank {
        let mut r = Rng::new(0xBA7C ^ day);
        let x0 = -140.0;
        let mut top = vec![0.0f64; 280];
        let mut trees = Vec::new();
        let mut x = x0;
        while x < 140.0 {
            let poplar = r.f() < 0.3;
            let (w, h) = if poplar {
                (r.range(3.5, 7.0), r.range(16.0, 30.0))
            } else {
                (r.range(9.0, 18.0), r.range(8.0, 17.0))
            };
            // each tree its own: a lean, a crown fuller or thinner, an uneven edge
            let lean = r.range(-0.12, 0.12) * h;
            let full = r.range(0.45, 0.85);
            let (wob, wph) = (r.range(0.03, 0.12), r.range(0.0, 6.3));
            let wf = r.range(9.0, 25.0);
            let mut pts = Vec::with_capacity(16);
            for k in 0..=14 {
                let u = k as f64 / 14.0;
                let a = std::f64::consts::PI * u;
                let bump = 1.0 + wob * (u * wf + wph).sin();
                let rise = a.sin().powf(if poplar { full } else { full + 0.2 }) * bump;
                let px = x + w * 0.5 - w * 0.5 * a.cos() * bump + lean * rise * rise;
                let py = 2.0 + (h - 2.0) * rise;
                pts.push([px, py]);
                let c = ((px - x0) as usize).min(top.len() - 1);
                top[c] = top[c].max(py);
            }
            trees.push(pts);
            x += w * r.range(0.55, 0.85);
        }
        Bank { trees, top, x0 }
    }

    /// The canopy's height (m) at the bank at world x.
    fn top_at(&self, x: f64) -> f64 {
        let i = (x - self.x0).clamp(0.0, (self.top.len() - 1) as f64) as usize;
        let lo = i.saturating_sub(2);
        let hi = (i + 3).min(self.top.len());
        self.top[lo..hi].iter().cloned().fold(0.0, f64::max)
    }
}

/// What a drawing is made from.
pub struct Scene<'a> {
    pub swarm: &'a Swarm,
    pub events: &'a Events,
    pub shade: Shade,
    pub bank: &'a Bank,
    pub view: View,
    pub sigma: f64,
    pub t: f64,
    /// The drawing's number (wings alternate drawing to drawing).
    pub n: u64,
}

/// What the drawing held, for the sound and the fish.
#[derive(Default, Clone, Copy, Debug)]
pub struct Tally {
    pub flying: usize,
    /// Flying within a metre of the water.
    pub low: usize,
    pub high: usize,
    pub spent: usize,
    pub laying: usize,
}

pub fn draw(tr: &mut Tracer, sc: &Scene) -> Tally {
    tr.sheet(sc.n.wrapping_mul(2654435761) ^ 0x1908);
    let hour = hour_of(sc.sigma);
    let (elev, az) = sun(hour);
    far_bank(tr, sc, elev, az);
    water(tr, sc, elev, az);
    stars(tr, sc, elev);
    twig(tr, sc);
    skins(tr, sc);
    splits(tr, sc);
    shade(tr, sc);
    carpet(tr, sc);
    let tally = flies(tr, sc);
    for e in &sc.events.list {
        event(tr, sc, e);
    }
    tally
}

fn far_bank(tr: &mut Tracer, sc: &Scene, elev: f64, az: f64) {
    let v = &sc.view;
    let z = FAR_BANK;
    tr.thing(1, 0.45);
    // the far water's edge and the bank's foot
    let w = v.size[0];
    let y0 = v.project([0.0, 0.0, z]).map_or(v.cy, |p| p.0[1]);
    let y1 = v.project([0.0, 2.0, z]).map_or(v.cy, |p| p.0[1]);
    tr.line(&[
        [-6.0, y0],
        [w * 0.35, y0 + 0.3],
        [w * 0.7, y0 - 0.2],
        [w + 6.0, y0],
    ]);
    tr.line(&[[-6.0, y1], [w * 0.5, y1 - 0.4], [w + 6.0, y1]]);
    for (k, tree) in sc.bank.trees.iter().enumerate() {
        let mut pts = [[0.0; 2]; 15];
        let mut seen = false;
        for (j, p) in tree.iter().enumerate().take(15) {
            pts[j] = v.project([p[0], p[1], z]).map_or([0.0, 0.0], |q| q.0);
            seen |= v.on_screen(pts[j], 10.0);
        }
        if seen {
            tr.thing(100 + k as u64, 0.4);
            tr.line(&pts);
        }
    }
    // the sun, behind the trees as it goes down into them
    if elev < -0.6 {
        return;
    }
    let c = v.sky(elev, az);
    let r = 24.0;
    tr.thing(2, 0.5);
    let canopy = |x: f64| {
        let wx = (x - v.cx) * z / v.f;
        v.project([wx, sc.bank.top_at(wx), z])
            .map_or(v.cy, |q| q.0[1])
    };
    let mut run: Vec<[f64; 2]> = Vec::with_capacity(33);
    for k in 0..=32 {
        let a = std::f64::consts::TAU * k as f64 / 32.0;
        let p = [c[0] + r * a.cos(), c[1] + r * a.sin()];
        if p[1] < canopy(p[0]) - 1.0 {
            run.push(p);
        } else {
            if run.len() > 1 {
                tr.line(&run);
            }
            run.clear();
        }
    }
    if run.len() > 1 {
        tr.line(&run);
    }
    // a cartoonist's sun: short rays, those clear of the trees
    for k in 0..12u64 {
        let a = std::f64::consts::TAU * (k as f64 + 0.25) / 12.0 + 0.04 * (hash(sc.n, k) - 0.5);
        let (sn, cs) = a.sin_cos();
        let p0 = [c[0] + (r + 5.0) * cs, c[1] + (r + 5.0) * sn];
        let p1 = [c[0] + (r + 13.0) * cs, c[1] + (r + 13.0) * sn];
        if p1[1] < canopy(p1[0]) - 1.0 && p0[1] < canopy(p0[0]) - 1.0 {
            tr.thing(40 + k, 0.4);
            tr.line(&[p0, p1]);
        }
    }
}

/// The ripples, drifting with the current, and the sun's road on the water while it is up.
fn water(tr: &mut Tracer, sc: &Scene, elev: f64, az: f64) {
    let v = &sc.view;
    let mut r = Rng::new(0x3A7E2);
    for k in 0..RIPPLES {
        let z = 1.2 + 120.0 * r.f().powf(2.2);
        let span = 1.5 * z;
        let x = (r.f() * span - CURRENT * sc.sigma).rem_euclid(span) - span * 0.5;
        let len = r.range(0.4, 1.0) * (0.08 + z * 0.025);
        let (Some((a, _)), Some((b, _))) = (v.project([x, 0.0, z]), v.project([x + len, 0.0, z]))
        else {
            continue;
        };
        tr.thing(10_000 + k as u64, 0.35);
        tr.line(&[a, [(a[0] + b[0]) * 0.5, a[1] + 0.4], b]);
    }
    let hidden = elev < 0.3;
    if hidden {
        return;
    }
    let c = v.sky(elev, az);
    let gold = smooth(0.0, 6.0, elev);
    for k in 0..15 {
        let u = k as f64 / 14.0;
        let z = 140.0 * (1.0 - u).powf(2.2) + 9.0;
        let y = v.project([0.0, 0.0, z]).map_or(v.cy, |p| p.0[1]);
        let half = (5.0 + 1.2 * v.f / z).min(48.0) * (0.5 + 0.5 * hash(sc.n / 3, k)) * gold;
        let dx = (hash(sc.n / 2, k + 50) - 0.5) * 6.0;
        if half > 1.5 {
            tr.thing(11_000 + k, 0.45);
            tr.line(&[[c[0] - half + dx, y], [c[0] + half + dx, y + 0.3]]);
        }
    }
}

/// The first stars as the light goes.
fn stars(tr: &mut Tracer, sc: &Scene, elev: f64) {
    let n = ((-elev - 1.0) * 6.0).clamp(0.0, 28.0) as u64;
    let v = &sc.view;
    for k in 0..n {
        let x = hash(k, 1) * v.size[0];
        let y = hash(k, 2) * v.cy * 0.75;
        let s = 1.6 + 1.4 * hash(k, 3);
        tr.thing(12_000 + k, 0.3);
        tr.line(&[[x - s, y], [x + s, y]]);
        tr.line(&[[x, y - s], [x, y + s]]);
    }
}

/// The willow twig hanging into the top of the picture, where some of the males come to moult.
fn twig(tr: &mut Tracer, sc: &Scene) {
    // three reeds standing in the shallows by the eye, where the males come to moult
    let v = &sc.view;
    let w = v.size[0];
    let h = v.size[1];
    let sway = 0.004 * (sc.t * 0.7).sin();
    let stems: [([f64; 2], [f64; 2], f64); 3] = [
        ([0.03, 1.02], [0.125 + sway, 0.6], 0.035),
        ([0.0, 1.02], [0.04 + sway, 0.7], 0.02),
        ([0.07, 1.02], [0.2 + sway * 1.5, 0.78], -0.03),
    ];
    for (k, (a, b, bow)) in stems.iter().enumerate() {
        let mut pts = [[0.0; 2]; 7];
        for (j, p) in pts.iter_mut().enumerate() {
            let u = j as f64 / 6.0;
            *p = [
                (a[0] + (b[0] - a[0]) * u + bow * 4.0 * u * (1.0 - u)) * w,
                (a[1] + (b[1] - a[1]) * u) * h,
            ];
        }
        tr.thing(3 + k as u64 * 2, 0.45);
        tr.line(&pts);
        // the stem's other edge, a reed being a narrow tube
        let mut off = [[0.0; 2]; 6];
        for (o, p) in off.iter_mut().zip(&pts) {
            *o = [p[0] + 2.2, p[1]];
        }
        tr.thing(4 + k as u64 * 2, 0.45);
        tr.line(&off);
    }
    // a blade or two, bent over
    let blades = [
        ([0.02, 1.02], [0.06, 0.82], [0.2, 0.76]),
        ([0.09, 1.02], [0.1, 0.88], [0.0, 0.8]),
    ];
    for (k, (a, m, b)) in blades.iter().enumerate() {
        let q = |p: &[f64; 2]| [p[0] * w, p[1] * h];
        tr.thing(20 + k as u64, 0.45);
        tr.line(&[
            q(a),
            q(m),
            q(b),
            [q(m)[0] + 5.0, q(m)[1]],
            [q(a)[0] + 6.0, q(a)[1]],
        ]);
    }
}

/// Each nymph's rising: the rings it makes, the split, the empty skin left floating.
fn splits(tr: &mut Tracer, sc: &Scene) {
    let v = &sc.view;
    for (at, a, i) in sc.swarm.splits(sc.sigma) {
        let Some((c, z)) = v.project(at) else {
            continue;
        };
        if !v.on_screen(c, 40.0) {
            continue;
        }
        let s = v.scale(z);
        for k in 0..1 {
            let ra = (a - k as f64 * 0.6) * 0.12;
            if ra > 0.0 && ra < 0.3 && z > 1.2 {
                tr.thing(0x2_0000_0000 + i as u64 * 4 + k, 0.35);
                let rx = ra * s;
                glyph::ellipse(
                    &mut Pen {
                        t: tr,
                        xf: Xf::facing(c, [1.0, 0.0], 1.0),
                    },
                    rx,
                    rx * (EYE / z).min(0.6),
                );
            }
        }
        let body = 0.03 * G * s;
        if body < 2.0 {
            continue;
        }
        let split = (a / 1.3).min(1.0);
        let female = sc.swarm.flies[i].kind == Kind::Female;
        tr.thing(0x3_0000_0000 + i as u64, (0.1 * body).clamp(0.15, 0.5));
        let dir = if female { [-1.0, 0.0] } else { [1.0, 0.0] };
        glyph::nymph(
            &mut Pen {
                t: tr,
                xf: Xf::facing(c, dir, body * 1.1),
            },
            split,
        );
    }
}

/// The finger's shade: hatching on the water under it, as a pen shades.
fn shade(tr: &mut Tracer, sc: &Scene) {
    let sh = sc.shade;
    if sh.k < 0.05 {
        return;
    }
    let v = &sc.view;
    // a shadow lying on the water: its edge, and the water inside it hatched level, as a draughtsman
    // shades a flat
    let mut edge = [[0.0; 2]; 21];
    let mut ok = true;
    for (k, e) in edge.iter_mut().enumerate() {
        let a = std::f64::consts::TAU * k as f64 / 20.0;
        match v.project([sh.x + sh.r * a.cos(), 0.0, sh.z + sh.r * 0.7 * a.sin()]) {
            Some((p, _)) => *e = p,
            None => ok = false,
        }
    }
    if ok {
        tr.thing(12_999, 0.5);
        tr.line(&edge);
    }
    let n = (12.0 * sh.k) as u64;
    for k in 0..n {
        let u = (k as f64 + 0.5) / 12.0 * 2.0 - 1.0;
        let half = (1.0 - u * u).max(0.0).sqrt() * sh.r * 0.92;
        let z = sh.z + u * sh.r * 0.7;
        let a = v.project([sh.x - half, 0.0, z]);
        let b = v.project([sh.x + half, 0.0, z]);
        if let (Some((a, _)), Some((b, _))) = (a, b) {
            tr.thing(13_000 + k, 0.5);
            tr.line(&[a, b]);
        }
    }
}

/// The river in bloom: the wings of the evening's dead, from up and down the river, lying on the water
/// in their thousands and drifting with it, more of them as the evening goes on (none, if they don't die).
fn carpet(tr: &mut Tracer, sc: &Scene) {
    if !sc.swarm.on[crate::swarm::DIE] {
        return;
    }
    let v = &sc.view;
    let s0 = crate::evening::sigma_of(19.0);
    let s1 = crate::evening::sigma_of(20.9);
    let mut r = Rng::new(0xB1055 ^ sc.swarm.day);
    for k in 0..CARPET {
        let z = 1.6 + 110.0 * r.f().powf(1.7);
        let span = 1.6 * z;
        let x0 = r.f() * span;
        let u = r.f();
        let a = r.f() * std::f64::consts::TAU;
        let since = sc.sigma - (s0 + (s1 - s0) * (k as f64 / CARPET as f64).powf(0.8) + 3.0 * u);
        if since < 0.0 {
            continue;
        }
        let x = (x0 - CURRENT * since).rem_euclid(span) - span * 0.5;
        let Some((c, z)) = v.project([x, 0.0, z]) else {
            continue;
        };
        if !v.on_screen(c, 20.0) {
            continue;
        }
        let body = 0.032 * G * v.scale(z);
        if body < 0.9 {
            continue;
        }
        let bloom = smooth(0.5, 5.0, since);
        let fy = (EYE / z).clamp(0.12, 0.8);
        let fy = fy + (0.45 - fy).max(0.0) * bloom;
        let s = body * (1.0 + 0.5 * bloom);
        let (sn, cs) = a.sin_cos();
        let xf = Xf {
            at: c,
            d: [s * cs, -s * sn * fy],
            n: [-s * sn, -s * cs * fy],
        };
        tr.thing(0x5_0000_0000 + k as u64, (0.08 * body).clamp(0.12, 0.4));
        if body < 2.5 {
            tr.line(&[[c[0] - s, c[1]], [c[0] + s, c[1]]]);
        } else {
            glyph::spent(&mut Pen { t: tr, xf }, bloom, 1.4);
        }
    }
}

fn flies(tr: &mut Tracer, sc: &Scene) -> Tally {
    let mut tally = Tally::default();
    let v = &sc.view;
    for i in 0..sc.swarm.flies.len() {
        let Some(pose) = sc.swarm.pose(i, sc.sigma, v) else {
            continue;
        };
        let upstream = matches!(pose.kind, Kind::Passer | Kind::Female) && pose.p[1] > 2.0;
        let (p, held) = sc.shade.bend(i, pose.p, pose.form, upstream);
        let pose = Pose {
            p,
            laying: pose.laying.or(held),
            ..pose
        };
        match pose.form {
            Form::Flying { .. } => {
                tally.flying += 1;
                if pose.p[1] < 1.0 {
                    tally.low += 1;
                } else {
                    tally.high += 1;
                }
            }
            Form::Spent { .. } => tally.spent += 1,
            _ => {}
        }
        if pose.laying.is_some() {
            tally.laying += 1;
        }
        draw_fly(tr, sc, i, &pose);
    }
    tally
}

fn draw_fly(tr: &mut Tracer, sc: &Scene, i: usize, pose: &Pose) {
    let v = &sc.view;
    let Some((c, z)) = v.project(pose.p) else {
        return;
    };
    if !v.on_screen(c, 80.0) || z < 0.45 {
        return;
    }
    let female = pose.kind != Kind::Male;
    let body = (if female { 0.034 } else { 0.03 } * G * v.scale(z)).min(60.0);
    match pose.form {
        Form::Spent { bloom } => spent_fly(tr, (c, z), body, i, bloom, female),
        Form::Moulting(u) => moulting(tr, c, body, u, fly_key(i)),
        Form::Split(_) => {}
        Form::Flying { adult } => flying(tr, sc, i, pose, c, body, adult),
    }
}

fn fly_key(i: usize) -> u64 {
    0x1_0000_0000 + i as u64 * 8
}

/// A dead fly lying on the water, opening into a blossom.
fn spent_fly(
    tr: &mut Tracer,
    (c, z): ([f64; 2], f64),
    body: f64,
    i: usize,
    bloom: f64,
    female: bool,
) {
    let a = hash(i as u64, 11) * std::f64::consts::TAU;
    let fy = (EYE / z).clamp(0.12, 0.8);
    let fy = fy + (0.45 - fy).max(0.0) * bloom;
    let s = body * (1.0 + 0.5 * bloom);
    let (sn, cs) = a.sin_cos();
    let xf = Xf {
        at: c,
        d: [s * cs, -s * sn * fy],
        n: [-s * sn, -s * cs * fy],
    };
    tr.thing(fly_key(i) + 5, (0.08 * body).clamp(0.12, 0.45));
    if body > 1.2 {
        glyph::spent(
            &mut Pen { t: tr, xf },
            bloom,
            if female { 1.0 } else { 1.8 },
        );
    }
}

/// How long a flying fly's tails are drawn (body lengths).
fn tails_of(female: bool, adult: bool, flower: bool) -> f64 {
    match (female, adult) {
        (true, _) => 0.9,
        // in the flower the tails trail in close behind (and keep the flower readable)
        (false, _) if flower => 0.8,
        // the male's tails 6–8 cm to his 3 cm body (SOURCES.md); the subimago's 60% of it
        (false, true) => 2.2,
        (false, false) => 1.3,
    }
}

/// How much of a fly is drawn at this size: 0 a tick, 1 small, 2 whole (a flower's always whole).
fn lod_of(body: f64, flower: bool) -> u64 {
    if body < 2.6 {
        0
    } else if body < 5.5 && !(flower && body >= 3.0) {
        1
    } else {
        2
    }
}

/// A fly in the air, facing its way, drawn as much as its size allows.
fn flying(tr: &mut Tracer, sc: &Scene, i: usize, pose: &Pose, c: [f64; 2], body: f64, adult: bool) {
    let key = fly_key(i);
    let female = pose.kind != Kind::Male;
    let dir = heading(sc, i, c, pose);
    let beat = ((sc.n + i as u64) % 3) as f64 * 0.27;
    let flower = pose.turn.is_some();
    let tails = tails_of(female, adult, flower);
    let lod = lod_of(body, flower);
    // the female at a flower's heart drawn larger, and gone over twice, so the ring reads round her
    let heart = flower && female;
    let body = if heart { body * 1.35 } else { body };
    tr.thing(key + lod, (0.025 * body).clamp(0.12, 0.3));
    let mut pen = Pen {
        t: tr,
        xf: Xf::facing(c, dir, body),
    };
    if heart && lod == 2 {
        glyph::fly(
            &mut pen,
            FlyLook {
                beat,
                tails,
                dull: true,
                open: 1.0,
                sway: 0.0,
            },
        );
        pen.t.thing(key + 3, 0.2);
    }
    match lod {
        0 => glyph::fly_tick(
            &mut Pen {
                t: pen.t,
                xf: Xf::facing(c, dir, body.max(2.4)),
            },
            beat,
        ),
        1 => glyph::fly_small(&mut pen, beat, tails * 0.8),
        _ => glyph::fly(
            &mut pen,
            FlyLook {
                beat,
                tails,
                dull: !adult,
                open: 1.0,
                sway: 0.25 * (sc.t * 3.0 + i as f64).sin(),
            },
        ),
    }
    if let Some(u) = pose.laying {
        eggs(tr, c, body, u, key + 4, dir);
    }
}

/// Which way a fly faces on the page: along its flight (a moment ago to now), or into its flower.
fn heading(sc: &Scene, i: usize, c: [f64; 2], pose: &Pose) -> [f64; 2] {
    if let Some(turn) = pose.turn {
        return [turn.cos(), -turn.sin()];
    }
    let v = &sc.view;
    let before = sc
        .swarm
        .pose(i, sc.sigma - 0.12, v)
        .and_then(|p| v.project(p.p));
    let d = match before {
        Some((b, _)) => [c[0] - b[0], c[1] - b[1]],
        None => [1.0, 0.0],
    };
    let l = d[0].hypot(d[1]);
    if l < 0.05 {
        return if hash(i as u64, 5) < 0.5 {
            [1.0, 0.0]
        } else {
            [-1.0, 0.0]
        };
    }
    // a mayfly flies nearly level: its body tilts at most so far
    let ang = d[1].atan2(d[0].abs()).clamp(-0.3, 0.3);
    [ang.cos() * d[0].signum(), ang.sin()]
}

/// A male on the twig: the subimago hanging, splitting, the adult pulling out and away from his old skin.
fn moulting(tr: &mut Tracer, c: [f64; 2], body: f64, u: f64, key: u64) {
    // the adult working forward and up out of the old skin (the skin itself is drawn by `skins`)
    let out = [c[0] + body * 0.15 * u, c[1] - body * 0.8 * u];
    tr.thing(key + 7, 0.3);
    let look = FlyLook {
        beat: 0.0,
        tails: 1.4 + 0.9 * u,
        dull: false,
        open: u,
        sway: 0.0,
    };
    glyph::fly(
        &mut Pen {
            t: tr,
            xf: Xf::facing(out, [0.24, -0.97], body),
        },
        look,
    );
}

/// The empty skins perched on the twig: the subimago's shape, wings up, left behind.
fn skins(tr: &mut Tracer, sc: &Scene) {
    let v = &sc.view;
    for (i, at) in sc.swarm.skins(sc.sigma, v) {
        let Some((c, z)) = v.project(at) else {
            continue;
        };
        let body = 0.03 * G * v.scale(z);
        tr.thing(0x6_0000_0000 + i as u64, 0.3);
        let look = FlyLook {
            beat: 0.0,
            tails: 1.4,
            dull: true,
            open: 1.0,
            sway: 0.0,
        };
        glyph::fly(
            &mut Pen {
                t: tr,
                xf: Xf::facing(c, [0.2, -0.98], body),
            },
            look,
        );
    }
}

/// Eggs dropping from her into the river.
fn eggs(tr: &mut Tracer, c: [f64; 2], body: f64, u: f64, key: u64, dir: [f64; 2]) {
    let tail = [c[0] - dir[0] * body * 0.5, c[1] + body * 0.15];
    for k in 0..5 {
        let f = ((u * 3.0 + k as f64 * 0.2) % 1.0) * body * 2.5;
        let p = [tail[0] + (k as f64 - 2.0) * 0.6, tail[1] + f];
        tr.thing(key * 8 + k, 0.2);
        tr.line(&[p, [p[0] + 0.5, p[1] + 0.6]]);
    }
}

fn event(tr: &mut Tracer, sc: &Scene, e: &Event) {
    let v = &sc.view;
    let key = 0x4_0000_0000 + e.key * 16;
    // the rings: where the fish broke the water and where it went back in
    let rings: &[(f64, f64)] = match e.what {
        What::Fish => &[(0.0, -1.0), (0.85, 1.0)],
        What::Plop => &[(0.0, 0.0)],
        What::Gull => &[],
    };
    for (k, (at, side)) in rings.iter().enumerate() {
        let a = e.age(sc.t) - at * FISH_S;
        let Some((c, z)) = v.project([e.at[0] + side * e.dir * 0.3, 0.0, e.at[2]]) else {
            continue;
        };
        for j in 0..2 {
            let ra = (a - j as f64 * 0.4) * 0.22;
            if ra > 0.01 && ra < 0.55 {
                tr.thing(key + k as u64 * 4 + j, 0.4);
                let rx = ra * v.scale(z);
                glyph::ellipse(
                    &mut Pen {
                        t: tr,
                        xf: Xf::facing(c, [1.0, 0.0], 1.0),
                    },
                    rx,
                    rx * (EYE / z).min(0.6),
                );
            }
        }
    }
    match e.what {
        What::Fish => {
            let u = e.leap(sc.t);
            if (0.0..=1.0).contains(&u) {
                let (p, slope) = e.fish_at(u);
                if let Some((c, z)) = v.project(p) {
                    let s = 0.55 * v.scale(z);
                    let dir = [e.dir * slope.cos(), -slope.sin()];
                    tr.thing(key + 12, 0.5);
                    let open = if u < 0.46 { smooth(0.1, 0.4, u) } else { 0.0 };
                    glyph::fish(
                        &mut Pen {
                            t: tr,
                            xf: Xf::facing(c, dir, s),
                        },
                        open,
                        (u * 9.0).sin(),
                    );
                }
            }
        }
        What::Gull => {
            let u = e.age(sc.t) / GULL_S;
            if let Some((c, z)) = v.project(e.gull_at(u)) {
                let s = 0.55 * v.scale(z);
                tr.thing(key + 13, 0.5);
                let stroke = ((sc.n % 4) as f64 / 3.0).min(1.0);
                glyph::gull(
                    &mut Pen {
                        t: tr,
                        xf: Xf::facing(c, [-e.dir, 0.0], s),
                    },
                    stroke,
                );
            }
        }
        What::Plop => {}
    }
}
