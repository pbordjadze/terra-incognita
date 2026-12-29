//! The marks that keep the score and show the way, laid in the same wool as the meadow: the red yarn
//! along the top with a vole hung from it by the tail for each one caught this round, the best round's
//! blue button sewn on just past the last of them, three snowballs on the yarn's end for the misses
//! left (a miss knocks one off), and the knot flying up from the fox's jaws at a catch; a compass rose
//! stitched into the snow, its north arm red and the line the fox leaps best along in the shade's violet.

use crate::hunt::{self, ahead, Hunt};
use crate::scene::{BLACK, BUTTON, DRIFT, RED, SNOW, VOLE, WHITE};
use crate::wool::{Wool, Yarn};

/// The shade's violet: the line on the compass and the ring a crouch along it lays ahead.
pub const SHADE: Yarn = Yarn::new([0.42, 0.3, 0.7]).fuzz(0.2).alpha(0.85);
const LINE: Yarn = Yarn::new([0.34, 0.27, 0.6]).fuzz(0.15);
const BARK: Yarn = Yarn::new([0.28, 0.2, 0.16]).fuzz(0.3);
const TAIL: Yarn = Yarn::new([0.36, 0.28, 0.23]).fuzz(0.3);

/// Where the yarn runs and its slots: (y at the ends, x0, x1, the slot spacing, how many slots).
struct Line {
    y: f64,
    x0: f64,
    x1: f64,
    gap: f64,
    room: u32,
}

impl Line {
    fn new(half: [f64; 2], wanted: u32) -> Line {
        let (x0, x1) = (-half[0] + 0.25, half[0] - 0.25);
        // the right end keeps room for the snowballs; past it the voles hang closer
        let span = x1 - x0 - 0.35 - 0.75;
        let gap = (span / wanted.max(1) as f64).clamp(0.2, 0.36);
        Line {
            y: half[1] - 0.5,
            x0,
            x1,
            gap,
            room: (span / gap) as u32 + 1,
        }
    }
    /// The yarn's height at `x` (it sags in the middle).
    fn at_x(&self, x: f64) -> [f64; 2] {
        let u = ((x - self.x0) / (self.x1 - self.x0)).clamp(0.0, 1.0);
        [x, self.y - 0.1 * (std::f64::consts::PI * u).sin()]
    }
    fn slot(&self, i: u32) -> [f64; 2] {
        self.at_x(self.x0 + 0.3 + i.min(self.room - 1) as f64 * self.gap)
    }
}

/// The score: the yarn, its voles, the best round's button, the snowballs, the knot in flight.
pub fn yarn(w: &mut Wool, h: &Hunt, t: f64) {
    let half = w.view.half();
    let line = Line::new(half, h.knots.max(h.best + 1).max(6));
    let mut pts = [[0.0; 2]; 16];
    for (k, p) in pts.iter_mut().enumerate() {
        *p = line.at_x(line.x0 + (line.x1 - line.x0) * k as f64 / 15.0);
    }
    w.strand(&pts, 0.04, RED, 9000);
    // the knot on its way, and the slot it goes to stays empty till it gets there
    let flying = match h.prize {
        Some((_, a)) if a < hunt::PRIZE_FLY && h.knots > 0 => Some(a / hunt::PRIZE_FLY),
        _ => None,
    };
    let mut hung = h.knots - u32::from(flying.is_some());
    if let Some(n) = h.night {
        // in the dark the voles are taken down, last first
        hung = (hung as f64 * (1.0 - n / 1.4)).max(0.0).ceil() as u32;
    }
    for i in 0..hung.min(line.room) {
        // the newest swings a while from the knock of being hung
        let swing = match h.prize {
            Some((_, a)) if i + 1 == h.knots && a >= hunt::PRIZE_FLY => {
                let s = a - hunt::PRIZE_FLY;
                (s * 11.0).sin() * 0.5 * (-s * 3.0).exp()
            }
            _ => 0.03 * (t * 1.3 + i as f64).sin(),
        };
        hung_vole(w, line.slot(i), swing, 9100 + i as u64 * 10);
    }
    if h.best > 0 {
        // sewn on just past the best round's last vole: the mark to hang one more past
        let a = line.slot(h.best - 1);
        let c = line.at_x(a[0] + line.gap * 0.5);
        w.ring(c, [0.07, 0.07], 0.0, 0.035, BUTTON, 9500);
        w.tuft([c[0] - 0.022, c[1]], 0.014, BLACK, 4, 9501);
        w.tuft([c[0] + 0.022, c[1]], 0.014, BLACK, 4, 9502);
        w.strand(
            &[[c[0] - 0.035, c[1]], [c[0] + 0.035, c[1]]],
            0.016,
            RED,
            9503,
        );
    }
    snowballs(w, &line, h);
    if let (Some(u), Some((from, _))) = (flying, h.prize) {
        let to = line.slot(h.knots - 1);
        knot(w, from, to, u);
    }
}

/// A vole hung by its tail from the yarn at `c`, head down, swinging by `swing` (radians).
fn hung_vole(w: &mut Wool, c: [f64; 2], swing: f64, seed: u64) {
    let d = [swing.sin(), -swing.cos()];
    let z = 1.45;
    let at = |k: f64, side: f64| {
        [
            c[0] + (d[0] * k - d[1] * side) * z,
            c[1] + (d[1] * k + d[0] * side) * z,
        ]
    };
    w.tuft(c, 0.05, RED, 18, seed);
    w.strand(&[c, at(0.12, 0.0)], 0.018 * z, TAIL, seed + 1);
    w.strand(
        &[at(0.1, 0.0), at(0.2, 0.01), at(0.31, 0.0)],
        0.13 * z,
        VOLE,
        seed + 2,
    );
    w.tuft(at(0.335, 0.0), 0.03 * z, VOLE, 10, seed + 3);
    w.tuft(at(0.36, 0.0), 0.012 * z, BLACK, 4, seed + 4);
    for s in [-1.0, 1.0] {
        w.tuft(at(0.3, 0.035 * s), 0.01 * z, BLACK, 3, seed + 5);
        w.strand(
            &[at(0.27, 0.05 * s), at(0.29, 0.085 * s)],
            0.022 * z,
            VOLE,
            seed + 6,
        );
        w.strand(
            &[at(0.14, 0.05 * s), at(0.13, 0.09 * s)],
            0.014 * z,
            BLACK,
            seed + 7,
        );
    }
}

/// The misses left, as snowballs on the yarn's end; the one just knocked off falls away.
fn snowballs(w: &mut Wool, line: &Line, h: &Hunt) {
    let left = hunt::MISSES.saturating_sub(h.misses);
    for i in 0..hunt::MISSES {
        let mut c = line.at_x(line.x1 - 0.18 - i as f64 * 0.22);
        c[1] += 0.06;
        let fall = if i == left && h.since_miss < 0.8 && h.night.is_none() {
            h.since_miss / 0.8
        } else if i < left {
            0.0
        } else {
            continue;
        };
        c[1] -= 1.4 * fall * fall;
        c[0] += 0.15 * fall;
        let r = 0.1 * (1.0 - 0.5 * fall);
        w.wash(c, [c[0], c[1] + 0.06], r * 2.4, [0.4, 0.5, 0.82], 0.35);
        w.ring(c, [r, r], 0.0, 0.03, DRIFT, 9600 + i as u64);
        w.tuft(c, r, SNOW, 22, 9610 + i as u64);
        w.tuft(c, r * 0.6, WHITE, 10, 9620 + i as u64);
    }
}

/// The knot on its way from where the vole was taken (`from`, metres) to its slot on the yarn, `u` 0..1.
fn knot(w: &mut Wool, from: [f64; 2], to: [f64; 2], u: f64) {
    let e = u * u * (3.0 - 2.0 * u);
    let lift = 0.6 * (std::f64::consts::PI * e).sin();
    let p = [
        from[0] + (to[0] - from[0]) * e - lift * 0.3,
        from[1] + (to[1] - from[1]) * e + lift,
    ];
    // a red thread pulled up behind it from the hunt
    let back = [
        p[0] + (from[0] - p[0]) * 0.25,
        p[1] + (from[1] - p[1]) * 0.25,
    ];
    w.boil = 1.0;
    w.strand(&[back, p], 0.02, RED, 9700);
    w.tuft(p, 0.09, RED, 30, 9701);
    w.boil = 0.0;
}

/// A compass rose stitched into the snow at `c`: north red and lettered, the line ~20° east of it violet.
pub fn compass(w: &mut Wool, c: [f64; 2]) {
    for (k, &(b, l)) in [(0.0, 0.0), (90.0f64, 0.17), (180.0, 0.17), (270.0, 0.17)]
        .iter()
        .enumerate()
        .skip(1)
    {
        let d = ahead(b.to_radians());
        w.strand(
            &[c, [c[0] + d[0] * l, c[1] + d[1] * l]],
            0.03,
            BARK,
            9800 + k as u64,
        );
    }
    w.strand(&[c, [c[0], c[1] + 0.3]], 0.045, RED, 9804);
    // the line, both ways: the shade is seen facing either end of it
    let d = ahead(hunt::AXIS);
    w.strand(
        &[
            [c[0] - d[0] * 0.3, c[1] - d[1] * 0.3],
            [c[0] + d[0] * 0.42, c[1] + d[1] * 0.42],
        ],
        0.035,
        LINE,
        9805,
    );
    w.tuft(c, 0.035, BARK, 12, 9806);
    // an N in yarn above the north arm
    let n = [c[0] - 0.05, c[1] + 0.37];
    let (wd, ht) = (0.1, 0.13);
    w.strand(
        &[
            n,
            [n[0], n[1] + ht],
            [n[0] + wd, n[1]],
            [n[0] + wd, n[1] + ht],
        ],
        0.03,
        RED,
        9807,
    );
}
