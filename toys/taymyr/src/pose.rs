//! The reindeer's poses, drawn as the hillside is: a black figure on the black ground, known by the white
//! line cut round it and the white cuts inside it (the fur along the flank, the spine, the pale mane and
//! rump, the antlers, the hooves), the way bone is engraved.
//!
//! Each pose is a few drawings, laid again and again as the 1928 film laid its own: a trot of eight, a
//! swim of four, a climb out of three, a shake of three. Each animal is drawn a little its own way (its
//! length, its neck, its antlers' beam and tines, the hump, where the fur is cut), so no two in a file are
//! one stamp. A figure is strokes in metres, facing right, from the ground under its middle (y up).

use crate::herd::Kind;
use std::f32::consts::TAU;

/// Drawings in a trot, a swim stroke, a shake and a climb out.
pub const WALK_DRAWINGS: usize = 8;
pub const SWIM_DRAWINGS: usize = 4;
pub const SHAKE_DRAWINGS: usize = 3;
pub const CLIMB_DRAWINGS: usize = 3;

/// One stroke: from `a` to `b` (m), half-width `r` (m).
#[derive(Clone, Copy)]
pub struct Part {
    pub a: [f32; 2],
    pub b: [f32; 2],
    pub r: f32,
}

const fn part(a: [f32; 2], b: [f32; 2], r: f32) -> Part {
    Part { a, b, r }
}

/// A figure: the far legs, the body (one silhouette with the near legs), the cuts over it, and what is
/// cut off the body (the antlers, the water thrown off), white whatever the coat.
#[derive(Default)]
pub struct Fig {
    pub far: Vec<Part>,
    pub body: Vec<Part>,
    pub cuts: Vec<Part>,
    pub free: Vec<Part>,
}

impl Fig {
    /// The whole figure moved by `dy` (m), as when it stands deep in the water.
    pub fn lower(&mut self, dy: f32) {
        for q in self
            .far
            .iter_mut()
            .chain(&mut self.body)
            .chain(&mut self.cuts)
            .chain(&mut self.free)
        {
            q.a[1] -= dy;
            q.b[1] -= dy;
        }
    }

    fn cut(&mut self, a: [f32; 2], b: [f32; 2], r: f32) {
        self.cuts.push(part(a, b, r));
    }

    fn off(&mut self, a: [f32; 2], b: [f32; 2], r: f32) {
        self.free.push(part(a, b, r));
    }
}

/// One animal's own drawing: its kind's size, leg and antler, and the engraver's variations by its seed.
#[derive(Clone, Copy)]
pub struct Look {
    pub k: f32,
    legl: f32,
    ant: f32,
    len: f32,
    neck: f32,
    beam: f32,
    tines: usize,
    hump: f32,
    hatch: f32,
    /// whether it is near enough for the fur's cuts
    pub fine: bool,
}

pub fn look(kind: Kind, seed: f32, fine: bool) -> Look {
    let (k, legl, ant) = match kind {
        Kind::Cow => (1.0, 0.78, 0.62),
        Kind::Bull => (1.12, 0.8, 1.15),
        Kind::Calf => (0.72, 0.86, 0.3),
    };
    let r = |m: f32| (seed * m + 0.31).fract();
    Look {
        k,
        legl,
        ant,
        len: 0.9 + 0.22 * r(3.7),
        neck: (r(5.3) - 0.5) * 0.3,
        beam: 0.85 + 0.35 * r(7.9),
        tines: 2 + (r(11.3) * 2.99) as usize,
        hump: 0.22 + 0.1 * r(13.1),
        hatch: r(17.9),
        fine,
    }
}

fn at(o: [f32; 2], a: f32, l: f32) -> [f32; 2] {
    [o[0] + a.cos() * l, o[1] + a.sin() * l]
}

fn lerp(a: [f32; 2], b: [f32; 2], t: f32) -> [f32; 2] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

fn rot(p: [f32; 2], c: [f32; 2], t: f32) -> [f32; 2] {
    let (s, co) = t.sin_cos();
    let (x, y) = (p[0] - c[0], p[1] - c[1]);
    [c[0] + x * co - y * s, c[1] + x * s + y * co]
}

/// A leg from `top`, swung by `swing` (radians, forward +), folded by `bend`; `len` its whole length
/// (m). A foreleg's knee bends forward and its cannon swings back under it; a hind leg's hock points
/// back and its cannon swings forward. Then the short pastern sloping forward to the hoof. Its joint
/// (knee or hock), fetlock and hoof.
fn leg(top: [f32; 2], swing: f32, bend: f32, len: f32, hind: bool) -> [[f32; 2]; 3] {
    let down = |o: [f32; 2], a: f32, l: f32| [o[0] + a.sin() * l, o[1] - a.cos() * l];
    let (upper, lower) = if hind {
        (swing - 0.32, swing + 0.18 - bend * 0.7)
    } else {
        (swing + 0.05, swing - bend)
    };
    let joint = down(top, upper, len * 0.5);
    let fet = down(joint, lower, len * 0.38);
    let hoof = down(fet, lower + 0.75, len * 0.13);
    [joint, fet, hoof]
}

/// A leg into the figure: far legs behind the body, near ones in its silhouette; the forearm or gaskin
/// heavy and tapering to the joint, the thin cannon, the fetlock's knob and the broad hoof; on a near
/// leg the cannon's cut and the dew claw.
fn put_leg(f: &mut Fig, l: &Look, top: [f32; 2], swing: f32, bend: f32, far: bool, hind: bool) {
    let [joint, fet, hoof] = leg(top, swing, bend, l.legl * l.k, hind);
    let k = l.k;
    let list = if far { &mut f.far } else { &mut f.body };
    let (ham, upper) = if hind { (0.14, 0.075) } else { (0.1, 0.06) };
    list.push(part(top, lerp(top, joint, 0.45), ham * k));
    list.push(part(
        lerp(top, joint, 0.4),
        lerp(top, joint, 0.75),
        (ham + upper) * 0.5 * k,
    ));
    list.push(part(lerp(top, joint, 0.7), joint, upper * k));
    list.push(part(joint, joint, 0.045 * k));
    list.push(part(joint, fet, 0.03 * k));
    list.push(part(fet, fet, 0.038 * k));
    list.push(part(fet, hoof, 0.03 * k));
    // the broad, spreading hoof, flat on the ground
    let toe = [hoof[0] + 0.09 * k, hoof[1] - 0.012 * k];
    list.push(part([hoof[0] - 0.02 * k, hoof[1]], toe, 0.04 * k));
    if !far && l.fine {
        f.cut(lerp(joint, fet, 0.15), lerp(joint, fet, 0.8), 0.009 * k);
        // the dew claw behind the fetlock
        f.cut(
            [fet[0] - 0.05 * k, fet[1] - 0.04 * k],
            [fet[0] - 0.08 * k, fet[1] - 0.09 * k],
            0.012 * k,
        );
    } else if !far {
        f.cut(lerp(joint, fet, 0.2), lerp(joint, fet, 0.75), 0.01 * k);
    }
}

/// The antler: a beam sweeping back and up from `base`, its tines forward, the brow tine's shovel over
/// the face; leaned back by `lean` as the head is raised. Cut white.
fn antler(f: &mut Fig, l: &Look, base: [f32; 2], lean: f32) {
    if l.ant <= 0.0 {
        return;
    }
    let k = l.ant * l.beam;
    let w = 0.03 * l.ant.max(0.7);
    let pts = [
        [0.0, 0.0],
        [-0.13, 0.3],
        [-0.22, 0.62],
        [-0.1, 0.9],
        [0.1, 1.02],
    ]
    .map(|p| rot([base[0] + p[0] * k, base[1] + p[1] * k], base, lean));
    for s in pts.windows(2) {
        f.off(s[0], s[1], w);
    }
    for (n, &i) in [3usize, 2, 4, 1].iter().take(l.tines).enumerate() {
        let len = (0.22 - 0.035 * n as f32) * k;
        f.off(pts[i], at(pts[i], lean + 0.55, len), w * 0.8);
    }
    let brow = at(pts[0], lean + 1.2, 0.06 * k);
    let tip = at(brow, lean + 0.2, 0.24 * l.ant);
    f.off(brow, tip, w * 0.9);
    f.off(tip, at(tip, lean - 1.3, 0.08 * l.ant), w * 0.8);
}

/// Neck from `n0` at `a` (rad above the horizontal), the head, the ear and the antler. The eye's point.
fn neck_head(f: &mut Fig, l: &Look, n0: [f32; 2], a: f32) -> [f32; 2] {
    let k = l.k;
    let n1 = at(n0, a, 0.36 * k);
    f.body.push(part(n0, n1, 0.115 * k));
    let ha = a - 1.45;
    let h1 = at(n1, ha, 0.3 * k);
    let h2 = at(h1, ha - 0.25, 0.12 * k);
    f.body.push(part(n1, h1, 0.095 * k));
    f.body.push(part(h1, h2, 0.065 * k));
    f.body.push(part(n1, at(n1, a + 0.9, 0.14 * k), 0.032 * k));
    antler(f, l, at(n1, a, 0.03 * k), a - 0.95);
    let eye = at(at(n1, ha, 0.12 * k), ha + 1.57, 0.03 * k);
    f.cut(eye, eye, 0.026 * k);
    if l.fine {
        // the pale mane hanging under the neck, in short cuts
        for i in 0..4 {
            let t = 0.1 + 0.13 * i as f32 + 0.05 * l.hatch;
            let c = at(lerp(n0, n1, t), a - 1.57, 0.08 * k);
            f.cut(
                c,
                at(c, a - 1.9, (0.12 + 0.04 * (i % 2) as f32) * k),
                0.012 * k,
            );
        }
    }
    eye
}

/// An arc of cuts round `c`, radius `r`, from angle `a0` to `a1`.
fn arc(f: &mut Fig, c: [f32; 2], r: f32, a0: f32, a1: f32, w: f32) {
    let n = 5;
    for i in 0..n {
        let t0 = a0 + (a1 - a0) * i as f32 / n as f32;
        let t1 = a0 + (a1 - a0) * (i as f32 + 0.8) / n as f32;
        f.cut(at(c, t0, r), at(c, t1, r), w * (1.0 - 0.1 * i as f32));
    }
}

/// The torso from the hip `hip` to the shoulder `sh` (each on the spine's line): the deep chest, the
/// sagging barrel and round rump, the hump, tail, neck raised `a`, and the engraver's cuts that follow
/// its form (the spine, the shoulder's and haunch's curves, the fur along the flank).
fn torso(f: &mut Fig, l: &Look, hip: [f32; 2], sh: [f32; 2], a: f32) {
    let k = l.k;
    let (dx, dy) = (sh[0] - hip[0], sh[1] - hip[1]);
    let n = dx.hypot(dy).max(1e-3);
    let u = [dx / n, dy / n];
    let up = [-u[1], u[0]];
    let off =
        |p: [f32; 2], s: f32, t: f32| [p[0] + up[0] * s + u[0] * t, p[1] + up[1] * s + u[1] * t];
    let rump = off(hip, -0.2 * k, 0.04 * k);
    let chest = off(sh, -0.24 * k, -0.06 * k);
    // the round rump and croup, the flank tucked up before the hind leg, the barrel deepening to the
    // girth behind the forelegs: not one even depth from end to end
    f.body
        .push(part(rump, off(rump, 0.02 * k, 0.2 * k), 0.22 * k));
    f.body.push(part(
        off(lerp(hip, sh, 0.22), -0.17 * k, 0.0),
        off(lerp(hip, sh, 0.45), -0.2 * k, 0.0),
        0.17 * k,
    ));
    f.body.push(part(
        off(lerp(hip, sh, 0.45), -0.22 * k, 0.0),
        off(lerp(hip, sh, 0.72), -0.27 * k, 0.0),
        0.22 * k,
    ));
    f.body
        .push(part(chest, off(chest, 0.02 * k, -0.2 * k), 0.27 * k));
    let hump = off(lerp(hip, sh, 0.8), -0.12 * k, 0.0);
    f.body
        .push(part(hump, off(hump, 0.0, 0.16 * k), l.hump * k));
    // the short tail, tucked against the rump so its line runs on round the haunch
    let tail = off(hip, -0.04 * k, -0.18 * k);
    f.body
        .push(part(tail, off(tail, -0.09 * k, -0.04 * k), 0.035 * k));
    // the neck, thick at its root
    let n0 = off(sh, -0.12 * k, 0.04 * k);
    f.body.push(part(n0, at(n0, a, 0.22 * k), 0.17 * k));
    neck_head(f, l, at(n0, a, 0.1 * k), a);
    // the pale rump under the tail, in three short cuts following the haunch's round
    for j in 0..3 {
        let o = 0.04 * j as f32 * k;
        f.cut(
            off(tail, -0.05 * k - o, 0.06 * k + o * 0.6),
            off(tail, -0.12 * k - o, 0.08 * k + o * 0.9),
            (0.016 - 0.003 * j as f32) * k,
        );
    }
    if !l.fine {
        return;
    }
    let w = 0.011 * k;
    // the spine
    f.cut(
        off(hip, -0.06 * k, 0.05 * k),
        off(sh, -0.02 * k, -0.12 * k),
        w,
    );
    // the shoulder's curve and the haunch's
    let ua = u[1].atan2(u[0]);
    arc(
        f,
        off(sh, -0.3 * k, -0.08 * k),
        0.2 * k,
        ua + 1.9,
        ua + 3.6,
        w,
    );
    arc(
        f,
        off(hip, -0.28 * k, 0.06 * k),
        0.2 * k,
        ua - 0.9,
        ua + 1.0,
        w,
    );
    // the fur along the flank, in broken lines that sag with the belly; each animal's in its own places
    for row in 0..2 {
        let depth = -(0.3 + 0.1 * row as f32) * k;
        let dashes = 3 + ((l.hatch * 5.0 + row as f32) as usize % 2);
        for i in 0..dashes {
            let t0 = 0.22
                + 0.5 * (i as f32 + 0.3 * (l.hatch * 3.0 + i as f32 * 0.7).fract()) / dashes as f32;
            let t1 = t0 + 0.32 / dashes as f32;
            let sag = |t: f32| depth - 0.06 * k * (std::f32::consts::PI * t).sin();
            f.cut(
                off(lerp(hip, sh, t0), sag(t0), 0.0),
                off(lerp(hip, sh, t1), sag(t1), 0.0),
                w * 0.9,
            );
        }
    }
}

/// A trot (or a wade, with less `amp`), drawing `d` of eight; `raise` lifts the head.
pub fn trot(l: &Look, d: usize, amp: f32, raise: f32) -> Fig {
    let mut f = Fig::default();
    let k = l.k;
    let ph = d as f32 / WALK_DRAWINGS as f32 * TAU;
    let body_y = l.legl * k + 0.06 * k;
    let lift = (ph * 2.0).cos() * 0.025 * k;
    let hip = [-0.5 * l.len * k, body_y + lift];
    let sh = [0.46 * l.len * k, body_y + 0.04 * k + lift];
    for (top, off, far) in [
        (hip, 0.5, true),
        (sh, 0.0, true),
        (hip, 0.0, false),
        (sh, 0.5, false),
    ] {
        let a = ph + off * TAU;
        let bend = a.cos().max(0.0) * 1.3 + 0.15;
        put_leg(&mut f, l, top, a.sin() * amp, bend, far, top[0] < 0.0);
    }
    let bob = (ph * 2.0).sin() * 0.05;
    let spine = |p: [f32; 2]| [p[0], p[1] + 0.12 * k];
    torso(
        &mut f,
        l,
        spine(hip),
        spine(sh),
        0.95 + l.neck + bob + raise,
    );
    f
}

/// Standing and shaking the river off, drawing `d` of three.
pub fn shake(l: &Look, d: usize) -> Fig {
    let mut f = Fig::default();
    let k = l.k;
    let jig = [0.05, -0.05, 0.0][d % 3] * k;
    let body_y = l.legl * k + 0.06 * k;
    let hip = [-0.5 * l.len * k + jig, body_y];
    let sh = [0.46 * l.len * k + jig, body_y + 0.04 * k];
    for (top, s, far) in [
        (hip, -0.12, true),
        (sh, 0.1, true),
        (hip, 0.08, false),
        (sh, -0.06, false),
    ] {
        put_leg(&mut f, l, top, s, 0.15, far, top[0] < 0.0);
    }
    let spine = |p: [f32; 2]| [p[0] + jig, p[1] + 0.12 * k];
    torso(
        &mut f,
        l,
        spine(hip),
        spine(sh),
        0.95 + l.neck + [0.0, 0.35, -0.25][d % 3],
    );
    // the river shaken off: a spray of drops hanging over the back and flung off past the chest and the
    // rump, each a short cut along its fall, lower in each drawing, so the water falls with the body
    // under it; none of it radiates from a point
    let back = 0.2 * k;
    for i in 0..11 {
        let r = |m: f32| (l.hatch * m + i as f32 * 0.618).fract();
        let t = -0.2 + 1.4 * (i as f32 + 0.6 * r(3.3)) / 11.0;
        let o = lerp(hip, sh, t.clamp(0.0, 1.0));
        let dir = if t < 0.5 { -1.0 } else { 1.0 };
        // past an end it is out beyond the body, over it it hangs higher
        let past = (t - t.clamp(0.0, 1.0)).abs() * (sh[0] - hip[0]).abs();
        let fall = ((d as f32 + r(7.7) * 3.0) % 3.0) / 3.0 * 0.22 * k;
        let up = if past > 0.0 {
            0.05 * k
        } else {
            (0.1 + 0.22 * r(4.1)) * k
        };
        let x = o[0] + dir * (past + 0.05 * k * r(5.9));
        let y = o[1] + back + up - fall;
        let dx = dir * 0.35 * (0.6 + 0.4 * r(6.7));
        let len = (0.05 + 0.04 * r(8.3)) * k;
        let w = (0.011 + 0.005 * r(9.1)) * k;
        f.off([x, y], [x + dx * len, y - len], w);
        if r(10.3) < 0.5 {
            // and a drop below it
            let yy = y - len - (0.06 + 0.05 * r(11.9)) * k;
            f.off([x + dx * len * 1.6, yy], [x + dx * len * 1.6, yy], w * 1.1);
        }
    }
    // the belly still dripping
    for i in 0..4 {
        let r = |m: f32| (l.hatch * m + i as f32 * 0.41 + d as f32 * 0.53).fract();
        let b = lerp(hip, sh, 0.2 + 0.6 * r(2.3));
        let y = b[1] - 0.12 * k - (0.12 + 0.25 * r(3.7)) * k;
        f.off([b[0], y], [b[0], y - 0.06 * k], 0.01 * k);
    }
    f
}

/// Climbing out up the bank, drawing `d` of three: forelegs bent up onto the bank, the chest raised, the
/// hind legs still thrusting in the water, the river streaming off its belly.
pub fn climb(l: &Look, d: usize) -> Fig {
    let mut f = Fig::default();
    let k = l.k;
    let d = d % CLIMB_DRAWINGS;
    let t = d as f32 / (CLIMB_DRAWINGS - 1) as f32;
    let hip = [-0.46 * l.len * k, l.legl * k * (0.8 + 0.1 * t)];
    let sh = [0.42 * l.len * k, l.legl * k + (0.2 - 0.06 * t) * k];
    put_leg(&mut f, l, hip, -0.25, -0.4, true, true);
    put_leg(&mut f, l, sh, 0.4 - 0.15 * t, 0.2, true, false);
    put_leg(&mut f, l, hip, -0.45 + 0.2 * t, -0.45, false, true);
    put_leg(&mut f, l, sh, 0.9 + 0.2 * t, 1.6, false, false);
    let spine = |p: [f32; 2]| [p[0], p[1] + 0.12 * k];
    let (hs, ss) = (spine(hip), spine(sh));
    torso(&mut f, l, hs, ss, 0.72 + l.neck + 0.1 * t);
    // the river running off it: broken white lines falling from the belly and chest
    for i in 0..5 {
        let r = |m: f32| (l.hatch * m + i as f32 * 0.618 + d as f32 * 0.31).fract();
        let b = lerp(hs, ss, 0.1 + 0.8 * r(3.1));
        let x = b[0] + (r(5.7) - 0.5) * 0.1 * k;
        let mut y = b[1] - (0.4 + 0.1 * r(7.3)) * k;
        let fall = (0.2 + 0.35 * r(9.9)) * k * (1.0 - 0.4 * t);
        let end = y - fall;
        let mut n = 0;
        while y > end && n < 3 {
            let len = (0.05 + 0.08 * r(11.0 + n as f32)) * k;
            f.off([x, y], [x + 0.015 * k, y - len], 0.009 * k);
            y -= len + (0.04 + 0.06 * r(13.0 + n as f32)) * k;
            n += 1;
        }
        // and a drop below
        f.off([x, y - 0.05 * k], [x, y - 0.05 * k], 0.014 * k);
    }
    f
}

/// A swimmer, drawing `d` of four: the head, neck and antlers above the water, the neck at `a` (its own,
/// and raised for the leader); with its hair holding it up (`high`) the neck shows longer and the back's
/// ridge breaks the water.
pub fn swim(l: &Look, d: usize, high: bool, a: f32) -> Fig {
    let mut f = Fig::default();
    let k = l.k;
    let ph = d as f32 / SWIM_DRAWINGS as f32 * TAU;
    let bob = ph.sin() * 0.035 * k;
    if high {
        f.body.push(part(
            [-0.42 * k, -0.03 * k + bob * 0.5],
            [0.22 * k, 0.0 + bob * 0.5],
            0.07 * k,
        ));
    }
    let n0 = [0.36 * k, if high { -0.1 } else { -0.24 } * k + bob];
    neck_head(&mut f, l, n0, a + l.neck + (ph + 0.8).sin() * 0.06);
    f
}
