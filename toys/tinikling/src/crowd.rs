//! The fiesta round the dance: the crowd packed on every side as the cartoonist packed his weekend
//! panels, one face among them his own kind of joke (it waves when a round beats the best), the town
//! behind (the church front, coconut palms, a house on stilts), and over it all the strings of paper
//! flags a round hangs, a bar a flag, with a star lantern where the best round reached.

use crate::dance::FLAGS_MAX;
use crate::figure::{self, Hair};
use crate::pencil::{Pencil, Rng};
use crate::scene::{depth, v, Pose};
use std::f64::consts::{PI, TAU};

/// One of the crowd: where they stand (x, z), how tall, what they are.
#[derive(Clone, Copy)]
struct Watcher {
    x: f64,
    z: f64,
    tall: f64,
    kind: u8,
    seed: u64,
}

/// The crowd, nearest last (so the near overlap the far), the same every drawing.
pub struct Crowd {
    folk: Vec<Watcher>,
    /// which of them is the hidden one
    hidden: usize,
}

impl Default for Crowd {
    fn default() -> Self {
        Crowd::new()
    }
}

impl Crowd {
    pub fn new() -> Crowd {
        let mut r = Rng::new(0x1953);
        let mut folk = Vec::new();
        // a far bank behind the far clapper, two rows
        for row in 0..2 {
            let z = 3.2 + row as f64 * 0.75;
            let n = 7 + row;
            for i in 0..n {
                let x = -2.4 + 4.8 * (i as f64 + 0.5 + r.signed() * 0.25) / n as f64;
                folk.push(Watcher {
                    x: x * (1.0 + 0.1 * row as f64),
                    z: z + r.signed() * 0.15,
                    tall: 1.45 + 0.25 * r.unit(),
                    kind: (r.unit() * 4.0) as u8,
                    seed: (row * 31 + i) as u64,
                });
            }
        }
        // the sides, standing two deep, down the length of the plaza
        for side in [-1.0, 1.0] {
            for row in 0..2 {
                for i in 0..6 {
                    let z = 2.7 - i as f64 * 1.05 - row as f64 * 0.5 + r.signed() * 0.15;
                    folk.push(Watcher {
                        x: side * (1.8 + 0.55 * row as f64 + 0.12 * r.unit() + 0.06 * i as f64),
                        z,
                        tall: 1.35 + 0.3 * r.unit(),
                        kind: (r.unit() * 4.0) as u8,
                        seed: 100 + (row * 10 + i) as u64 + if side > 0.0 { 50 } else { 0 },
                    });
                }
            }
        }
        // children sitting in front, and grown-ups standing behind them, nearest us, their backs to us
        for i in 0..7 {
            let x = -2.4 + 4.8 * (i as f64 + 0.5) / 7.0 + r.signed() * 0.12;
            if x.abs() < 0.5 {
                continue;
            }
            folk.push(Watcher {
                x,
                z: -2.85 - 0.2 * r.unit(),
                tall: 0.75,
                kind: 9,
                seed: 200 + i,
            });
        }
        for i in 0..5 {
            let x = -2.6 + 5.2 * (i as f64 + 0.5) / 5.0 + r.signed() * 0.2;
            folk.push(Watcher {
                x,
                z: -3.9 - 0.2 * r.unit(),
                tall: 1.5 + 0.2 * r.unit(),
                kind: 8,
                seed: 300 + i,
            });
        }
        folk.sort_by(|a, b| b.z.total_cmp(&a.z));
        // the hidden one: in the far bank, a little off centre, where a reader's eye finds him late
        let hidden = folk
            .iter()
            .enumerate()
            .filter(|(_, w)| w.z > 3.6 && w.x > 0.9)
            .map(|(i, _)| i)
            .next()
            .unwrap_or(0);
        Crowd { folk, hidden }
    }

    /// Draws everyone; `far` the bank behind the dance (drawn before it), else the near ones.
    pub fn draw(&self, p: &mut Pencil, pose: &Pose, d: i64, far: bool) {
        for (i, w) in self.folk.iter().enumerate() {
            if (w.z > 0.0) != far {
                continue;
            }
            let wave = if i == self.hidden { pose.wave } else { 0.0 };
            watcher(p, w, pose, d, i == self.hidden, wave);
        }
    }
}

/// One watcher: the far bank facing us from the shoulders up, the sides standing whole, the children in
/// front sitting with their backs to us.
fn watcher(p: &mut Pencil, w: &Watcher, pose: &Pose, d: i64, hidden: bool, wave: f64) {
    let s = depth(w.z);
    let mut g = Rng::new(w.seed ^ 0xC0FFEE);
    // they bob with the beat a little, more on a cheer; their arms go up on a cheer
    let phase = g.unit() * TAU;
    let bob = (pose.pulse * 0.025 + pose.cheer * 0.07 * (phase + d as f64 * 0.9).sin().abs()) * s;
    let base = v(w.x, 0.0, w.z);
    let sitting = w.kind == 9;
    let tall = w.tall * s;
    let front = !(sitting || w.kind == 8);
    let r = 0.14 * s * if sitting { 1.15 } else { 1.0 };
    let sh = [
        base[0],
        base[1] + tall * if sitting { 0.62 } else { 0.82 } + bob,
    ];
    let head_c = [sh[0], sh[1] + r * 1.25];
    let bw = 0.21 * s;
    let cloth = (g.unit() * 4.0) as u8;
    let hip = [
        base[0],
        base[1] + if sitting { 0.12 * s } else { tall * 0.42 } + bob,
    ];
    if !sitting && w.kind != 8 && w.z < 3.0 {
        stand(p, hip, base, s);
    }
    let up = (pose.cheer * (0.6 + 0.4 * g.unit())).max(wave);
    let hands_up = up > 0.4 && (g.unit() > 0.35 || wave > 0.0);
    figure::torso(p, sh, hip, bw, cloth, w.seed, front);
    if front {
        arms(p, sh, bw, s, hands_up, w.z < 3.0, d as f64 * 1.7 + phase);
    }
    let hair = hair_of(w);
    let laugh = if pose.caught >= 0.0 && pose.caught < 1.6 {
        1.0
    } else {
        0.0
    };
    let look = (-w.x * 0.4).clamp(-1.0, 1.0);
    figure::head(
        p,
        head_c,
        r,
        figure::Head {
            hair: if hidden { Hair::Short } else { hair },
            front,
            laugh: f64::max(laugh, wave),
            glasses: hidden,
            look,
        },
    );
    if w.kind == 3 && front && !hidden {
        basket(p, head_c, r);
    }
}

/// A standing watcher's legs.
fn stand(p: &mut Pencil, hip: [f64; 2], base: [f64; 2], s: f64) {
    for side in [-1.0, 1.0] {
        figure::leg(
            p,
            [hip[0] + side * 0.08 * s, hip[1] + 0.02],
            [hip[0] + side * 0.1 * s, (hip[1] + base[1]) * 0.5],
            [base[0] + side * 0.1 * s, base[1]],
            side,
            0.045 * s,
        );
    }
}

/// What a watcher wears on the head.
fn hair_of(w: &Watcher) -> Hair {
    match w.kind {
        0 => Hair::Hat,
        1 => Hair::Bun,
        8 => [Hair::Hat, Hair::Bun, Hair::Short][(w.seed % 3) as usize],
        9 => {
            if w.seed.is_multiple_of(2) {
                Hair::Tuft
            } else {
                Hair::Bun
            }
        }
        _ => Hair::Short,
    }
}

/// A watcher's arms: up and shaking in a cheer, or hanging.
fn arms(p: &mut Pencil, sh: [f64; 2], bw: f64, s: f64, hands_up: bool, whole: bool, phase: f64) {
    for side in [-1.0, 1.0] {
        let a = [sh[0] + side * bw * 0.9, sh[1] - 0.05 * s];
        let (e, h) = if hands_up {
            let shake = 0.04 * (phase + side).sin() * s;
            (
                [a[0] + side * 0.12 * s, a[1] + 0.12 * s],
                [a[0] + side * 0.1 * s + shake, a[1] + 0.36 * s],
            )
        } else {
            (
                [a[0] + side * 0.06 * s, a[1] - 0.18 * s],
                [sh[0] + side * 0.06 * s, sh[1] - 0.3 * s],
            )
        };
        if hands_up || whole {
            figure::arm(p, a, e, h, 0.04 * s);
        }
    }
}

/// A vendor's flat basket of rice cakes on her head.
fn basket(p: &mut Pencil, head_c: [f64; 2], r: f64) {
    // a vendor's flat basket of rice cakes on her head
    let b = [head_c[0], head_c[1] + r * 1.1];
    p.paper_band(
        [b[0] - 1.9 * r, b[1] + 0.15 * r],
        [b[0] + 1.9 * r, b[1] + 0.15 * r],
        0.3 * r,
    );
    p.path(
        &[
            [b[0] - 2.1 * r, b[1]],
            [b[0] - 1.8 * r, b[1] + 0.35 * r],
            [b[0] + 1.8 * r, b[1] + 0.35 * r],
            [b[0] + 2.1 * r, b[1]],
            [b[0] - 2.1 * r, b[1]],
        ],
        1.1,
        1.0,
    );
    for k in 0..4 {
        let c = [b[0] - 1.2 * r + k as f64 * 0.8 * r, b[1] + 0.6 * r];
        p.paper(c, 0.3 * r);
        p.ellipse(c, 0.34 * r, 0.26 * r, 1.0, 1.0);
    }
}

/// The plaza's packed earth: a few strokes of it and its pebbles, the same every drawing.
pub fn ground(p: &mut Pencil) {
    let mut g = Rng::new(0xEA27);
    let touch = p.touch;
    p.touch = 0.45;
    for _ in 0..70 {
        let (x, z) = (g.signed() * 2.4, g.signed() * 3.6);
        let q = v(x, 0.0, z);
        if g.unit() < 0.7 {
            let l = (0.08 + 0.12 * g.unit()) * depth(z);
            p.line(q, [q[0] + l, q[1] + 0.01 * g.signed()], 0.8, 0.8);
        } else {
            let rr = 0.025 * depth(z);
            p.ellipse(q, rr * 1.4, rr, 0.8, 0.9);
        }
    }
    p.touch = touch;
}

/// The town behind the crowd, drawn lighter: the church front, a house on stilts, the palms.
pub fn town(p: &mut Pencil) {
    let touch = p.touch;
    p.touch = 0.5;
    let z = 7.5;
    let s = depth(z);
    let g = v(0.0, 0.0, z);
    // the church front: a gable, a door, a bell tower to one side
    let (w, h) = (2.2 * s, 3.4 * s);
    let l = g[0] - 0.4 * s;
    p.path(
        &[
            [l - w, g[1]],
            [l - w, g[1] + h],
            [l, g[1] + h + 1.1 * s],
            [l + w, g[1] + h],
            [l + w, g[1]],
        ],
        1.3,
        1.0,
    );
    p.path(
        &[
            [l - 0.45 * s, g[1]],
            [l - 0.45 * s, g[1] + 1.4 * s],
            [l, g[1] + 1.75 * s],
            [l + 0.45 * s, g[1] + 1.4 * s],
            [l + 0.45 * s, g[1]],
        ],
        1.2,
        1.0,
    );
    p.circle([l, g[1] + h - 0.1 * s], 0.32 * s, 1.1, 1.0);
    let tx = l + w + 0.1 * s;
    p.path(
        &[
            [tx, g[1]],
            [tx, g[1] + h + 1.6 * s],
            [tx + 1.1 * s, g[1] + h + 1.6 * s],
            [tx + 1.1 * s, g[1]],
        ],
        1.2,
        1.0,
    );
    p.path(
        &[
            [tx - 0.1 * s, g[1] + h + 1.6 * s],
            [tx + 0.55 * s, g[1] + h + 2.5 * s],
            [tx + 1.2 * s, g[1] + h + 1.6 * s],
        ],
        1.2,
        1.0,
    );
    p.circle([tx + 0.55 * s, g[1] + h + 0.9 * s], 0.22 * s, 1.0, 1.0);
    // a house of bamboo and nipa on its stilts, to the left
    let hx = g[0] - 3.9 * s;
    let floor = g[1] + 1.0 * s;
    for k in 0..4 {
        let x = hx - 0.9 * s + k as f64 * 0.6 * s;
        p.line([x, g[1]], [x, floor], 1.0, 1.0);
    }
    p.path(
        &[
            [hx - 1.0 * s, floor],
            [hx - 1.0 * s, floor + 1.0 * s],
            [hx + 1.0 * s, floor + 1.0 * s],
            [hx + 1.0 * s, floor],
            [hx - 1.0 * s, floor],
        ],
        1.1,
        1.0,
    );
    p.path(
        &[
            [hx - 1.4 * s, floor + 0.9 * s],
            [hx, floor + 2.1 * s],
            [hx + 1.4 * s, floor + 0.9 * s],
        ],
        1.2,
        1.0,
    );
    let roof = [hx, floor + 1.5 * s];
    p.hatch(
        [hx - 1.4 * s, floor + 0.9 * s],
        [hx + 1.4 * s, floor + 2.1 * s],
        -1.4,
        6.0,
        0.8,
        &|q| q[1] - (floor + 0.9 * s) < (1.2 * s) * (1.0 - (q[0] - roof[0]).abs() / (1.4 * s)),
        &|_| 0.7,
    );
    for (x, tall, lean) in [(-5.6, 6.2, -0.25), (4.6, 7.0, 0.3), (-2.6, 5.4, 0.12)] {
        palm(p, v(x, 0.0, z + 0.5), tall * s, lean);
    }
    p.touch = touch;
}

/// A coconut palm: a curving trunk ringed with its scars, a crown of fronds.
fn palm(p: &mut Pencil, foot: [f64; 2], tall: f64, lean: f64) {
    let n = 10;
    let pts: Vec<[f64; 2]> = (0..=n)
        .map(|k| {
            let u = k as f64 / n as f64;
            [foot[0] + lean * tall * u * u, foot[1] + tall * u]
        })
        .collect();
    let off = |q: [f64; 2], d: f64| [q[0] + d, q[1]];
    let left: Vec<[f64; 2]> = pts.iter().map(|&q| off(q, -0.09)).collect();
    let right: Vec<[f64; 2]> = pts.iter().map(|&q| off(q, 0.09)).collect();
    p.path(&left, 1.1, 1.0);
    p.path(&right, 1.1, 1.0);
    for q in pts.iter().skip(1).step_by(1) {
        p.line(off(*q, -0.09), off(*q, 0.09), 0.8, 0.8);
    }
    let top = pts[n];
    for k in 0..8 {
        let a = k as f64 / 8.0 * TAU + 0.3;
        let len = 1.1 + 0.3 * (k as f64 * 1.3).sin();
        let tip = [top[0] + len * a.cos(), top[1] + 0.6 * len * a.sin() - 0.35];
        let mid = [
            top[0] + 0.55 * len * a.cos(),
            top[1] + 0.35 * len * a.sin() + 0.15,
        ];
        p.path(&[top, mid, tip], 1.1, 1.0);
        // the leaflets along it
        for j in 1..5 {
            let u = j as f64 / 5.0;
            let q = [
                top[0] + (tip[0] - top[0]) * u,
                mid[1] + (tip[1] - mid[1]) * u * u,
            ];
            p.line(q, [q[0] + 0.05 * a.cos(), q[1] - 0.22], 0.7, 0.8);
        }
    }
}

/// The two strings of paper flags across the plaza, hung from bamboo posts, a flag a clean bar, and a
/// star lantern where the best round reached. `top` is the sheet's top (sheet metres).
pub fn flags(p: &mut Pencil, flags: &[bool], mark: usize, top: f64, d: i64, still: bool) {
    let per = FLAGS_MAX / 2;
    for row in 0..2 {
        let y = top - 0.55 - row as f64 * 1.0;
        let (x0, x1) = (-2.6, 2.6);
        let sag = 0.55;
        let at = |u: f64| [x0 + (x1 - x0) * u, y - sag * 4.0 * u * (1.0 - u)];
        // the string itself
        let pts: Vec<[f64; 2]> = (0..=16).map(|k| at(k as f64 / 16.0)).collect();
        p.path(&pts, 0.9, 0.9);
        let mut g = Rng::new(row as u64 * 7 + if still { 0 } else { d as u64 });
        for k in 0..per {
            let i = row * per + k;
            let u = (k as f64 + 0.5) / per as f64;
            let q = at(u);
            if let Some(&perfect) = flags.get(i) {
                // a paper pennant, swinging a little in the air
                let sw = g.signed() * 0.03;
                let (a, b, c) = (
                    [q[0] - 0.1, q[1]],
                    [q[0] + 0.1, q[1]],
                    [q[0] + sw, q[1] - 0.3],
                );
                p.path(&[a, c, b], 1.1, 1.0);
                if perfect {
                    p.hatch(
                        [a[0], c[1]],
                        [b[0], a[1]],
                        0.4,
                        2.4,
                        0.7,
                        &|w| {
                            let t = (q[1] - w[1]) / 0.3;
                            (0.0..1.0).contains(&t)
                                && (w[0] - q[0] - sw * t).abs() < 0.1 * (1.0 - t)
                        },
                        &|_| 0.85,
                    );
                }
            }
            if i + 1 == mark.min(FLAGS_MAX) {
                lantern(p, [q[0] + 0.12, q[1] - 0.05], d, still);
            }
        }
    }
    // the posts the strings are tied to, at the edges
    for x in [-2.7, 2.7] {
        p.line([x, top - 2.4], [x, top + 0.2], 1.3, 1.0);
    }
}

/// A parol: a five-pointed star of bamboo and paper, two tails below it.
fn lantern(p: &mut Pencil, at: [f64; 2], d: i64, still: bool) {
    let sw = if still {
        0.0
    } else {
        (d as f64 * 0.35).sin() * 0.04
    };
    let c = [at[0] + sw, at[1] - 0.32];
    p.line(at, c, 0.8, 0.9);
    let pts: Vec<[f64; 2]> = (0..=10)
        .map(|k| {
            let a = PI * 0.5 + k as f64 * PI / 5.0;
            let r = if k % 2 == 0 { 0.2 } else { 0.085 };
            [c[0] + r * a.cos(), c[1] - 0.2 + r * a.sin()]
        })
        .collect();
    p.path(&pts, 1.2, 1.0);
    for s in [-1.0, 1.0] {
        let f = [c[0] + s * 0.05, c[1] - 0.36];
        p.path(
            &[
                f,
                [f[0] + s * 0.04 + sw, f[1] - 0.18],
                [f[0] + sw, f[1] - 0.34],
            ],
            0.9,
            0.9,
        );
    }
}
