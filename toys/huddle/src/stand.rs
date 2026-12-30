//! The penguins standing, seen from a camera raised a little over the ice and looking across it (as the
//! huddles at Atka Bay were filmed: from 12 m up and from the side, SOURCES.md), not from straight above:
//! each bird upright, a black back and head, the white front where it faces the camera, the gold of its
//! ears, drawn far to near so the near ones stand in front. Read by the printer, a bird is a figure of a
//! few characters' width and a dozen rows' height, as Kitty's cat was a figure of many characters: the
//! white fronts and the paper between heads part one bird from the next, so they can be counted.

use crate::flock::Penguin;
use toy_kit::paint::Painter;

/// The camera's look down onto the ice: the share of a metre's depth a metre across takes on the glass
/// (the sine of its elevation, 15°: low, so the near row stands as birds), and of a bird's height (the cosine).
pub const TILT: f32 = 0.26;
pub const RISE: f32 = 0.966;
/// An emperor standing hunched in a huddle, and its width (m).
const TALL: f32 = 1.0;
const WIDE: f32 = 0.14;

/// Where the ice and the birds are drawn: the point of the ice at the glass's middle (m), the glass
/// (points), points a metre across, and pixels a point.
pub struct View {
    pub eye: [f32; 2],
    pub size: [f64; 2],
    pub s: f32,
    pub k: f32,
}

impl View {
    /// The glass (pixels) at a point of the ice.
    pub fn ground(&self, p: [f32; 2]) -> [f32; 2] {
        [
            (self.size[0] as f32 * 0.5 + (p[0] - self.eye[0]) * self.s) * self.k,
            (self.size[1] as f32 * 0.5 + (p[1] - self.eye[1]) * self.s * TILT) * self.k,
        ]
    }
}

fn h(i: usize, n: u32) -> f32 {
    let x = (i as u32)
        .wrapping_mul(2_654_435_761)
        .wrapping_add(n.wrapping_mul(40_503));
    ((x ^ (x >> 15)).wrapping_mul(2_246_822_519) >> 8) as f32 / (1u32 << 24) as f32
}

/// Paints the birds' long shadows, then the birds, far to near (`order` is a scratch list).
pub fn paint(
    p: &mut Painter,
    birds: &[Penguin],
    v: &View,
    shadow: [f32; 2],
    order: &mut Vec<usize>,
) {
    let m = v.s * v.k;
    // the low sun in the north, behind the camera: each shadow falls south, away up the glass, and a
    // little west (right)
    for b in birds {
        let a = v.ground(b.p);
        let z = v.ground([b.p[0] + shadow[0] * 0.35, b.p[1] - shadow[1]]);
        p.line(a, z, 0.12 * m, 0.08 * m, [0.20, 0.26, 0.45, 0.18]);
    }
    order.clear();
    order.extend(0..birds.len());
    order.sort_by(|&a, &b| birds[a].p[1].total_cmp(&birds[b].p[1]));
    for &i in order.iter() {
        bird(p, &birds[i], i, v);
    }
}

fn bird(p: &mut Painter, b: &Penguin, i: usize, v: &View) {
    let m = v.s * v.k;
    let size = 0.9 + 0.2 * h(i, 1);
    let tall = TALL * size * RISE * m;
    let wide = WIDE * size * m;
    let f = b.face;
    // the waddle: a sway side to side as it walks or steps
    let stepping = if b.step < 1.4 { 0.6 } else { 0.0 };
    let sway = (b.gait).sin() * 0.03 * m * b.moving.max(stepping);
    let g = v.ground(b.p);
    let up = |x: f32, y: f32| [g[0] + x * wide + sway, g[1] - y * tall];
    // inside the huddle its head is down on its chest; in the wind or walking it stands up
    let shown = (0.30 + 0.7 * b.exposed.max(b.moving)) * (0.6 + 0.4 * h(i, 3));
    let neck = 0.80 + 0.08 * shown;
    // the back: black under a dusting of the blizzard's snow, so greyer than the head (which the bird
    // keeps tucked and shaken clean); frosted more where the wind has caught it
    let tone = 0.85 + 0.3 * h(i, 4);
    let dust = 0.07 + 0.05 * h(i, 6);
    let back = [dust * tone, (dust + 0.02) * tone, (dust + 0.06) * tone, 1.0];
    // first a rim of the snow's light round it, which parts it from the birds behind (the printer
    // leaves paper there, so each bird is a figure of its own)
    let rim = [0.92, 0.93, 0.96, 1.0];
    let edge = 0.22 * wide;
    p.line(up(0.0, 0.2), up(0.0, 0.62), wide + edge, 0.6, rim);
    p.disc(up(f[0] * 0.35, neck), 0.55 * wide + edge, 0.6, rim);
    p.line(up(0.0, 0.2), up(0.0, 0.62), wide, 0.6, back);
    // the white front, where it faces the camera (north, toward the glass's foot): full face on, a sliver
    // from the side, none from behind
    let toward = f[1];
    let front = ((toward + 0.35) / 0.9).clamp(0.0, 1.0);
    if front > 0.0 {
        let x = f[0] * 0.45;
        let r = wide * (0.35 + 0.4 * front);
        let cream = [0.93, 0.92, 0.86, 1.0];
        p.line(up(x, 0.16), up(x * 0.8, 0.58), r, 0.6, cream);
    }
    // the low sun on the round of the back; a step shrugs it, so a wave of steps runs as a ripple of
    // light through the huddle
    let shrug = if b.step < 1.4 {
        (std::f32::consts::PI * b.step / 1.4).sin()
    } else {
        0.0
    };
    let sheen = [0.46, 0.52, 0.66, 0.12 + 0.2 * h(i, 5) + 0.55 * shrug];
    p.line(
        up(-0.45, 0.45),
        up(-0.4, 0.7),
        0.25 * wide,
        0.2 * wide,
        sheen,
    );
    if b.frost > 0.02 {
        let fr = [0.90, 0.94, 0.99, 0.85 * b.frost];
        p.line(
            up(-f[0] * 0.3, 0.5),
            up(-f[0] * 0.2, 0.76),
            0.6 * wide,
            0.3 * wide,
            fr,
        );
    }
    // the head, its gold ear patches, the bill
    let head = up(f[0] * 0.35, neck);
    let hr = 0.55 * wide;
    p.disc(head, hr, 0.6, [0.05, 0.05, 0.07, 1.0]);
    let gold = [0.98, 0.80, 0.36, 0.9 * (0.5 + 0.5 * shown)];
    for side in [-1.0f32, 1.0] {
        // an ear patch shows on each side of a bird facing the camera or away, one from the side
        let seen = if side * f[0] > 0.3 { 0.0 } else { 1.0 };
        if seen > 0.0 {
            let x = side * (1.0 - f[0].abs()) * 0.5 - f[0] * 0.15;
            let a = [head[0] + x * hr, head[1] + 0.1 * hr];
            let z = [head[0] + x * hr * 1.1, head[1] + 1.1 * hr];
            p.line(a, z, 0.28 * hr, 0.2 * hr, gold);
        }
    }
    // the bill, along the way it faces across the glass, a little down
    let bx = f[0] * 1.6 * hr + 0.2 * hr * f[0].signum();
    let bill = [head[0] + bx, head[1] + 0.35 * hr];
    p.line(head, bill, 0.18 * hr, 0.6, [0.12, 0.10, 0.10, 1.0]);
    p.line(
        [head[0] + bx * 0.5, head[1] + 0.2 * hr],
        bill,
        0.1 * hr,
        0.6,
        [0.95, 0.55, 0.42, 1.0],
    );
}
