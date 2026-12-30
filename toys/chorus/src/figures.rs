//! The birds' shapes: a small perched silhouette for each kind of singer, so the dawn's birds are birds in the
//! light, not points that could be taken for a town's lamps. Each kind has its own build (the thrush upright,
//! the wren's tail cocked, the dove's small head and long tail, the magpie's and the robin-chat's long tails,
//! the kookaburra's big head and bill, the cardinal's crest) and each bird its own size, lean and facing, so no
//! two in a row are one stamp.

use crate::songs::Song;
use toy_kit::paint::Painter;

/// A kind's build, in units (a bird is about fourteen long), facing right.
#[derive(Clone, Copy, Debug)]
pub struct Build {
    /// the body's tilt from level (radians; up is head up)
    pub lean: f32,
    /// half the body's length, its half-thickness, the head's radius
    pub body: f32,
    pub girth: f32,
    pub head: f32,
    /// the tail's length and how far it is cocked up from the body's line (radians)
    pub tail: f32,
    pub cock: f32,
    /// the bill's length and half-thickness
    pub beak: f32,
    pub bill: f32,
    pub crest: bool,
}

const fn build(
    lean: f32,
    body: f32,
    girth: f32,
    head: f32,
    tail: f32,
    cock: f32,
    beak: f32,
) -> Build {
    Build {
        lean,
        body,
        girth,
        head,
        tail,
        cock,
        beak,
        bill: 0.45,
        crest: false,
    }
}

/// The build of a kind of singer.
pub fn of_kind(song: Song) -> Build {
    use Song::*;
    match song {
        Robin | AmRobin => build(0.42, 3.0, 2.5, 1.9, 4.0, -0.3, 1.4),
        Blackbird => build(0.3, 3.5, 2.3, 1.8, 5.2, -0.2, 1.7),
        Thrush => build(0.68, 3.6, 2.6, 1.8, 4.2, -0.45, 1.7),
        Wren | BushWarbler => build(0.12, 2.5, 2.4, 1.7, 3.0, 1.25, 1.5),
        Cardinal => Build {
            crest: true,
            bill: 0.8,
            ..build(0.35, 3.1, 2.4, 2.0, 5.0, -0.25, 1.3)
        },
        Sparrow => Build {
            crest: true,
            ..build(0.3, 2.9, 2.4, 1.9, 3.8, -0.15, 1.2)
        },
        Dove => build(0.08, 4.0, 2.8, 1.45, 5.6, -0.15, 1.0),
        RobinChat | Koel => build(0.32, 3.4, 2.3, 1.85, 6.6, -0.3, 1.6),
        MagpieRobin => build(0.28, 3.3, 2.3, 1.8, 6.2, 0.55, 1.6),
        Magpie => build(0.3, 3.7, 2.5, 1.9, 7.2, -0.2, 2.0),
        Kookaburra => Build {
            bill: 0.9,
            ..build(0.45, 3.5, 2.9, 2.7, 4.2, -0.55, 3.2)
        },
    }
}

/// How one bird stands now: where (pixels), its scale (pixels a unit), facing (1 right, -1 left), its own
/// lean on top of its kind's, how far its head is up singing (0..1) and its bill open (0..1).
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub c: [f32; 2],
    pub s: f32,
    pub dir: f32,
    pub lean: f32,
    pub head_up: f32,
    pub gape: f32,
}

/// A bird's own size, lean and facing from its seed: the same bird the same every frame (some birds half
/// as big again as others, some hunched, some upright).
pub fn individual(seed: u32) -> (f32, f32, f32) {
    let h = seed.wrapping_mul(0x9E37_79B9) ^ (seed >> 15);
    let a = (h >> 8 & 0xFF) as f32 / 255.0;
    let b = (h >> 16 & 0xFF) as f32 / 255.0;
    let dir = if h & 0x10 == 0 { 1.0 } else { -1.0 };
    (0.72 + 0.62 * a * a.sqrt(), (b - 0.5) * 0.6, dir)
}

/// How a bird holds its head while it doesn't sing (0 down at rest .. about half up, looking about).
pub fn rest_head(seed: u32) -> f32 {
    let h = seed.wrapping_mul(0x85EB_CA6B) ^ (seed >> 13);
    let u = (h >> 24) as f32 / 255.0;
    if u < 0.4 {
        0.0
    } else {
        0.5 * (u - 0.4) / 0.6
    }
}

/// The tip of the bill (pixels) and the way it points (a unit vector), for the song to leave from.
pub fn bill_tip(b: &Build, q: &Pose) -> ([f32; 2], [f32; 2]) {
    let f = Frame::new(b, q);
    let (h, d) = f.head_and_bill(b, q);
    let tip = f.at(
        h[0] + d[0] * (b.head + b.beak),
        h[1] + d[1] * (b.head + b.beak),
    );
    (tip, [q.dir * d[0], -d[1]])
}

/// Local units to pixels: x forward along the facing, y up.
struct Frame {
    c: [f32; 2],
    s: f32,
    dir: f32,
    a: [f32; 2],
    n: [f32; 2],
}

impl Frame {
    fn new(b: &Build, q: &Pose) -> Frame {
        let th = b.lean + q.lean;
        let (sn, cs) = th.sin_cos();
        Frame {
            c: q.c,
            s: q.s,
            dir: q.dir,
            a: [cs, sn],
            n: [-sn, cs],
        }
    }

    fn at(&self, x: f32, y: f32) -> [f32; 2] {
        [self.c[0] + self.dir * x * self.s, self.c[1] - y * self.s]
    }

    /// along the body by `u`, across it by `v`
    fn body(&self, u: f32, v: f32) -> [f32; 2] {
        [self.a[0] * u + self.n[0] * v, self.a[1] * u + self.n[1] * v]
    }

    /// The head's centre and the bill's direction (local), the head raised as it sings.
    fn head_and_bill(&self, b: &Build, q: &Pose) -> ([f32; 2], [f32; 2]) {
        let h = self.body(b.body * 0.95, b.girth * 0.55 + b.head * 0.35);
        let h = [h[0] - 0.3 * q.head_up, h[1] + 0.9 * q.head_up];
        let ang = 0.25 * (b.lean + q.lean) + 0.45 * q.head_up - 0.08;
        let (sn, cs) = ang.sin_cos();
        (h, [cs, sn])
    }
}

/// The bird: its twig and legs, tail, body, head, bill (and crest), all in `fill`; with `edge`, an outline
/// first `rim` units wider, so a pale bird reads on pale ground and a dark one on the night.
pub fn silhouette(
    p: &mut Painter,
    b: &Build,
    q: &Pose,
    fill: [f32; 4],
    edge: Option<([f32; 4], f32)>,
) {
    if !(q.c[0].is_finite() && q.c[1].is_finite() && q.s.is_finite()) || q.s <= 0.0 {
        return;
    }
    let f = Frame::new(b, q);
    let s = q.s;
    let hind = f.body(-b.body, 0.0);
    let chest = f.body(b.body * 0.7, 0.0);
    // the tail from the hind end, back along the body and cocked up or down
    let th = std::f32::consts::PI + b.lean + q.lean - b.cock;
    let tail = [hind[0] + th.cos() * b.tail, hind[1] + th.sin() * b.tail];
    let (head, bill) = f.head_and_bill(b, q);
    let root = [
        head[0] + bill[0] * b.head * 0.7,
        head[1] + bill[1] * b.head * 0.7,
    ];
    let tip = [root[0] + bill[0] * b.beak, root[1] + bill[1] * b.beak];
    let open = 0.35 * q.gape * b.beak;
    let under = [tip[0] + bill[1] * open, tip[1] - bill[0] * open];
    let foot = -(b.girth + 1.5);
    let mut draw = |grow: f32, c: [f32; 4]| {
        let soft = 0.45 * s;
        p.line(
            f.at(-b.body * 0.9, foot),
            f.at(b.body * 1.2, foot),
            (0.32 + grow) * s,
            soft,
            c,
        );
        for x in [-0.4, 0.6] {
            p.line(
                f.at(x, -b.girth * 0.6),
                f.at(x + 0.2, foot),
                (0.22 + grow) * s,
                soft,
                c,
            );
        }
        p.line(
            f.at(hind[0], hind[1]),
            f.at(tail[0], tail[1]),
            (0.75 + grow) * s,
            soft,
            c,
        );
        p.line(
            f.at(hind[0], hind[1]),
            f.at(chest[0], chest[1]),
            (b.girth + grow) * s,
            soft,
            c,
        );
        p.disc(f.at(head[0], head[1]), (b.head + grow) * s, soft, c);
        p.line(
            f.at(root[0], root[1]),
            f.at(tip[0], tip[1]),
            (b.bill * 0.6 + grow) * s,
            soft,
            c,
        );
        if q.gape > 0.05 {
            p.line(
                f.at(root[0], root[1]),
                f.at(under[0], under[1]),
                (b.bill * 0.5 + grow) * s,
                soft,
                c,
            );
        }
        if b.crest {
            let top = [head[0] - 0.5, head[1] + b.head * 0.9];
            let peak = [
                head[0] - b.head * 1.1,
                head[1] + b.head * 1.75 + 0.4 * q.head_up,
            ];
            p.line(
                f.at(top[0], top[1]),
                f.at(peak[0], peak[1]),
                (0.5 + grow) * s,
                soft,
                c,
            );
        }
    };
    if let Some((c, rim)) = edge {
        draw(rim, c);
    }
    draw(0.0, fill);
}

/// A song leaving the bill: two short arcs running out ahead of it, the newer inside, each fading as it goes
/// (fast enough that the red exposure and the green catch it at different sizes, so it fringes).
pub fn song_arcs(
    p: &mut Painter,
    tip: [f32; 2],
    d: [f32; 2],
    age: f64,
    reach: f32,
    width: f32,
    c: [f32; 4],
) {
    if !(age.is_finite() && age >= 0.0 && reach.is_finite() && reach > 0.0) {
        return;
    }
    let base = d[1].atan2(d[0]);
    for k in 0..2 {
        let u = ((age / 0.3).fract() as f32 + k as f32) * 0.5;
        if u >= 1.0 {
            continue;
        }
        let r = reach * (0.2 + 0.8 * u);
        let a = c[3] * (1.0 - u) * (1.0 - u) * (age as f32 / 0.1).min(1.0);
        let pt = |t: f32| {
            let ang = base + t;
            [tip[0] + ang.cos() * r, tip[1] + ang.sin() * r]
        };
        let span = 0.6;
        for j in 0..3 {
            let t0 = -span + 2.0 * span * j as f32 / 3.0;
            let t1 = -span + 2.0 * span * (j + 1) as f32 / 3.0;
            p.line(pt(t0), pt(t1), width, width * 0.8, [c[0], c[1], c[2], a]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_is_about_a_bird_long_and_birds_differ() {
        for k in 0..crate::songs::KINDS {
            let b = of_kind(Song::from_u8(k).unwrap());
            let len = 2.0 * b.body + b.tail + b.head;
            assert!((9.0..19.0).contains(&len), "{k} {len}");
        }
        let a: Vec<_> = (0..20u32).map(|i| individual(i * 7919)).collect();
        assert!(a.iter().any(|x| x.2 > 0.0) && a.iter().any(|x| x.2 < 0.0));
        let sizes: Vec<f32> = a.iter().map(|x| x.0).collect();
        let (lo, hi) = sizes
            .iter()
            .fold((9.0f32, 0.0f32), |m, x| (m.0.min(*x), m.1.max(*x)));
        assert!(hi - lo > 0.2, "{lo} {hi}");
    }

    #[test]
    fn the_bill_points_ahead_of_the_facing() {
        let b = of_kind(Song::Robin);
        for dir in [1.0, -1.0] {
            let q = Pose {
                c: [100.0, 100.0],
                s: 2.0,
                dir,
                lean: 0.0,
                head_up: 0.0,
                gape: 0.0,
            };
            let (tip, d) = bill_tip(&b, &q);
            assert!((tip[0] - 100.0) * dir > 0.0 && d[0] * dir > 0.0);
        }
    }
}
