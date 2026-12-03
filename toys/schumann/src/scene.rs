//! The display list of one refresh, in the order the beam draws it: the limb, the graticule, the coast and
//! borders (blue where it is day, pink where it is night), the dashed terminator, the cavity's rings, the
//! storm cells, the flashes, the tweeks and whistlers, and under the globe the cavity's spectrum as one trace.
//! Each segment carries the beam's colour and intensity; the beam (`beam.rs`) does the rest.

use crate::beam::List;
use crate::earth::{add, cross, dot, norm, Earth, Kind, View};
use crate::sky::{Sky, BINS, F0, F1, MODES};

/// I Saw the TV Glow's colours, as the guns are driven: electric blue, magenta, violet, and white-hot.
pub const BLUE: [f32; 3] = [0.30, 0.62, 1.0];
pub const PINK: [f32; 3] = [1.0, 0.25, 0.72];
pub const VIOLET: [f32; 3] = [0.45, 0.28, 0.85];
pub const WHITE: [f32; 3] = [0.92, 0.95, 1.0];

/// Where the trace lies (points): left, right, its baseline and its height.
#[derive(Clone, Copy)]
pub struct Trace {
    pub x0: f32,
    pub x1: f32,
    pub base: f32,
    pub h: f32,
}

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A small hash to 0..1.
pub fn h01(x: u64) -> f32 {
    let mut v = x.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x85EB_CA6B_27D4_EB2F;
    v ^= v >> 31;
    v = v.wrapping_mul(0x2C1B_3C6D_94D0_49BB);
    v ^= v >> 29;
    (v >> 40) as f32 / (1u64 << 24) as f32
}

pub struct Frame<'a> {
    pub earth: &'a Earth,
    pub sky: &'a Sky,
    pub view: View,
    pub sun: [f32; 3],
    pub t: f64,
    pub trace: Trace,
    pub cavity: bool,
}

pub fn build(list: &mut List, f: &Frame) {
    list.clear();
    limb(list, f);
    globe_lines(list, f);
    terminator(list, f);
    if f.cavity {
        rings(list, f);
    }
    cells(list, f);
    storms(list, f);
    flashes(list, f);
    tweeks(list, f);
    whistlers(list, f);
    trace(list, f);
}

fn limb(list: &mut List, f: &Frame) {
    // drawn as the generators drew a circle, a polygon of chords; the beam slows into each corner and
    // the corner burns a little brighter than the chord, which is all the rim's glow there is
    let n = 72;
    let c = f.view.c;
    let r = f.view.r;
    let pt = |k: usize| {
        let a = k as f32 / n as f32 * std::f32::consts::TAU;
        [c[0] + r * a.cos(), c[1] + r * a.sin()]
    };
    for k in 0..n {
        list.seg(pt(k), pt(k + 1), PINK, 0.7);
        list.seg(pt(k), pt(k), mix(PINK, WHITE, 0.3), 0.4);
    }
}

/// The coast, borders and graticule. Nothing glows round them but what the beam lays down: where lines
/// bunch (a crowded coast, the lines crowding toward the limb) the face is lit more, and the face's own
/// spreading of its brightest light (`beam.wgsl`) does the rest.
fn globe_lines(list: &mut List, f: &Frame) {
    for line in &f.earth.lines {
        let (base, z0) = match line.kind {
            Kind::Coast => (BLUE, 1.2),
            Kind::Border => (BLUE, 0.32),
            Kind::Graticule => (VIOLET, 0.34),
        };
        let mut prev: Option<([f32; 2], f32, [f32; 3])> = None;
        for &p in &line.pts {
            let (s, d) = f.view.project(p);
            if d <= 0.02 {
                prev = None;
                continue;
            }
            let lit = dot(p, f.sun);
            let night = smooth(0.06, -0.06, lit);
            let col = match line.kind {
                Kind::Graticule => mix(VIOLET, [0.62, 0.26, 0.80], night),
                _ => mix(base, PINK, night),
            };
            if let Some((a, da, ca)) = prev {
                // a line toward the limb a little dimmer, as the beam crosses it faster on a curved face
                let z = z0 * (0.62 + 0.38 * (da.min(d)).sqrt());
                list.seg(a, s, mix(ca, col, 0.5), z);
            }
            prev = Some((s, d, col));
        }
    }
}

/// The sunset line: the great circle where the sun is on the horizon, dashed.
fn terminator(list: &mut List, f: &Frame) {
    let s = f.sun;
    let u = norm(cross(s, [0.0, 0.0, 1.0]));
    let v = cross(s, u);
    let n = 96;
    for k in (0..n).step_by(2) {
        let pa = circle(u, v, k as f32 / n as f32);
        let pb = circle(u, v, (k as f32 + 1.0) / n as f32);
        let (a, da) = f.view.project(pa);
        let (b, db) = f.view.project(pb);
        if da > 0.03 && db > 0.03 {
            list.seg(a, b, mix(PINK, WHITE, 0.35), 0.75);
        }
    }
}

fn circle(u: [f32; 3], v: [f32; 3], turn: f32) -> [f32; 3] {
    let a = turn * std::f32::consts::TAU;
    add([u[0] * a.cos(), u[1] * a.cos(), u[2] * a.cos()], v, a.sin())
}

/// Each big flash's ring: the small circle at the angle its pulse has run.
fn rings(list: &mut List, f: &Frame) {
    for r in &f.sky.rings {
        let (ang, amp) = Sky::ring_at(r, f.t);
        if amp < 0.02 {
            continue;
        }
        // its energy spread round a longer circle the farther it has run
        let z = amp * (0.35 / (0.35 + ang.sin())).sqrt() * 2.4;
        let e = norm(cross([0.0, 0.0, 1.0], r.p));
        let e = if dot(e, e) < 0.5 { [1.0, 0.0, 0.0] } else { e };
        let n = cross(r.p, e);
        let (sa, ca) = ang.sin_cos();
        let m = (24.0 + 72.0 * sa) as usize;
        let mut prev: Option<[f32; 2]> = None;
        let mut glow_from: Option<[f32; 2]> = None;
        for k in 0..=m {
            let a = k as f32 / m as f32 * std::f32::consts::TAU;
            let q = add(
                [r.p[0] * ca, r.p[1] * ca, r.p[2] * ca],
                add([e[0] * a.cos(), e[1] * a.cos(), e[2] * a.cos()], n, a.sin()),
                sa,
            );
            let (s, d) = f.view.project(q);
            if d <= 0.0 {
                prev = None;
                glow_from = None;
                continue;
            }
            if let Some(p) = prev {
                let col = mix(PINK, WHITE, 0.2 + 0.35 * amp);
                list.seg(p, s, col, z);
                if k % 3 == 0 {
                    if let Some(g) = glow_from {
                        list.glow(g, s, PINK, z * 0.9);
                    }
                    glow_from = Some(s);
                }
            }
            prev = Some(s);
        }
    }
}

/// A brewing storm cell: its anvil's outline, a few turning loops, wider as it grows.
fn cells(list: &mut List, f: &Frame) {
    for (i, c) in f.sky.cells.iter().enumerate() {
        let (centre, d) = f.view.project(c.p);
        if d <= 0.05 {
            continue;
        }
        let e = c.energy.clamp(0.0, 1.0);
        let px = f.view.r * 0.055 * (0.4 + e) * d.sqrt();
        let spin = (f.t - c.born) as f32 * 0.8;
        for ring in 0..3 {
            let rr = px * (0.55 + 0.35 * ring as f32);
            let n = 18;
            let mut prev = None;
            for k in 0..=n {
                let a =
                    k as f32 / n as f32 * std::f32::consts::TAU + spin * (1.0 + ring as f32 * 0.3);
                let wob = 1.0 + 0.18 * (a * 3.0 + i as f32 + ring as f32 * 2.0).sin();
                let s = [
                    centre[0] + rr * wob * a.cos(),
                    centre[1] + rr * wob * a.sin() * 0.8,
                ];
                if let Some(p) = prev {
                    list.seg(p, s, mix(VIOLET, WHITE, 0.3), 0.35 + 0.4 * e);
                }
                prev = Some(s);
            }
        }
    }
}

/// The storms themselves: each a little crooked mark flickering as its cloud lights from inside (most
/// flashes never leave the cloud), brighter while the storm is at its height.
fn storms(list: &mut List, f: &Frame) {
    let tick = (f.t * 14.0).floor() as u64;
    for st in &f.sky.storms {
        let (c, d) = f.view.project(st.p);
        if d <= 0.05 {
            continue;
        }
        let lvl = st.level(f.t) as f32;
        let seed = st.born.to_bits() ^ (st.p[0].to_bits() as u64) << 20;
        let lit = h01(seed ^ tick.wrapping_mul(0x9E37));
        let z = lvl * (0.3 + if lit > 0.7 { 0.8 } else { 0.0 }) * (0.4 + 0.6 * d);
        if z < 0.03 {
            continue;
        }
        let scale = f.view.r / 150.0 * (0.4 + 0.6 * d);
        let mut a = h01(seed ^ 5) * std::f32::consts::TAU;
        let mut p = c;
        for k in 0..2 {
            a += (h01(seed ^ (k + 9)) - 0.5) * 2.2;
            let l = scale * (2.0 + 2.5 * h01(seed ^ (k + 17)));
            let q = [p[0] + l * a.cos(), p[1] + l * a.sin()];
            list.seg(p, q, mix(BLUE, WHITE, 0.6), z);
            p = q;
        }
    }
}

/// A flash: a crooked channel where it fell, burnt white-hot down its middle while its strokes last, the
/// glass round it lit, and then the phosphor's slower afterglow on the channel as it dies.
fn flashes(list: &mut List, f: &Frame) {
    for fl in &f.sky.flashes {
        let (c, d) = f.view.project(fl.p);
        if d <= 0.0 {
            continue;
        }
        let age = (f.t - fl.born) as f32;
        let flick = flicker(fl.seed, age);
        let touched = fl.power > 1.5;
        // a touch's afterglow lasts as long as its ring runs; the world's own fade sooner
        let tau = if touched { 0.9 } else { 0.4 };
        let after = (-age / tau).exp() * smooth(0.0, 0.05, age);
        let lean = 0.5 + 0.5 * d;
        let z = 1.6 * fl.power * flick * lean;
        let za = 0.5 * fl.power.min(2.0) * after * lean;
        if z < 0.02 && za < 0.02 {
            continue;
        }
        let (size, steps) = if touched {
            (3.2, 7)
        } else if fl.big {
            (2.0, 5)
        } else {
            (1.2, 3)
        };
        let scale = f.view.r / 120.0 * size * (0.45 + 0.55 * d);
        let path = channel(fl.seed, c, scale, steps, touched);
        let hot = mix(BLUE, WHITE, 0.7);
        let ember = mix(PINK, VIOLET, 0.35);
        for &(p, q, w) in &path {
            // the afterglow first, then the stroke over it and the white core down its middle
            list.seg(p, q, ember, za * w);
            list.seg(p, q, hot, z * w);
            list.seg(p, q, WHITE, z * w * 0.7);
            list.glow(p, q, BLUE, z * w * 1.6);
        }
        // the beam parked at the foot burns a spot, and the glass round it lights
        let foot = if fl.big { 2.6 } else { 1.4 };
        list.seg(c, c, WHITE, z * foot);
        list.bloom(c, scale * 10.0, mix(BLUE, WHITE, 0.5), z * 0.35);
        list.bloom(c, scale * 4.0, ember, za * 0.25);
        if touched {
            // the touch's own: a white-hot core that cools through the afterglow
            list.seg(c, c, WHITE, 2.5 * za);
            list.bloom(c, scale * 2.2, WHITE, 0.5 * z + 0.6 * za);
        }
    }
}

/// How bright a flash is `age` seconds in: a few return strokes down one channel, tens of milliseconds apart.
fn flicker(seed: u64, age: f32) -> f32 {
    let strokes = 1 + (h01(seed ^ 3) * 3.6) as u64;
    let mut flick = 0.0f32;
    let mut at = 0.0f32;
    for k in 0..strokes {
        if age >= at {
            flick += (-(age - at) / 0.08).exp() * if k == 0 { 1.0 } else { 0.7 };
        }
        at += 0.05 + 0.14 * h01(seed ^ (k + 11));
    }
    flick.min(1.4)
}

/// A flash's channel from its foot: `steps` crooked pieces (and a fork for a touch's own bolt), each with
/// its share of the light.
fn channel(
    seed: u64,
    c: [f32; 2],
    scale: f32,
    steps: usize,
    fork: bool,
) -> Vec<([f32; 2], [f32; 2], f32)> {
    let mut out = Vec::with_capacity(steps + 1);
    let mut a = h01(seed ^ 1) * std::f32::consts::TAU;
    let mut p = c;
    for k in 0..steps {
        a += (h01(seed ^ (k as u64 + 7)) - 0.5) * 1.8;
        let l = scale * (2.5 + 4.0 * h01(seed ^ (k as u64 + 31)));
        let q = [p[0] + l * a.cos(), p[1] + l * a.sin()];
        // the channel thins toward its tip
        out.push((p, q, 1.0 - 0.4 * k as f32 / steps as f32));
        if fork && k == 2 {
            let b = a + 0.9 * if h01(seed ^ 77) > 0.5 { 1.0 } else { -1.0 };
            let r = [q[0] + l * 1.3 * b.cos(), q[1] + l * 1.3 * b.sin()];
            out.push((q, r, 0.6));
        }
        p = q;
    }
    out
}

/// A tweek: the pulse hopping between the ground and the night's high ionosphere (drawn lifted far higher
/// than its ~90 km, so it shows). Seen from above, a hop's rise is lost, so each hop also swings aside
/// along the ground: on the globe's face it is a zigzag running out from the flash, at the limb a row of
/// arches.
fn tweeks(list: &mut List, f: &Frame) {
    const LIFT: f32 = 0.045;
    const SWING: f32 = 0.022;
    for w in &f.sky.tweeks {
        let age = (f.t - w.born) as f32;
        let run = (age / 0.3).min(1.0);
        let fade = if age < 0.3 {
            1.0
        } else {
            (-(age - 0.3) / 0.22).exp()
        };
        let side = norm(cross(w.p, w.dir));
        let hops = 7;
        let mut prev: Option<[f32; 2]> = None;
        let steps = (hops as f32 * 2.0 * run).ceil() as usize;
        let col = mix(PINK, WHITE, 0.25);
        for k in 0..=steps {
            let x = k as f32 / (hops as f32 * 2.0) * w.reach;
            let top = k % 2 == 1;
            let up = if top { 1.0 + LIFT } else { 1.0 };
            let q = add(
                [w.p[0] * x.cos(), w.p[1] * x.cos(), w.p[2] * x.cos()],
                w.dir,
                x.sin(),
            );
            // the first point is the flash itself, on its own line
            let swing = match (k, top) {
                (0, _) => 0.0,
                (_, true) => SWING,
                _ => -SWING,
            };
            let q = add(q, side, swing);
            let q = [q[0] * up, q[1] * up, q[2] * up];
            if f.view.hidden(q) {
                prev = None;
                continue;
            }
            let (s, _) = f.view.project(q);
            if let Some(p) = prev {
                list.seg(p, s, col, 0.95 * fade);
                list.glow(p, s, PINK, 0.6 * fade);
            }
            prev = Some(s);
        }
    }
}

/// A whistler: a dot running out along the Earth's field line from the flash's hemisphere to the other,
/// a dashed trail behind it (the field drawn as a dipole on the axis).
fn whistlers(list: &mut List, f: &Frame) {
    for w in &f.sky.whistlers {
        let age = (f.t - w.born) as f32;
        let run = (age / w.trip).min(1.0);
        let fade = if age < w.trip {
            1.0
        } else {
            (-(age - w.trip) / 0.45).exp()
        };
        let l = 1.0 / w.lat.cos().powi(2);
        let n = 64;
        let upto = (run * n as f32) as usize;
        let at = |k: usize| {
            let lam = w.lat - 2.0 * w.lat * k as f32 / n as f32;
            let r = l * lam.cos().powi(2);
            [
                r * lam.cos() * w.lon.cos(),
                r * lam.cos() * w.lon.sin(),
                r * lam.sin(),
            ]
        };
        for k in 0..upto.min(n) {
            if k % 2 == 1 {
                continue;
            }
            let (pa, pb) = (at(k), at(k + 1));
            if f.view.hidden(pa) || f.view.hidden(pb) {
                continue;
            }
            let (a, _) = f.view.project(pa);
            let (b, _) = f.view.project(pb);
            let tail = 0.35 + 0.65 * (k as f32 / upto.max(1) as f32);
            list.seg(a, b, mix(PINK, WHITE, 0.2), 0.7 * fade * tail);
        }
        if run < 1.0 {
            let head = at(upto.min(n));
            if !f.view.hidden(head) {
                let (s, _) = f.view.project(head);
                list.seg(s, s, WHITE, 2.2);
            }
        }
    }
}

/// The cavity's spectrum as one beam trace, with a tick at each mode on its baseline.
fn trace(list: &mut List, f: &Frame) {
    let t = f.trace;
    let sp = &f.sky.spectrum;
    let x = |b: usize| t.x0 + (t.x1 - t.x0) * b as f32 / (BINS - 1) as f32;
    // power to height: a square root, so the overtones show beside the first
    let y = |v: f32| t.base - t.h * ((v.max(0.0) / 2.2).sqrt() - 0.27).clamp(0.0, 1.1);
    for b in 0..BINS - 1 {
        let (a, c) = ([x(b), y(sp[b])], [x(b + 1), y(sp[b + 1])]);
        list.seg(a, c, mix(PINK, WHITE, 0.55), 0.95);
        if b % 3 == 0 {
            let e = (b + 3).min(BINS - 1);
            list.glow(a, [x(e), y(sp[e])], PINK, 0.5);
        }
    }
    let base = t.base + 3.0;
    list.seg([t.x0, base], [t.x1, base], VIOLET, 0.4);
    for m in MODES {
        let xm = t.x0 + (t.x1 - t.x0) * (m - F0) / (F1 - F0);
        list.seg([xm, base], [xm, base + 4.0], VIOLET, 0.5);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sky::{self, Rules, Sky};
    use crate::sound::Radio;

    /// What a frame's display list costs on the CPU (run with `--ignored --nocapture`).
    #[test]
    #[ignore]
    fn list_cost() {
        let earth = Earth::load();
        let mut sky = Sky::new(&earth);
        let radio = Radio::default();
        let on = Rules {
            cavity: true,
            sun: true,
            night: true,
        };
        for k in 0..120 {
            sky.step(
                k as f64 / 60.0,
                1.0 / 60.0,
                14.0,
                on,
                [1.0, 0.0, 0.0],
                &radio,
            );
        }
        let mut list = List::default();
        let trace = Trace {
            x0: 50.0,
            x1: 340.0,
            base: 760.0,
            h: 80.0,
        };
        let n = 600;
        let start = std::time::Instant::now();
        for k in 0..n {
            let f = Frame {
                earth: &earth,
                sky: &sky,
                view: View::new(22.0 + k as f64 * 0.1, 4.0, [196.0, 357.0], 169.0),
                sun: sky::sun(14.0),
                t: 2.0,
                trace,
                cavity: true,
            };
            build(&mut list, &f);
        }
        let ms = start.elapsed().as_secs_f64() * 1000.0 / n as f64;
        println!(
            "display list: {ms:.3} ms a frame, {} segments, {} glows, a pass {:.1} ms",
            list.segs.len(),
            list.halo.len(),
            list.period() * 1000.0
        );
    }
}
