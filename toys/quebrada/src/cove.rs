//! The sea as a newcomer must read it: the swell coming in from far out (each crest a row of inked
//! scallops, the big ones of a set breaking white), the fisherman's boat moored out where the diver on the
//! ledge must see his wave go by, the surge pouring into the gulch as a white front, the rocks on either
//! side of the landing that stand out of the water when the gulch has drained and go under when a surge
//! fills it, and the held beat of an entry: a burst of spray (or of sand) drawn as the cartoons drew an
//! impact.

use crate::cel::{Ink, Rgb, INK, WHITE};
use crate::scene::{surface, Moment};
use crate::sea::{self, Rng};
use crate::show::{self, Grade, LAND};

/// The horizon and the mouth of the gulch, as the far sea is drawn (m up the picture), and the
/// perspective's distance (m).
pub const HORIZON: f64 = 23.0;
const MOUTH: f64 = 0.6;
const PERSPECTIVE: f64 = 40.0;
/// Where a surge's front starts rolling in from (m from the cliff's foot): past the screen's right.
pub const SURGE_FROM: f64 = 22.0;

const SEA_DARK: Rgb = [0.07, 0.26, 0.36];
const SEA_LIGHT: Rgb = [0.55, 0.78, 0.76];
const ROCK: Rgb = [0.34, 0.20, 0.13];
const ROCK_LIT: Rgb = [0.66, 0.42, 0.26];
const BARNACLE: Rgb = [0.88, 0.84, 0.72];
const SAND: Rgb = [0.93, 0.74, 0.46];

/// The rocks either side of the landing (x, top above the mean level, radius; m): out of the water in
/// the trough, under it in a surge; the divers aim for the deep hole between them.
const ROCKS: [(f64, f64, f64); 4] = [
    (3.3, 2.0, 1.0),
    (6.9, 2.2, 1.0),
    (8.6, 1.5, 0.9),
    (11.0, 1.9, 1.1),
];

/// The rock the diver sits on, dazed, after the shallows (x, its top; m): the second of `ROCKS`.
pub const SEAT: (f64, f64) = (ROCKS[1].0, ROCKS[1].1);

/// Where the fisherman's boat should be moored for a dive lasting `fall`: as far out as a crest is when
/// a diver pushed off now meets its surge (crests reach the mouth half a second before the surge peaks,
/// and the best entry is just after the peak).
pub fn boat_mark(fall: f64) -> f64 {
    ((fall - 0.65) * sea::SPEED).max(0.6)
}

/// How far up the picture a thing `d` m out at sea sits, and its scale.
fn far(d: f64) -> (f64, f64) {
    let s = PERSPECTIVE / (PERSPECTIVE + d.max(0.0));
    (HORIZON - (HORIZON - MOUTH) * s, s)
}

/// The far swell, drawn from the horizon in, with the boat among the crests at its mooring.
pub fn swell(ink: &mut Ink, m: &Moment) {
    let mut list = [(0.0f64, 0.0f64); 24];
    let mut n = 0;
    for (d, lift) in m.sea.crests(m.t) {
        if d <= 600.0 && n < list.len() {
            list[n] = (d, lift);
            n += 1;
        }
    }
    let list = &mut list[..n];
    list.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut boat_drawn = false;
    // the boat rides the crests near it: lifted and tipped by each as it passes
    let mut lift_at_boat = 0.0;
    let mut tip = 0.0;
    for &(d, lift) in list.iter() {
        let u = (d - m.boat) / 3.0;
        let k = (-u * u).exp();
        lift_at_boat += (0.2 + 0.32 * lift) * k;
        tip += 0.12 * lift * k * u.signum() * u.abs().min(1.0);
    }
    for &(d, lift) in list.iter() {
        if !boat_drawn && d < m.boat {
            boat(ink, m, lift_at_boat, tip);
            boat_drawn = true;
        }
        crest(ink, d, lift);
    }
    if !boat_drawn {
        boat(ink, m, lift_at_boat, tip);
    }
    // his wave: a big crest of a set glints as it lifts the boat
    for &(d, lift) in list.iter() {
        let u = (d - m.boat) / 3.5;
        if lift > 2.4 && u.abs() < 1.8 {
            glint(ink, m, d, (-u * u).exp());
        }
    }
}

/// A cartoon's glint, a four-pointed star of white with its ink, on the crest at the boat's bow.
fn glint(ink: &mut Ink, m: &Moment, d: f64, k: f64) {
    let (y, s) = far(d);
    let c = [ink.l.right() - 9.0, y + 0.9 * s];
    let r = (0.7 + 2.0 * k) * (0.85 + 0.15 * (m.t * 20.0).sin());
    ink.rigid = Some(c);
    ink.limb([c[0] - r, c[1]], [c[0] + r, c[1]], 0.13, WHITE);
    ink.limb([c[0], c[1] - r * 1.3], [c[0], c[1] + r * 1.3], 0.13, WHITE);
    // the short diagonals of a cartoon twinkle
    let d = 0.45 * r;
    ink.limb([c[0] - d, c[1] - d], [c[0] + d, c[1] + d], 0.07, WHITE);
    ink.limb([c[0] - d, c[1] + d], [c[0] + d, c[1] - d], 0.07, WHITE);
    ink.blob(c, 0.3 + 0.15 * k, WHITE);
    ink.rigid = None;
}

fn crest(ink: &mut Ink, d: f64, lift: f64) {
    let (l, r) = (ink.l.left() - 1.0, ink.l.right() + 1.0);
    let (y, s) = far(d);
    let tall = (0.35 + 0.55 * lift) * s;
    let bow = |x: f64| 0.3 * s * (x * 0.25 + d * 0.04).sin();
    let rad = tall * 0.7;
    let white = if lift > 2.4 {
        ((90.0 - d) / 90.0).clamp(0.0, 1.0)
    } else {
        0.0
    };
    if rad * ink.l.k > 2.5 {
        // the swell's top as the cartoons drew water: a row of inked scallops, white on a set's crest
        let step = rad * 1.5;
        let mut x = l;
        let mut rr = Rng::new((lift * 1e4) as u64 ^ 0xA5);
        while x < r {
            let c = if rr.unit() < white * 0.8 {
                WHITE
            } else {
                SEA_LIGHT
            };
            ink.blob([x, y + bow(x) + tall * 0.1], rad, c);
            x += step * rr.range(0.8, 1.2);
        }
    }
    let n = 10;
    for i in 0..n {
        let x0 = l + (r - l) * i as f64 / n as f64;
        let x1 = l + (r - l) * (i + 1) as f64 / n as f64;
        let (a, b) = ([x0, y + bow(x0)], [x1, y + bow(x1)]);
        // the back of the swell in shadow, under the scallops' feet
        ink.wash(
            [a[0], a[1] - tall * 0.35],
            [b[0], b[1] - tall * 0.35],
            tall * 0.55,
            SEA_DARK,
            1.0,
        );
        if rad * ink.l.k <= 2.5 {
            ink.stroke(
                [a[0], a[1] + tall * 0.4],
                [b[0], b[1] + tall * 0.4],
                ink.line * (0.4 + s as f32),
            );
        }
    }
}

/// The fisherman's boat: a red hull, the man in his hat, an oar; rowing while it moves to a new mooring.
fn boat(ink: &mut Ink, m: &Moment, lift: f64, tip: f64) {
    let (y, s) = far(m.boat);
    let x = ink.l.right() - 6.5;
    let size = 2.1 * s;
    let y = y + lift * s + 0.15 * size;
    let tilt = tip.clamp(-0.5, 0.5);
    ink.rigid = Some([x, y]);
    let bow = [x + 1.1 * size, y + 0.25 * size + tilt * size];
    let stern = [x - 1.0 * size, y + 0.2 * size - tilt * size];
    ink.limb(stern, bow, 0.28 * size, [0.80, 0.24, 0.16]);
    ink.paint(
        [stern[0], stern[1] + 0.12 * size],
        [bow[0], bow[1] + 0.12 * size],
        0.1 * size,
        [0.97, 0.88, 0.62],
    );
    // the fisherman, sitting, his hat; the oar going round while he rows
    let man = [x - 0.15 * size, y + 0.75 * size];
    ink.limb(
        [man[0], man[1] - 0.35 * size],
        man,
        0.2 * size,
        [0.95, 0.92, 0.84],
    );
    ink.blob(
        [man[0], man[1] + 0.3 * size],
        0.17 * size,
        [0.98, 0.62, 0.42],
    );
    ink.limb(
        [man[0] - 0.55 * size, man[1] + 0.45 * size],
        [man[0] + 0.55 * size, man[1] + 0.45 * size],
        0.07 * size,
        [0.97, 0.82, 0.50],
    );
    ink.blob(
        [man[0], man[1] + 0.58 * size],
        0.14 * size,
        [0.97, 0.82, 0.50],
    );
    let a = if m.rowing > 0.0 {
        0.6 * (m.t * 6.0).sin()
    } else {
        0.3
    };
    let grip = [man[0] + 0.2 * size, man[1] - 0.1 * size];
    let blade = [
        grip[0] + 1.3 * size * a.cos(),
        grip[1] - 1.0 * size * (0.6 + 0.4 * a.sin()),
    ];
    ink.limb(grip, blade, 0.045 * size, [0.45, 0.28, 0.15]);
    ink.rigid = None;
}

/// The rocks either side of the landing, painted before the gulch's water so the water covers what is
/// under it: their tops stand out when the gulch has drained and go under when a big surge fills it.
pub fn rocks(ink: &mut Ink) {
    for &(x, top, r) in &ROCKS {
        let foot = crate::scene::bed(x) - 0.2;
        // a boulder: broad and low, a smaller one leaning on it, set on the floor
        ink.limb([x - 0.5 * r, foot], [x - 0.3 * r, top - r], r, ROCK);
        ink.limb(
            [x + 0.4 * r, foot],
            [x + 0.7 * r, top - 1.5 * r],
            0.8 * r,
            ROCK,
        );
        ink.paint([x - 0.5 * r, foot], [x - 0.3 * r, top - r], r, ROCK);
        // the low sun on its top and a pale tide-wet streak
        ink.paint(
            [x - 0.55 * r, top - 0.5 * r],
            [x + 0.05 * r, top - 0.35 * r],
            r * 0.3,
            ROCK_LIT,
        );
        ink.paint(
            [x - 1.1 * r, top - 1.6 * r],
            [x + 0.3 * r, top - 1.7 * r],
            0.07,
            BARNACLE,
        );
    }
}

/// A surge pouring into the gulch: a white front rolling in from the mouth across the water to the
/// cliff's foot in the second before its peak, sized by its wave.
pub fn bores(ink: &mut Ink, m: &Moment) {
    if !m.sea.on[sea::FILLS] {
        return;
    }
    for w in &m.sea.waves {
        let u = m.t - w.at;
        if !(-1.2..0.15).contains(&u) || w.lift < 1.0 {
            continue;
        }
        let front = SURGE_FROM * (-u / 1.2).max(0.0);
        let size = (w.lift / 3.6).min(1.2);
        let mut rr = Rng::new((w.at * 100.0) as u64);
        for i in 0..14 {
            let x = front + 3.2 * size * i as f64 / 14.0 + rr.range(-0.2, 0.2);
            let y = surface(m, x) + 0.15 + 0.35 * size * (1.0 - i as f64 / 14.0);
            ink.blob([x, y], (0.25 + 0.35 * rr.unit()) * size, WHITE);
        }
    }
}

/// The hold on an entry's first drawing: spikes of white spray (a dive into the surge) or a smaller
/// splash (clean water), or a puff of sand and a jagged bonk (the shallows), round where he went in.
pub fn impact(ink: &mut Ink, m: &Moment) {
    if m.t < m.entered || m.t >= m.entered + m.hold {
        return;
    }
    let level = m.sea.level(m.entered);
    let (spikes, inner, outer, col, at) = match m.entry {
        Grade::White => (16, 1.6, 7.5, WHITE, [LAND, level + 0.4]),
        Grade::Clean => (10, 1.1, 4.0, WHITE, [LAND, level + 0.3]),
        Grade::Shallow => (9, 0.9, 3.6, SAND, [LAND, crate::scene::bed(LAND) + 0.6]),
    };
    ink.rigid = Some(at);
    let mut rr = Rng::new((m.entered * 333.0) as u64);
    for i in 0..spikes {
        // a fan upward, as the cartoons drew a splash's moment: long and short in turn
        let a = std::f64::consts::PI * (0.04 + 0.92 * (i as f64 + 0.5) / spikes as f64);
        let long = if i % 2 == 0 { 1.0 } else { 0.62 };
        let len = outer * long * rr.range(0.85, 1.1);
        let (s, c) = a.sin_cos();
        let p = [at[0] + c * inner, at[1] + s * inner * 0.8];
        let q = [at[0] + c * len, at[1] + s * len];
        let w = if m.entry == Grade::Shallow { 0.22 } else { 0.3 };
        ink.limb(p, q, w, col);
    }
    if m.entry == Grade::Shallow {
        // the bonk: a jagged star of ink and sand where his head met the floor
        for k in 0..6 {
            let a = k as f64 * std::f64::consts::PI / 3.0 + 0.3;
            let q = [at[0] + 1.1 * a.cos(), at[1] + 1.1 * a.sin()];
            ink.limb(at, q, 0.16, INK);
        }
        ink.blob(at, 0.5, SAND);
    } else {
        ink.blob(at, inner * 0.9, col);
    }
    ink.rigid = None;
}

/// How long an entry's first drawing is held (s): the beat the crowd and the band land on.
pub fn hold(g: Grade) -> f64 {
    match g {
        Grade::White => 0.33,
        Grade::Clean => 0.17,
        Grade::Shallow => 0.33,
    }
}

/// The boat's mooring for the diver now on the ledge (m out at sea).
pub fn mooring(show: &show::Show, sea: &sea::Sea) -> f64 {
    boat_mark(show.fall(sea))
}
