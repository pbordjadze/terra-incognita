//! The ringing chamber seen from the floor in the middle of the circle, looking straight up: the ceiling's
//! boards and its painted rose, the ropes coming down through their holes, each sally (the striped woollen
//! grip) and tail end in its ringer's hands, and the four lime-washed walls rising round, peal boards on
//! two, the window on a third. Seen from below, everything vertical points to the middle, so whoever sits
//! round the table sees the ropes come down towards them.
//!
//! The set is laid as a Smallfilms background was: painted card pieces, laid once (`set`); what moves is
//! laid afresh each placement (`moving`). The world is in metres round the camera, height `z` above it; a
//! point projects to the screen at `c + (x fx, y fy) / z`.

use crate::cut::{bar, ellipse, Kind, Look, Stand, INK};
use crate::tower::N;
use std::f32::consts::{PI, TAU};

/// The circle of ropes' radius, the ceiling's height, the walls (m).
pub const RR: f32 = 1.4;
pub const HC: f32 = 3.0;
pub const AX: f32 = 2.25;
/// How far a rope rises from handstroke to backstroke (m), and the sally on it (m above the rope's end).
pub const LIFT: f32 = 1.3;
pub const SALLY: [f32; 2] = [0.8, 1.4];
/// Where the ringers' hands are (m).
pub const HAND_Z: f32 = 1.06;
/// The top of the walls' dado (m).
const DADO: f32 = 1.62;
/// Ropes, sallies and hands are drawn fatter than life, as a cut-out has to be to read.
const FAT: f32 = 2.2;

/// Each rope's angle round the circle: the treble at the bottom left, clockwise to the tenor at the
/// bottom right (screen angles, y down).
pub fn angle(b: usize) -> f32 {
    PI * 0.5 + PI / 8.0 + b as f32 * TAU / N as f32
}

#[derive(Clone, Copy, Debug, Default)]
pub struct BellPose {
    /// 0 handstroke (the sally in hand), 1 backstroke (the tail end)
    pub phi: f32,
    /// the pull's jerk down (0..1)
    pub jerk: f32,
    /// the band's ringer: 1 on the rope, 0 gone (someone round the table has it)
    pub hand: f32,
    /// the rope's sideways swing (m at the sally)
    pub sway: f32,
    /// since a good blow by hand: chalk off the sally (0..1, 0 none)
    pub puff: f32,
    /// taken by someone round the table (ever), and on their rope now
    pub claimed: bool,
    pub own: bool,
    /// its next blow coming (0..1, 1 at its moment)
    pub cue: f32,
    /// its ringer's good blows this touch, and whether they were the table's best at the end
    pub good: u32,
    pub best: bool,
}

/// A place in the row, as last struck: which bell, how long ago (s), how well.
#[derive(Clone, Copy, Debug, Default)]
pub struct PlacePose {
    /// struck yet in the row being rung
    pub lit: bool,
    pub bell: usize,
    /// the place this bell struck in the row before (itself in rounds)
    pub from: usize,
    pub age: f32,
    pub good: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Pose {
    pub bells: [BellPose; N],
    /// the row being struck, place by place (the rose's petals, clockwise from the top)
    pub places: [PlacePose; N],
    /// the garland's arcs gilded (touches held in a row), the newest one's gilding (0..1), and the gold
    /// coming off after a touch struck badly (0..1, 0 none)
    pub garland: u32,
    pub gilding: f32,
    pub lost: f32,
    /// the result's moment: the rose and the ringers' marks shown big (0..1)
    pub big: f32,
    /// gold leaf falling from the rose as a petal is gilded (0..1 through the fall, 0 none), and how much
    pub flecks: f32,
    pub fleck_n: u32,
    /// a placement's own small offsets: no piece is laid twice in quite the same place
    pub seed: u32,
}

#[derive(Clone, Copy, Debug)]
pub struct View {
    pub c: [f32; 2],
    pub f: [f32; 2],
    /// isotropic pixels a metre at z = 1, for widths and round things
    pub fs: f32,
    pub ppp: f32,
    pub size: [f32; 2],
}

impl View {
    pub fn new(size: [u32; 2], ppp: f32) -> View {
        let (w, h) = (size[0] as f32, size[1] as f32);
        // the sallies sit about four fifths of the way out, inside the iPhone's back-swipe edge
        let k = 0.8 / RR;
        let f = [0.5 * w * k, 0.5 * h * k];
        View {
            c: [0.5 * w, 0.5 * h],
            f,
            fs: f[0].min(f[1]),
            ppp,
            size: [w, h],
        }
    }

    pub fn at(&self, p: [f32; 3]) -> [f32; 2] {
        let z = p[2].max(0.05);
        [
            self.c[0] + p[0] * self.f[0] / z,
            self.c[1] + p[1] * self.f[1] / z,
        ]
    }

    /// A width of `m` metres at height `z`, in pixels.
    pub fn width(&self, m: f32, z: f32) -> f32 {
        m * self.fs / z.max(0.05)
    }

    /// Which rope a point (pixels) is nearest round the circle.
    pub fn rope_at(&self, p: [f32; 2]) -> usize {
        let dx = (p[0] - self.c[0]) / self.f[0];
        let dy = (p[1] - self.c[1]) / self.f[1];
        let a = dy.atan2(dx);
        (0..N)
            .min_by(|&i, &j| {
                let d = |b: usize| {
                    let x = (a - angle(b)).rem_euclid(TAU);
                    x.min(TAU - x)
                };
                d(i).total_cmp(&d(j))
            })
            .unwrap_or(0)
    }

    /// Where bell `b`'s ringer's hands are (pixels).
    pub fn grip(&self, b: usize) -> [f32; 2] {
        let a = angle(b);
        self.at([RR * a.cos(), RR * a.sin(), HAND_Z])
    }
}

fn quad(v: &View, p: [[f32; 3]; 4]) -> [[f32; 2]; 4] {
    [v.at(p[0]), v.at(p[1]), v.at(p[2]), v.at(p[3])]
}

/// A rectangle on a wall: `u` along it and `z` up it, the wall being the plane where `axis` is `at`.
fn on_wall(v: &View, axis: usize, at: f32, u: [f32; 2], z: [f32; 2]) -> [[f32; 2]; 4] {
    let p = |a: f32, h: f32| {
        if axis == 0 {
            [at, a, h]
        } else {
            [a, at, h]
        }
    };
    quad(
        v,
        [p(u[0], z[0]), p(u[1], z[0]), p(u[1], z[1]), p(u[0], z[1])],
    )
}

/// The set: walls, their boards and window, the ceiling's boards and rose, the ropes' holes.
pub fn set(st: &mut Stand, v: &View) {
    let zl = 0.35;
    let a = AX;
    // the walls, each lit a little differently by the lamp and the window
    let walls = [
        (0usize, -a, [0.86, 0.82, 0.7]),
        (0, a, [0.9, 0.87, 0.76]),
        (1, -a, [0.88, 0.84, 0.72]),
        (1, a, [0.84, 0.8, 0.68]),
    ];
    for (k, &(axis, at, col)) in walls.iter().enumerate() {
        let q = on_wall(v, axis, at, [-a, a], [zl, HC]);
        st.painted(
            &q,
            q[0],
            0.0,
            Look::wash(col, 10.0 + k as f32)
                .kind(Kind::Plaster)
                .wet(0.4),
        );
    }
    // the dado: the walls' lower part painted a darker green, an ink line along its top
    for (k, &(axis, at, _)) in walls.iter().enumerate() {
        let q = on_wall(v, axis, at, [-a, a], [zl, DADO]);
        st.painted(
            &q,
            q[3],
            0.0,
            Look::wash([0.42, 0.5, 0.36], 15.0 + k as f32)
                .wet(0.7)
                .ink(0.0),
        );
        let (p0, p1) = (q[3], q[2]);
        st.painted(
            &bar(p0, p1, 1.6 * v.ppp),
            p0,
            0.0,
            Look::wash(INK, 16.0).kind(Kind::Ink).ink(0.0),
        );
    }
    // the corners' ink lines, where wall meets wall
    for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let top = v.at([sx * a, sy * a, HC]);
        let bot = v.at([sx * a, sy * a, zl]);
        st.painted(
            &bar(top, bot, 1.2 * v.ppp),
            top,
            0.0,
            Look::wash(INK, 3.0).kind(Kind::Ink).ink(0.0),
        );
    }
    peal_board(st, v, 1, -a, [-1.1, 0.4], 7.0);
    peal_board(st, v, 1, a, [-0.3, 1.2], 8.0);
    window(st, v, 0, a);
    clock(st, v, 0, -a);
    ceiling(st, v);
}

fn peal_board(st: &mut Stand, v: &View, axis: usize, at: f32, u: [f32; 2], seed: f32) {
    let (z0, z1) = (1.55, 2.45);
    let q = on_wall(v, axis, at, u, [z0, z1]);
    st.piece(
        &q,
        q[0],
        0.0,
        Look::wash([0.11, 0.1, 0.1], seed).ink(0.8).wet(0.2),
    );
    // the gilt frame and lettering: lines of gold too far up to read
    let inset = 0.06;
    let f = on_wall(
        v,
        axis,
        at,
        [u[0] + inset, u[1] - inset],
        [z0 + inset, z1 - inset],
    );
    for i in 0..4 {
        let (p, q2) = (f[i], f[(i + 1) % 4]);
        st.painted(
            &bar(p, q2, 1.3 * v.ppp),
            p,
            0.0,
            Look::wash([0.78, 0.6, 0.26], seed)
                .kind(Kind::Gilt)
                .ink(0.0),
        );
    }
    let rows = 7;
    for r in 0..rows {
        let z = z1 - 0.16 - r as f32 * (z1 - z0 - 0.3) / rows as f32;
        let w = if r == 0 {
            0.7
        } else {
            0.85 - 0.25 * crate::cut::hash(seed, r as f32)
        };
        let mid = 0.5 * (u[0] + u[1]);
        let half = 0.5 * (u[1] - u[0]) * w * 0.8;
        let l = on_wall(v, axis, at, [mid - half, mid + half], [z, z + 0.04]);
        st.painted(
            &l,
            l[0],
            0.0,
            Look::wash([0.76, 0.6, 0.27], seed + r as f32)
                .kind(Kind::Gilt)
                .ink(0.0),
        );
    }
}

fn window(st: &mut Stand, v: &View, axis: usize, at: f32) {
    // a lancet: straight sides and a pointed head, a stone surround
    let (u0, u1, z0, z1) = (-0.45, 0.45, 1.3, 2.35);
    let mut out = Vec::with_capacity(24);
    let mut glass = Vec::with_capacity(24);
    let p = |u: f32, z: f32| {
        if axis == 0 {
            v.at([at, u, z])
        } else {
            v.at([u, at, z])
        }
    };
    for (pts, g) in [(&mut out, 0.12), (&mut glass, 0.0)] {
        let (a0, a1) = (u0 - g, u1 + g);
        pts.push(p(a0, z0 - g));
        pts.push(p(a1, z0 - g));
        pts.push(p(a1, z1));
        for k in 1..8 {
            let t = k as f32 / 8.0;
            let u = a1 + (a0 - a1) * t;
            let z = z1 + (0.42 + g) * (PI * t).sin().powf(0.6);
            pts.push(p(u, z));
        }
        pts.push(p(a0, z1));
    }
    st.piece(
        &out,
        out[0],
        0.0,
        Look::wash([0.7, 0.66, 0.58], 21.0).wet(0.3),
    );
    st.painted(
        &glass,
        glass[0],
        0.0,
        Look::wash([0.62, 0.78, 0.86], 22.0)
            .kind(Kind::Glass)
            .ink(1.0),
    );
}

fn clock(st: &mut Stand, v: &View, axis: usize, at: f32) {
    let c3 = |u: f32, z: f32| if axis == 0 { [at, u, z] } else { [u, at, z] };
    let n = 20;
    let rim: Vec<[f32; 2]> = (0..n)
        .map(|i| {
            let a = TAU * i as f32 / n as f32;
            v.at(c3(0.0 + 0.32 * a.cos(), 2.0 + 0.32 * a.sin()))
        })
        .collect();
    st.piece(
        &rim,
        rim[0],
        0.0,
        Look::wash([0.93, 0.9, 0.8], 31.0).ink(1.3).wet(0.2),
    );
    // the hours' marks
    for k in 0..12 {
        let a = TAU * k as f32 / 12.0;
        let (r0, r1) = (if k % 3 == 0 { 0.22 } else { 0.26 }, 0.29);
        let p0 = v.at(c3(r0 * a.cos(), 2.0 + r0 * a.sin()));
        let p1 = v.at(c3(r1 * a.cos(), 2.0 + r1 * a.sin()));
        st.painted(
            &bar(p0, p1, 1.2 * v.ppp),
            p0,
            0.0,
            Look::wash(INK, 33.0).kind(Kind::Ink).ink(0.0),
        );
    }
    let c = v.at(c3(0.0, 2.0));
    for (len, ang, w) in [(0.15, 2.4f32, 2.0), (0.24, -1.2, 1.3)] {
        let tip = v.at(c3(len * ang.cos(), 2.0 + len * ang.sin()));
        st.painted(
            &bar(c, tip, w * v.ppp),
            c,
            0.0,
            Look::wash(INK, 32.0).kind(Kind::Ink).ink(0.0),
        );
    }
}

fn ceiling(st: &mut Stand, v: &View) {
    let a = AX;
    let q = quad(v, [[-a, -a, HC], [a, -a, HC], [a, a, HC], [-a, a, HC]]);
    st.painted(
        &q,
        q[0],
        0.0,
        Look::wash([0.78, 0.62, 0.42], 40.0)
            .kind(Kind::Wood)
            .wet(0.5),
    );
    // the boards' joints
    let boards = 11;
    for i in 1..boards {
        let x = -a + 2.0 * a * i as f32 / boards as f32;
        let (p0, p1) = (v.at([x, -a, HC]), v.at([x, a, HC]));
        st.painted(
            &bar(p0, p1, 0.9 * v.ppp),
            p0,
            0.0,
            Look::wash([0.32, 0.22, 0.14], 41.0)
                .kind(Kind::Ink)
                .ink(0.0),
        );
    }
    // two beams across, a little below the boards
    for y in [-1.55f32, 1.55] {
        let zb = HC - 0.18;
        let w = 0.2;
        let b = quad(
            v,
            [
                [-a, y - w, zb],
                [a, y - w, zb],
                [a, y + w, zb],
                [-a, y + w, zb],
            ],
        );
        st.piece(
            &b,
            b[0],
            0.0,
            Look::wash([0.45, 0.31, 0.2], 42.0 + y)
                .kind(Kind::Wood)
                .wet(0.3)
                .ink(1.1),
        );
    }
    for b in 0..N {
        hole(st, v, b);
    }
}

/// Rope `b`'s hole in the ceiling, a wooden boss round it.
fn hole(st: &mut Stand, v: &View, b: usize) {
    let an = angle(b);
    let h = v.at([RR * an.cos(), RR * an.sin(), HC]);
    let rr = v.width(0.12, HC);
    let ring = ellipse(h, [rr, rr], 14, 0.0);
    st.piece(
        &ring,
        h,
        0.0,
        Look::wash([0.5, 0.34, 0.2], 70.0 + b as f32)
            .kind(Kind::Wood)
            .ink(0.9),
    );
    let hole = ellipse(h, [rr * 0.45, rr * 0.45], 10, 0.0);
    st.painted(&hole, h, 0.0, Look::wash([0.12, 0.09, 0.07], 80.0).ink(0.0));
}

/// A strip of rope from `p0` to `p1` (world), its width at each end following the height, as one piece.
fn strip(v: &View, pts: &[[f32; 3]], wide: f32, out: &mut Vec<[f32; 2]>) {
    out.clear();
    let n = pts.len();
    let sc: Vec<[f32; 2]> = pts.iter().map(|&p| v.at(p)).collect();
    let side = |i: usize, s: f32| {
        let a = sc[i.saturating_sub(1)];
        let b = sc[(i + 1).min(n - 1)];
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let l = dx.hypot(dy).max(1e-3);
        let w = 0.5 * v.width(wide, pts[i][2]) * s;
        [sc[i][0] - dy / l * w, sc[i][1] + dx / l * w]
    };
    for i in 0..n {
        out.push(side(i, 1.0));
    }
    for i in (0..n).rev() {
        out.push(side(i, -1.0));
    }
}

/// Lays the moving pieces: the ropes, sallies and tail ends, the band's hands, the gilt.
pub fn moving(st: &mut Stand, v: &View, pose: &Pose, work: &mut Vec<[f32; 2]>) {
    crate::rose::rose(st, v, pose);
    // the ropes come down through their holes in the rose's garland
    for b in 0..N {
        hole(st, v, b);
    }
    // the band's cues under the ropes
    for b in 0..N {
        if !pose.bells[b].own {
            crate::marks::cue(st, v, b, &pose.bells[b]);
        }
    }
    for b in 0..N {
        rope(st, v, b, &pose.bells[b], work);
    }
    for b in 0..N {
        let bp = &pose.bells[b];
        if bp.hand > 0.01 {
            crate::hands::hands(st, v, b, bp);
        }
    }
    for b in 0..N {
        crate::marks::tally(st, v, b, &pose.bells[b], pose.big);
    }
    // a ringer's cue over everything of theirs, where a card kept on the screen comes in over the hands
    // (not while the result is shown, the cards big and the bells stood)
    for b in 0..N {
        if pose.bells[b].own && pose.big < 0.2 {
            crate::marks::cue(st, v, b, &pose.bells[b]);
        }
    }
    flecks(st, v, pose);
}

/// Gold leaf brushed off the rose as it is gilded: flakes drifting down towards the floor, turning over as
/// they fall, larger as they come nearer.
fn flecks(st: &mut Stand, v: &View, pose: &Pose) {
    let u = pose.flecks;
    if u <= 0.0 || u >= 1.0 {
        return;
    }
    let h = crate::cut::hash;
    for k in 0..pose.fleck_n.min(64) {
        let kf = k as f32;
        let a = TAU * h(kf, 1.0);
        let rose_m = crate::rose::layout(v, pose.big).r * HC / v.fs;
        let r0 = rose_m * (0.5 + 0.7 * h(kf, 2.0));
        let speed = 0.6 + 0.6 * h(kf, 3.0);
        let fall = (u * speed).min(1.0);
        let z = HC - 0.05 - (HC - 0.75) * fall * fall;
        let drift = 0.35 * fall * (h(kf, 4.0) - 0.5);
        let p = [r0 * a.cos() + drift, r0 * a.sin() - drift, z];
        let c = v.at(p);
        let s = v.width(0.06, z);
        let spin = TAU * (u * (1.5 + h(kf, 5.0)) + h(kf, 6.0));
        let w = s * spin.cos().abs().max(0.15);
        let o = [
            [c[0] - w, c[1] - s],
            [c[0] + w, c[1] - s * 0.8],
            [c[0] + w * 0.9, c[1] + s],
            [c[0] - w * 0.8, c[1] + s * 0.9],
        ];
        st.painted(
            &o,
            c,
            spin,
            Look::wash([0.86, 0.68, 0.28], 140.0 + kf)
                .kind(Kind::Gilt)
                .ink(0.0),
        );
    }
}

/// Where along bell `b`'s rope a height `z` is, its point in the world, with the rope's swing.
pub fn rope_point(b: usize, z: f32, sway: f32) -> [f32; 3] {
    let a = angle(b);
    // the swing grows towards the end of the rope, sideways round the circle
    let k = ((HC - z) / (HC - 0.5)).clamp(0.0, 1.2);
    let s = sway * k * k;
    [RR * a.cos() - a.sin() * s, RR * a.sin() + a.cos() * s, z]
}

/// The rope's end's height: down by the floor at handstroke, up by the hands at backstroke, jerked as pulled.
pub fn rope_end(bp: &BellPose) -> f32 {
    LIFT * bp.phi - 0.18 * bp.jerk * (1.0 - bp.phi) + 0.05 * bp.jerk * bp.phi
}

fn rope(st: &mut Stand, v: &View, b: usize, bp: &BellPose, work: &mut Vec<[f32; 2]>) {
    let end = rope_end(bp);
    let bottom = end.max(0.42);
    let mut pts = [[0.0f32; 3]; 7];
    for (i, p) in pts.iter_mut().enumerate() {
        let t = i as f32 / 6.0;
        let z = HC + (bottom - HC) * t;
        *p = rope_point(b, z, bp.sway);
    }
    let seed = 100.0 + b as f32;
    strip(v, &pts, 0.03 * FAT, work);
    let w = std::mem::take(work);
    st.piece(
        &w,
        w[0],
        0.3 * b as f32,
        Look::wash([0.74, 0.62, 0.44], seed)
            .kind(Kind::Rope)
            .ink(0.8),
    );
    *work = w;
    // the tail end: the rope's last half metre doubled back on itself into a loop, when it's in sight
    if end + 0.5 > 0.45 {
        let t0 = (end + 0.02).max(0.45);
        let t1 = end + 0.5;
        let tail = [
            rope_point(b, t1, bp.sway),
            rope_point(b, 0.5 * (t0 + t1), bp.sway),
            rope_point(b, t0, bp.sway),
        ];
        strip(v, &tail, 0.06 * FAT, work);
        let w = std::mem::take(work);
        st.piece(
            &w,
            w[0],
            0.3 * b as f32,
            Look::wash([0.7, 0.58, 0.4], seed + 0.5)
                .kind(Kind::Rope)
                .ink(0.9),
        );
        *work = w;
    }
    // the sally
    let (s0, s1) = (end + SALLY[0], end + SALLY[1]);
    if s1 > 0.45 {
        let mut sp = [[0.0f32; 3]; 5];
        for (i, p) in sp.iter_mut().enumerate() {
            let t = i as f32 / 4.0;
            *p = rope_point(b, s1 + (s0.max(0.45) - s1) * t, bp.sway);
        }
        strip(v, &sp, 0.095 * FAT, work);
        // the sally's ends taper into the rope
        let n = work.len();
        if n >= 10 {
            let half = n / 2;
            for &(i, j) in &[(0usize, n - 1), (half - 1, half)] {
                let (a, c) = (work[i], work[j]);
                let m = [0.5 * (a[0] + c[0]), 0.5 * (a[1] + c[1])];
                work[i] = [m[0] + (a[0] - m[0]) * 0.45, m[1] + (a[1] - m[1]) * 0.45];
                work[j] = [m[0] + (c[0] - m[0]) * 0.45, m[1] + (c[1] - m[1]) * 0.45];
            }
        }
        let a = angle(b);
        let w = std::mem::take(work);
        let origin = v.at(rope_point(b, s1, bp.sway));
        st.piece(
            &w,
            origin,
            -a,
            // the band's sallies in the tower's red, white and blue; a ringer's in their own colour
            if bp.own {
                Look::wash(crate::game::COLOURS[b], seed + 0.7)
                    .kind(Kind::Wool)
                    .wet(1.0)
                    .ink(1.4)
            } else {
                Look::wash([0.7, 0.1, 0.1], seed + 0.7)
                    .kind(Kind::Wool)
                    .wet(0.0)
                    .ink(0.9)
            },
        );
        *work = w;
        if bp.puff > 0.0 {
            puff(st, v, b, bp, 0.5 * (s0 + s1));
        }
    }
}

/// Chalk off the sally when a blow by hand is good: a few white flecks spreading and fading.
fn puff(st: &mut Stand, v: &View, b: usize, bp: &BellPose, z: f32) {
    let c = v.at(rope_point(b, z, bp.sway));
    let spread = v.width(0.05 + 0.25 * bp.puff, z);
    for k in 0..6 {
        let a = k as f32 * 1.1 + b as f32;
        let p = [c[0] + spread * a.cos(), c[1] + spread * a.sin()];
        let r = v.ppp * (2.6 - 2.0 * bp.puff).max(0.4);
        let o = ellipse(p, [r, r], 6, a);
        let mut look = Look::wash([1.0, 0.99, 0.95], 120.0 + k as f32)
            .kind(Kind::Card)
            .ink(0.0);
        look.wet = 0.0;
        st.painted(&o, p, 0.0, look);
    }
}
