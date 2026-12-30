//! A drawing of the run as the rider's camera sees it, laid in sand on the light table: what the table
//! shows through the sand is what is painted here (white the bare glass, black the sand at its deepest,
//! a colour where the sand is tinted). The ice is swept almost bare, the banks shaded with a thin film,
//! their lips heaped dark; the larches and stone pines of the valley and the mountains beyond in deep
//! sand; the rider a black figure, the toboggan in its player's tinted sand.

use crate::eye::{frame, ice, lip, on_run, Eye};
use crate::places::{View, Watcher};
use crate::run::{Course, BRIDGES, CORNERS, END, FLOOR, LENGTH, SHUTTLECOCK};
use toy_kit::paint::Painter;

/// Black sand, the snow and the ice as the light comes through.
pub const DARK: f32 = 0.1;
const SNOW: f32 = 0.96;
const ICE: f32 = 0.9;
/// Hay, in tinted sand.
pub const HAY: [f32; 3] = [0.86, 0.66, 0.32];
/// How far ahead the run is drawn (m).
const FAR: f64 = 190.0;

pub fn grey(t: f32) -> [f32; 4] {
    [t, t, t, 1.0]
}
pub fn tint(c: [f32; 3], k: f32) -> [f32; 4] {
    [c[0] * k, c[1] * k, c[2] * k, 1.0]
}

/// A small seeded generator (the scenery's placing, the grains of spray).
pub struct Rng(u64);
impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    pub fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// A tree beside the run: where (m along, m across), how tall, and its shape.
#[derive(Clone, Copy)]
struct Tree {
    s: f64,
    u: f64,
    tall: f64,
    larch: bool,
}

/// What stands beside the run, placed once.
pub struct Scenery {
    trees: Vec<Tree>,
    /// the hay heaped outside Shuttlecock (m along, m out from the lip), and the people watching
    hay: Vec<[f64; 2]>,
    people: Vec<Watcher>,
    /// one slice of the run: each of its points on the sheet, and how far ahead
    slices: Vec<(f64, [Option<[f32; 2]>; NP])>,
}

/// The points of a slice across the run, left to right: far snow, lip, the bank's curve, the floor's
/// edge; then the same mirrored.
const NP: usize = 12;
const BANK_STEPS: [f64; 4] = [90.0, 62.0, 34.0, 0.0];

fn across(c: &Course, s: f64) -> [(f64, f64); NP] {
    let b = c.banks(s);
    let mut out = [(0.0, 0.0); NP];
    out[0] = (-(FLOOR + b[0]) - 9.0, b[0] + 0.1);
    out[NP - 1] = (FLOOR + b[1] + 9.0, b[1] + 0.1);
    out[1] = (-(FLOOR + b[0]) - 0.35, b[0] + 0.05);
    out[NP - 2] = (FLOOR + b[1] + 0.35, b[1] + 0.05);
    for (k, a) in BANK_STEPS.iter().enumerate() {
        let a = a.to_radians();
        out[2 + k] = (-(FLOOR + b[0] * a.sin()), b[0] * (1.0 - a.cos()));
        out[NP - 3 - k] = (FLOOR + b[1] * a.sin(), b[1] * (1.0 - a.cos()));
    }
    out
}

impl Scenery {
    pub fn new() -> Scenery {
        let mut r = Rng::new(0x00C2_E57A);
        let mut trees = Vec::new();
        let mut s = -20.0;
        while s < END + 200.0 {
            // the open slope under the village, the larch wood close round the long straight to Scylla
            let (odds, close) = if s < 190.0 {
                (0.22, 14.0)
            } else if (850.0..1070.0).contains(&s) {
                (0.95, 3.2)
            } else {
                (0.5, 5.0)
            };
            for side in [-1.0, 1.0] {
                if r.unit() < odds {
                    let near = close + r.unit() * r.unit() * 34.0;
                    trees.push(Tree {
                        s: s + r.unit() * 6.0,
                        u: side * near,
                        tall: 5.0 + r.unit() * 12.0,
                        larch: r.unit() < 0.45,
                    });
                }
            }
            s += 6.5;
        }
        trees.sort_by(|a, b| a.s.total_cmp(&b.s));
        let cock = CORNERS[SHUTTLECOCK];
        let mut hay = Vec::new();
        let mut s = cock.1 - 2.0;
        while s < cock.1 + cock.2 + 4.0 {
            hay.push([s, 0.7 + r.unit() * 0.5]);
            s += 1.4;
        }
        let people = crate::places::watchers(|| r.unit());
        Scenery {
            trees,
            hay,
            people,
            slices: Vec::with_capacity(150),
        }
    }

    /// The whole picture: the sky and the mountains, then the run and what stands by it, far to near,
    /// from `eye` with the run drawn from `from` m on. `lines` are the other rounds' lines across the ice,
    /// each with its tint.
    pub fn draw(
        &mut self,
        p: &mut Painter,
        c: &Course,
        v: &View,
        from: f64,
        lines: &[(&[f32], [f32; 3])],
        size: [f32; 2],
    ) {
        sky(p, v.eye, size);
        self.slice(c, v.eye, from);
        self.ground(p, c, v, lines);
    }

    fn slice(&mut self, c: &Course, eye: &Eye, from: f64) {
        self.slices.clear();
        let mut d = 0.0;
        let mut step = 0.12;
        while d < FAR && self.slices.len() < 150 {
            let s = from + d;
            let mut pts = [None; NP];
            for (k, (u, h)) in across(c, s).iter().enumerate() {
                // (a point all but beside the camera would throw a patch across the whole sheet)
                if let Some((q, _)) = eye.see(on_run(c, s, *u, *h)).filter(|(_, zz)| *zz > 1.5) {
                    pts[k] = Some(q);
                }
            }
            self.slices.push((s, pts));
            d += step;
            step = (step * 1.06).min(4.0);
        }
    }

    fn ground(&self, p: &mut Painter, c: &Course, v: &View, lines: &[(&[f32], [f32; 3])]) {
        let eye = v.eye;
        let n = self.slices.len();
        for k in (0..n.saturating_sub(1)).rev() {
            let (sa, a) = &self.slices[k];
            let (sb, b) = &self.slices[k + 1];
            self.standing(p, c, v, *sa, *sb);
            let fog = ((*sb - self.slices[0].0) / FAR) as f32;
            for j in 0..NP - 1 {
                let (Some(a0), Some(a1), Some(b0), Some(b1)) = (a[j], a[j + 1], b[j], b[j + 1])
                else {
                    continue;
                };
                // far off, the snow beside the run is the snow under it all (drawn with the sky): its
                // patches there, turned edge on round a bend, would only flicker
                if (j == 0 || j == NP - 2) && fog > 0.12 {
                    continue;
                }
                let tone = band_tone(j, c, *sa);
                let tone = tone + (SNOW - tone) * fog * 0.55;
                quad(p, [a0, a1, b0, b1], grey(tone));
            }
            // the lips, heaped where the brush pushed the sand to
            for j in [1, NP - 2] {
                if let (Some(a0), Some(b0)) = (a[j], b[j]) {
                    let z = (sa - self.slices[0].0 + 3.0).max(0.5);
                    let r = (eye.px(z) * 0.07).clamp(0.6, 9.0);
                    p.line(a0, b0, r, 1.0, grey(0.22 + 0.6 * fog));
                }
            }
            for (line, col) in lines {
                stroke_line(p, c, eye, line, *col, *sa, *sb);
            }
            marks_across(p, c, eye, *sa, *sb);
            crate::places::poles(p, c, v, *sa, *sb);
        }
    }

    /// Trees, houses, hay and people between `sa` and `sb` (m along), beyond the run's slice there (drawn
    /// before it).
    fn standing(&self, p: &mut Painter, c: &Course, v: &View, sa: f64, sb: f64) {
        let i0 = self.trees.partition_point(|t| t.s < sa);
        let i1 = self.trees.partition_point(|t| t.s < sb);
        for t in &self.trees[i0..i1] {
            tree(p, c, v.eye, t);
        }
        crate::places::houses(p, c, v, sa, sb);
        let i0 = self.people.partition_point(|w| w.s < sa);
        let i1 = self.people.partition_point(|w| w.s < sb);
        for w in &self.people[i0..i1] {
            crate::places::watcher(p, c, v, w);
        }
        for h in &self.hay {
            if h[0] >= sa && h[0] < sb {
                crate::places::hay(p, c, v, h[0], h[1]);
            }
        }
        for b in BRIDGES {
            if b >= sa && b < sb {
                bridge(p, c, v.eye, b);
            }
        }
        crate::places::finish(p, c, v, sa, sb);
    }
}

impl Default for Scenery {
    fn default() -> Self {
        Scenery::new()
    }
}

/// A four-sided patch of the drawing (near edge a0-a1, far edge b0-b1), filled with overlapping strokes
/// laid along its longer way.
pub fn quad(p: &mut Painter, q: [[f32; 2]; 4], col: [f32; 4]) {
    let [a0, a1, b0, b1] = q;
    let across = dist(a0, a1).max(dist(b0, b1));
    let along = dist(a0, b0).min(dist(a1, b1));
    let soft = across.min(along) * 0.3 + 0.9;
    if across >= along {
        let n = (along / across.max(1.0)).ceil().clamp(1.0, 3.0) as usize;
        for k in 0..n {
            let f = (k as f32 + 0.5) / n as f32;
            let l = lerp(a0, b0, f);
            let r = lerp(a1, b1, f);
            p.line(l, r, along / n as f32 * 0.62 + 0.6, soft, col);
        }
    } else {
        p.line(mid(a0, a1), mid(b0, b1), across * 0.58 + 0.6, soft, col);
    }
}

fn lerp(a: [f32; 2], b: [f32; 2], f: f32) -> [f32; 2] {
    [a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f]
}

fn mid(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5]
}
fn dist(a: [f32; 2], b: [f32; 2]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()
}

/// The light through band `j` of a slice: snow, the lip's crest, the banks (the left facing the morning
/// sun, the right in its own shade, darker the steeper), the ice.
fn band_tone(j: usize, c: &Course, s: f64) -> f32 {
    match j {
        0 | 10 => SNOW,
        1 | 9 => 0.82,
        5 => ICE,
        2..=4 => 0.86 - 0.11 * (4 - j) as f32 - bank_dark(c, s, 0),
        _ => 0.78 - 0.13 * (j - 6) as f32 - bank_dark(c, s, 1),
    }
}

/// A high bank is shaded deeper.
fn bank_dark(c: &Course, s: f64, side: usize) -> f32 {
    ((c.banks(s)[side] - 0.5) * 0.12) as f32
}

/// A round's line, scored in the ice by its runners, in its player's tint.
fn stroke_line(
    p: &mut Painter,
    c: &Course,
    eye: &Eye,
    line: &[f32],
    col: [f32; 3],
    sa: f64,
    sb: f64,
) {
    let (Some(ua), Some(ub)) = (
        crate::game::line_at(line, sa),
        crate::game::line_at(line, sb),
    ) else {
        return;
    };
    let (Some((a, za)), Some((b, _))) = (
        eye.see(on_run(c, sa, ua, ice(c, sa, ua) + 0.01)),
        eye.see(on_run(c, sb, ub, ice(c, sb, ub) + 0.01)),
    ) else {
        return;
    };
    let r = (eye.px(za) * 0.022).clamp(0.5, 3.5);
    p.line(a, b, r, 0.8, tint(col, 0.9));
}

/// The start line, Junction and the finish, across the ice.
fn marks_across(p: &mut Painter, c: &Course, eye: &Eye, sa: f64, sb: f64) {
    for at in [0.0, crate::run::JUNCTION, LENGTH] {
        if at < sa || at >= sb {
            continue;
        }
        let l = lip(c, at, 0);
        let r = lip(c, at, 1);
        let pts: Vec<_> = (0..=8)
            .filter_map(|k| {
                let u = l + (r - l) * k as f64 / 8.0;
                eye.see(on_run(c, at, u, ice(c, at, u) + 0.01))
            })
            .collect();
        for w in pts.windows(2) {
            let rr = (eye.px(w[0].1) * 0.05).clamp(0.6, 6.0);
            p.line(w[0].0, w[1].0, rr, 0.8, grey(0.3));
        }
        // the posts either side
        for u in [l - 0.4, r + 0.4] {
            let side = usize::from(u > 0.0);
            let base = c.banks(at)[side];
            if let (Some((a, z)), Some((b, _))) = (
                eye.see(on_run(c, at, u, base)),
                eye.see(on_run(c, at, u, base + 1.6)),
            ) {
                p.line(a, b, (eye.px(z) * 0.06).max(0.6), 0.8, grey(DARK));
            }
        }
    }
}

/// The sky, the mountains round the Engadin and the snowfields under them.
fn sky(p: &mut Painter, eye: &Eye, size: [f32; 2]) {
    // the glass bare above, a thin film of sand toward the valley's far side
    let v = eye.vanishing();
    let hz = v[1].clamp(-size[1], size[1] * 2.0);
    p.line(
        [-50.0, hz + size[1]],
        [size[0] + 50.0, hz + size[1]],
        size[1],
        0.0,
        grey(SNOW),
    );
    // the ridge all round: peaks at their bearings (none named: the drawing's own)
    let mut prev: Option<([f32; 2], [f32; 2])> = None;
    for k in 0..=240 {
        let az = k as f64 / 240.0 * std::f64::consts::TAU;
        let ridge = 300.0
            + 900.0 * (0.5 + 0.5 * (az * 3.0 + 0.7).sin()).powi(4)
            + 420.0 * (0.5 + 0.5 * (az * 7.0 + 2.1).sin()).powi(3)
            + 160.0 * (az * 17.0).sin().abs()
            + 60.0 * (az * 41.0).sin();
        let dir = [az.sin(), az.cos(), 0.0];
        let far = 5200.0;
        let base = crate::eye::add(eye.pos, [dir[0] * far, dir[1] * far, -260.0]);
        let top = crate::eye::add(base, [0.0, 0.0, ridge + 260.0]);
        let (Some((b, _)), Some((t, _))) = (eye.see(base), eye.see(top)) else {
            prev = None;
            continue;
        };
        if let Some((pb, pt)) = prev {
            if dist(pb, b) < size[0] * 0.5 {
                // the mountainside in a thin film, its rock in streaks, its crest heaped
                let rock = (0.5 + 0.5 * (az * 23.0).sin()) as f32;
                let r = dist(pb, b) * 0.75 + 1.0;
                let top = mid(pt, t);
                let foot = mid(pb, b);
                let down = [top[0], top[1] + r.min((foot[1] - top[1]).max(0.0))];
                p.line(down, foot, r, 1.5, grey(0.9 - 0.2 * rock * rock));
                p.line(pt, t, 1.6, 1.2, grey(0.5));
            }
        }
        prev = Some((b, t));
    }
}

/// A larch or a stone pine, brushed out of deep sand: a trunk, and tiers of branches drooping from it,
/// close enough to run together into the tree's dark shape, ragged at their tips.
fn tree(p: &mut Painter, c: &Course, eye: &Eye, t: &Tree) {
    let side = usize::from(t.u > 0.0);
    let base_h = c.banks(t.s)[side] + 0.6;
    let (Some((b, z)), Some((top, _))) = (
        eye.see(on_run(c, t.s, t.u, base_h)),
        eye.see(on_run(c, t.s, t.u, base_h + t.tall)),
    ) else {
        return;
    };
    // a tree close by the camera is let go gently, so none blinks out as it passes, nor sweeps dark
    // across the sheet as it goes by
    let sheet = (eye.centre[1] / 0.42) as f32;
    let big = ((0.55 * sheet - (b[1] - top[1])) / (0.3 * sheet)).clamp(0.0, 1.0);
    let near = ((z as f32 - 14.0) / 16.0).clamp(0.0, 1.0).min(big);
    if near <= 0.02 {
        return;
    }
    let fog = (z / 260.0).clamp(0.0, 0.7) as f32;
    let fog = 1.0 - (1.0 - fog) * near * near * (3.0 - 2.0 * near);
    let tone = grey(DARK + (SNOW - DARK) * fog);
    let m = eye.px(z);
    let tall = (b[1] - top[1]).max(1.0);
    p.line(b, top, (m * 0.14).max(0.5), 0.8, tone);
    let tiers = if t.larch { 9 } else { 12 };
    let mut r = Rng::new((t.s * 13.0) as u64 ^ (t.u * 7.0) as u64);
    for i in 0..tiers {
        let f = (i as f32 + 0.5) / tiers as f32;
        let at = lerp(b, top, 0.12 + 0.88 * f);
        let spread = (1.0 - f).powf(if t.larch { 1.1 } else { 0.8 });
        let w = tall * if t.larch { 0.24 } else { 0.32 } * spread * (0.8 + 0.4 * r.unit() as f32);
        let droop = tall * if t.larch { 0.09 } else { 0.05 };
        let thick = (tall / tiers as f32 * if t.larch { 0.3 } else { 0.55 }).max(0.6);
        for s in [-1.0f32, 1.0] {
            p.line(at, [at[0] + s * w, at[1] + droop], thick, 1.0, tone);
        }
    }
}

/// A bridge over the run: its deck and its piers.
fn bridge(p: &mut Painter, c: &Course, eye: &Eye, s: f64) {
    let deck = 5.2;
    let mut pts = Vec::with_capacity(9);
    for k in 0..=8 {
        let u = -9.0 + 18.0 * k as f64 / 8.0;
        if let Some(q) = eye.see(on_run(c, s, u, deck)) {
            pts.push(q);
        }
    }
    for w in pts.windows(2) {
        p.line(w[0].0, w[1].0, eye.px(w[0].1) * 0.9, 1.2, grey(0.12));
    }
    for u in [-4.6, 4.6] {
        if let (Some((a, z)), Some((b, _))) = (
            eye.see(on_run(c, s, u, 0.6)),
            eye.see(on_run(c, s, u, deck)),
        ) {
            p.line(a, b, eye.px(z) * 0.6, 1.2, grey(0.16));
        }
    }
}

/// The camera for a ride: behind the rider and a little above, looking down the run past them, leaning
/// a little with the bank they are on. The faster, the lower it rides (the rider's nose six inches off the
/// ice) and the wider it sees, the more the ice chatters under it; where the run drops away ahead it
/// pitches down into the drop.
pub fn ride_eye(c: &Course, r: &crate::run::Ride, size: [f64; 2]) -> Eye {
    let k = (r.v / 30.0).clamp(0.0, 1.3);
    // further back over the run-up, so the runner pushing off is seen whole, then in close
    let run_up = (1.0 - (r.age - crate::run::RUNUP + 0.6) / 0.8).clamp(0.0, 1.0);
    let back = 3.7 - 0.5 * k + 2.6 * run_up;
    let sc = r.s - back;
    // the camera follows the rider across, a little behind: they swing across the frame, never out of it
    let uc = r.u - (r.u * 0.35).clamp(-0.4, 0.4);
    // the knives' chatter on the ice, quicker and harder with the speed (a few cm at most)
    let chatter = 0.025 * k * k * ((r.s * 5.3).sin() * 0.6 + (r.s * 13.1 + 1.0).sin() * 0.4);
    let lift = 2.2 - 0.35 * k + r.air * 0.6 + chatter;
    let pos = on_run(c, sc, uc, ice(c, sc, uc) + lift);
    // the drop ahead: how much steeper the ice falls 14 m on than here
    let drop = (c.fall(r.s + 14.0) - c.fall(r.s)).max(0.0);
    // looking less far ahead round a tight bend, so the rider on its bank stays in the frame
    let ahead = (7.5 + 3.0 * k) / (1.0 + 14.0 * c.kappa(r.s).abs());
    let at = on_run(
        c,
        r.s + ahead,
        uc * 0.9,
        ice(c, r.s, r.u) * 0.7 + 0.1 - drop * 9.0,
    );
    Eye::look(pos, at, -r.tilt * 0.2 + chatter * 0.6, size).lens(1.2 / (1.0 + 0.32 * k))
}

/// The camera once a rider has flown out at `s` (m from Top): stopped, turned to the hay they land in.
pub fn out_eye(c: &Course, s: f64, size: [f64; 2]) -> Eye {
    let lip = crate::eye::lip(c, s, 1);
    let bank = c.banks(s)[1];
    let sc = s - 2.0;
    let pos = on_run(c, sc, 0.2, bank + 1.3);
    let at = on_run(c, s + 4.5, lip + 1.2, bank * 0.7);
    Eye::look(pos, at, 0.0, size)
}

/// The rider's frame on the ice: where (world), along, across (on the bank's slope) and its normal.
pub fn rider_frame(
    c: &Course,
    s: f64,
    u: f64,
    lift: f64,
    tilt: f64,
) -> ([f64; 3], [f64; 3], [f64; 3], [f64; 3]) {
    use crate::eye::{add, mul};
    let (along, right) = frame(c, s);
    let up = [0.0, 0.0, 1.0];
    let (ct, st) = (tilt.cos(), tilt.sin());
    let across = add(mul(right, ct), mul(up, st));
    let normal = add(mul(up, ct), mul(right, -st));
    let base = on_run(c, s, u, ice(c, s, u) + lift);
    (base, along, across, normal)
}

/// How far down the run a frame drawn from `eye` starts (m from Top).
pub fn from(r: &crate::run::Ride) -> f64 {
    (r.s - 3.3).min(END)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_run_ahead_is_seen_from_behind_the_rider() {
        let c = Course::new();
        let mut r = crate::run::Ride::new();
        r.s = 100.0;
        r.age = 10.0;
        let eye = ride_eye(&c, &r, [590.0, 1278.0]);
        let mut s = Scenery::new();
        s.slice(&c, &eye, from(&r));
        assert!(s.slices.len() > 60);
        let (q, _) = eye
            .see(on_run(&c, r.s, 0.0, 0.0))
            .expect("the rider is in view");
        assert!(
            (q[0] - 295.0).abs() < 5.0 && q[1] > 500.0 && q[1] < 1100.0,
            "{q:?}"
        );
    }
}

#[cfg(test)]
mod out_tests {
    use super::*;

    #[test]
    fn the_hay_is_in_view_after_a_flight_out() {
        let c = Course::new();
        let s = 640.0;
        let eye = out_eye(&c, s, [590.0, 1278.0]);
        let hay = on_run(&c, s + 5.0, crate::eye::lip(&c, s, 1) + 2.0, c.banks(s)[1]);
        let (q, _) = eye.see(hay).expect("the hay is ahead");
        assert!(
            q[0] > 0.0 && q[0] < 590.0 && q[1] > 0.0 && q[1] < 1278.0,
            "{q:?}"
        );
    }
}
