//! What moves on and by the river, drawn on the film strip frame by frame as Alassane drew his frogs'
//! limbs onto the strip over their held bodies: the pirogues (a long dugout, a boatman standing in it
//! poling, or one sitting with a paddle), the frogs on the near bank (his favourite animal: round, dotted,
//! beady-eyed, one with a little crown as one of Gandji's frogs wears), and the current's ripples.

use crate::pen::{ink, Pen, BLACK};
use crate::river::{River, NX, NY};
use crate::scene::{water, Layout};
use std::f32::consts::TAU;

/// A sound the figures make (the boatmen's stroke, a frog's call).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Beat {
    /// A pole or paddle bites: which boat, how near (0..1, for loudness), where across (0..1).
    Stroke { boat: usize, near: f32, x: f32 },
    /// A frog calls: which, where across.
    Croak { frog: usize, x: f32 },
    /// A frog lands from a hop.
    Hop { x: f32 },
    /// A frog that was startled lands in the water.
    Splash { x: f32 },
}

#[derive(Clone, Copy, Debug)]
pub struct Boat {
    /// 0..1 across the screen (a little past either edge before it wraps), and across the river.
    pub x: f32,
    pub v: f32,
    /// +1 downstream with the current, -1 poling up against it.
    pub dir: f32,
    pub standing: bool,
    /// The stroke's phase (0..1), and its length (s).
    pub ph: f32,
    pub period: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Frog {
    /// 0..1 across the screen; how far up the bank from the water it likes to sit (pt).
    pub x: f32,
    pub back: f32,
    /// Where it sits now (px down the screen), and a hop under way: from, to, progress (0..1).
    pub y: f32,
    pub hop: Option<(f32, f32, f32)>,
    /// Its call: seconds left in this call, and until the next.
    pub calling: f32,
    pub next: f32,
    pub crown: bool,
    pub size: f32,
    /// Seconds it stays in the water, silent, after a hand came close (it comes back up the bank after).
    pub hiding: f32,
    /// Seconds left of being rained on where it sits, lids down and cross, before it gives up and dives.
    pub annoyed: f32,
    /// In the water since its dive (until it hops back out), and seconds since it went in (its splash ring).
    pub in_water: bool,
    pub dove: f32,
}

/// What the bank tells each frog this step.
#[derive(Clone, Copy)]
struct Cue {
    i: usize,
    /// the rain has just started on the bank, the bank's silence has just ended
    started: bool,
    woke: bool,
    chorus: f32,
    silent: f32,
    t: f64,
}

impl Frog {
    /// One step: hiding when rained on, keeping its place by the water, calling.
    /// Rained on, it sits it out a moment, cross; then, once any hop it was in has landed, it leaps in.
    fn fret(&mut self, dt: f32, at: &Layout, i: usize) {
        const LAST: f32 = 1e-3;
        if self.annoyed <= 0.0 {
            return;
        }
        self.annoyed = (self.annoyed - dt).max(LAST);
        if self.annoyed <= LAST && self.hop.is_none() {
            self.annoyed = 0.0;
            self.hiding = 3.5 + 1.5 * h(i as u32 * 29 + (self.x * 1e3) as u32);
            self.in_water = true;
            self.hop = Some((self.y, at.near_shore - 5.0 * at.k, 0.0));
        }
    }

    fn step(&mut self, dt: f32, at: &Layout, cue: Cue, beats: &mut Vec<Beat>) {
        self.fret(dt, at, cue.i);
        let f = self;
        let want = at.near_shore + f.back * at.k * f.size;
        if f.y < 0.0 {
            f.y = want;
        }
        match f.hop {
            Some((from, to, p)) => {
                // a dive is a longer leap, high over the water's edge
                let p = p + dt / if f.in_water { 0.6 } else { 0.45 };
                if p >= 1.0 {
                    f.y = to;
                    f.hop = None;
                    beats.push(if f.in_water {
                        f.dove = 0.0;
                        Beat::Splash { x: f.x }
                    } else {
                        Beat::Hop { x: f.x }
                    });
                } else {
                    f.y = from + (to - from) * p;
                    f.hop = Some((from, to, p));
                }
            }
            None if f.hiding > 0.0 || f.annoyed > 0.0 => {}
            None => {
                // the water came up to it, or went far down (or it is back from hiding in it): it hops
                // to keep its place by the edge
                let gap = want - f.y;
                // out of the water it always hops back to the bank, however near the edge has come
                if gap.abs() > 16.0 * at.k || f.in_water {
                    let to = f.y + gap.signum() * gap.abs().min(46.0 * at.k);
                    f.hop = Some((f.y, to, 0.0));
                    f.in_water = false;
                }
            }
        }
        f.y = f.y.clamp(0.0, at.h);
        f.hiding = (f.hiding - dt).max(0.0);
        f.dove = (f.dove + dt).min(9.0);
        f.calling = (f.calling - dt).max(0.0);
        if cue.started {
            f.next = f.next.min(0.3 + 0.45 * cue.i as f32);
        }
        if cue.woke {
            // the bravest first, the others after it
            f.next = 0.4 + 1.1 * cue.i as f32;
        }
        f.next -= dt * (0.3 + 1.6 * cue.chorus);
        if f.next <= 0.0
            && f.hop.is_none()
            && f.hiding == 0.0
            && f.annoyed == 0.0
            && !f.in_water
            && cue.silent == 0.0
        {
            f.calling = 0.7;
            f.next = 2.0 + 3.0 * h((f.x * 1e4) as u32 + cue.i as u32 * 31 + (cue.t * 10.0) as u32);
            beats.push(Beat::Croak {
                frog: cue.i,
                x: f.x,
            });
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Ripple {
    pub x: f32,
    pub v: f32,
    pub len: f32,
}

pub struct Figures {
    pub boats: [Boat; 3],
    pub frogs: [Frog; 3],
    pub ripples: Vec<Ripple>,
    pub beats: Vec<Beat>,
    /// How much the frogs want to call: high after rain, dying away.
    pub chorus: f32,
    /// Seconds the whole bank stays silent after a hand startled one of them (frogs near a disturbance
    /// stop calling, then start again one at a time).
    pub silent: f32,
    /// The rain near last step, so the frogs answer the moment it starts.
    rained: f32,
}

const RIPPLES: usize = 44;

fn h(n: u32) -> f32 {
    let x = (n.wrapping_mul(2_654_435_761) >> 8) as f32 / 16_777_216.0;
    x.fract()
}

impl Figures {
    pub fn new() -> Figures {
        let boats = [
            Boat {
                x: 0.62,
                v: 0.78,
                dir: -1.0,
                standing: true,
                ph: 0.1,
                period: 1.7,
            },
            Boat {
                x: 0.18,
                v: 0.45,
                dir: 1.0,
                standing: false,
                ph: 0.5,
                period: 1.3,
            },
            Boat {
                x: 0.85,
                v: 0.2,
                dir: -1.0,
                standing: true,
                ph: 0.8,
                period: 1.9,
            },
        ];
        let frogs = [
            Frog {
                x: 0.56,
                back: 26.0,
                y: -1.0,
                hop: None,
                calling: 0.0,
                next: 0.8,
                crown: true,
                size: 1.0,
                hiding: 0.0,
                annoyed: 0.0,
                in_water: false,
                dove: 9.0,
            },
            Frog {
                x: 0.74,
                back: 48.0,
                y: -1.0,
                hop: None,
                calling: 0.0,
                next: 2.3,
                crown: false,
                size: 0.85,
                hiding: 0.0,
                annoyed: 0.0,
                in_water: false,
                dove: 9.0,
            },
            Frog {
                x: 0.40,
                back: 70.0,
                y: -1.0,
                hop: None,
                calling: 0.0,
                next: 3.1,
                crown: false,
                size: 1.1,
                hiding: 0.0,
                annoyed: 0.0,
                in_water: false,
                dove: 9.0,
            },
        ];
        let ripples = (0..RIPPLES as u32)
            .map(|i| Ripple {
                x: h(i * 3 + 1),
                v: 0.04 + 0.92 * h(i * 7 + 2),
                len: 0.5 + h(i * 11 + 5),
            })
            .collect();
        Figures {
            boats,
            frogs,
            ripples,
            beats: Vec::with_capacity(16),
            chorus: 0.4,
            silent: 0.0,
            rained: 0.0,
        }
    }

    /// Rain brought down at `p` (px): the frogs under it stop calling, sit a moment rained on and cross,
    /// then dive into the water and hide; the rest fall silent for a while, as a bank of frogs does.
    pub fn startle(&mut self, p: [f32; 2], at: &Layout) {
        let mut any = false;
        for (i, f) in self.frogs.iter_mut().enumerate() {
            let near = (f.x * at.w - p[0]).abs() < 80.0 * at.k && (f.y - p[1]).abs() < 110.0 * at.k;
            if !near || f.hiding > 0.0 || f.annoyed > 0.0 || f.y < 0.0 {
                continue;
            }
            any = true;
            f.calling = 0.0;
            // a second or two of it, the crowned one the longest and the last in
            f.annoyed =
                1.1 + 0.4 * h(i as u32 * 17 + (p[0] as u32)) + if f.crown { 0.6 } else { 0.0 };
        }
        if any {
            self.silent = self.silent.max(2.5);
            for f in self.frogs.iter_mut() {
                f.calling = 0.0;
            }
        }
    }

    /// One step: the boats move and stroke, the ripples ride the current, the frogs keep their distance
    /// from the water and call after rain.
    pub fn step(&mut self, dt: f32, river: &River, at: &Layout) {
        let dt = dt.clamp(0.0, 0.1);
        let cur = |v: f32| river.current(((v * NY as f32) as usize).min(NY - 1)) / NX as f32;
        for (i, b) in self.boats.iter_mut().enumerate() {
            let c = cur(b.v);
            // poled upstream they make little headway against a high river; downstream the current helps
            let push = if b.standing { 0.032 } else { 0.022 };
            let speed = if b.dir > 0.0 {
                c * 0.85 + push * 0.5
            } else {
                (push - c * 0.55).max(0.004)
            };
            b.x += b.dir * speed * dt;
            if b.x > 1.25 {
                b.x = -0.25;
            }
            if b.x < -0.25 {
                b.x = 1.25;
            }
            let was = b.ph;
            b.ph = (b.ph + dt / b.period).fract();
            if was < 0.15 && b.ph >= 0.15 {
                self.beats.push(Beat::Stroke {
                    boat: i,
                    near: b.v,
                    x: b.x,
                });
            }
        }
        for r in self.ripples.iter_mut() {
            r.x += cur(r.v) * dt;
            if r.x > 1.05 {
                r.x -= 1.1;
            }
        }
        self.step_frogs(dt, river, at);
    }

    /// The frogs: they keep their place by the water, hide when rained on, and call after rain.
    fn step_frogs(&mut self, dt: f32, river: &River, at: &Layout) {
        let rain = river.rain_near();
        self.chorus = (self.chorus - dt * 0.03).max(0.15) + rain * dt * 0.4;
        self.chorus = self.chorus.min(1.0);
        // the rain starts on the bank: they answer it at once, one after another
        let started = rain > 0.15 && self.rained <= 0.15;
        self.rained = rain;
        let was_silent = self.silent > 0.0;
        self.silent = (self.silent - dt).max(0.0);
        let woke = was_silent && self.silent == 0.0;
        let (chorus, silent, t) = (self.chorus, self.silent, river.t);
        for (i, f) in self.frogs.iter_mut().enumerate() {
            let cue = Cue {
                i,
                started,
                woke,
                chorus,
                silent,
                t,
            };
            f.step(dt, at, cue, &mut self.beats);
        }
    }

    pub fn draw_ripples(&self, pen: &mut Pen, at: &Layout, river: &River) {
        let k = at.k;
        for r in &self.ripples {
            let i = ((r.x * NX as f32) as usize).min(NX - 1);
            let j = ((r.v * NY as f32) as usize).min(NY - 1);
            let (red, dark) = river.dye(i, j);
            let sc = at.scale(r.v);
            let p = at.on_river(r.x, r.v);
            let len = (10.0 + 14.0 * r.len) * sc * at.unit() / 390.0;
            let c = if dark > 0.5 {
                [0.62, 0.70, 0.74]
            } else if red > 0.4 {
                [0.33, 0.13, 0.06]
            } else {
                [0.16, 0.22, 0.18]
            };
            let lift = 1.6 * sc * k;
            pen.line(
                &[
                    [p[0] - len, p[1]],
                    [p[0] - len * 0.3, p[1] - lift],
                    [p[0] + len * 0.4, p[1] - lift * 0.4],
                    [p[0] + len, p[1] + lift * 0.3],
                ],
                (0.35 + 0.35 * sc) * k,
                c,
            );
        }
    }

    pub fn draw_boats(&self, pen: &mut Pen, at: &Layout, river: &River) {
        let mut order: [usize; 3] = [0, 1, 2];
        order.sort_by(|a, b| self.boats[*a].v.total_cmp(&self.boats[*b].v));
        for i in order {
            boat(pen, at, river, &self.boats[i]);
        }
    }

    pub fn draw_frogs(&self, pen: &mut Pen, at: &Layout) {
        for f in &self.frogs {
            frog(pen, at, f);
        }
    }
}

impl Default for Figures {
    fn default() -> Self {
        Figures::new()
    }
}

const HULL: [f32; 3] = [0.30, 0.17, 0.09];
const CLOTH: [[f32; 3]; 3] = [[0.15, 0.32, 0.62], [0.86, 0.72, 0.24], [0.62, 0.18, 0.22]];

fn boat(pen: &mut Pen, at: &Layout, river: &River, b: &Boat) {
    let k = at.k;
    let sc = at.scale(b.v);
    let u = at.unit() / 390.0 * sc * 1.7;
    let p = at.on_river(b.x, b.v);
    let len = 74.0 * u;
    // the hull rides a little on the water
    let bob = (b.ph * TAU).sin() * 0.8 * u;
    let y = p[1] + bob;
    let x0 = p[0] - len * 0.5;
    let x1 = p[0] + len * 0.5;
    // its reflection: a few dark broken strokes under it
    let j = ((b.v * NY as f32) as usize).min(NY - 1);
    let i = ((b.x.clamp(0.0, 0.999) * NX as f32) as usize).min(NX - 1);
    let (red, dark) = river.dye(i, j);
    let w = water(red, dark);
    let refl = [w[0] * 0.55, w[1] * 0.55, w[2] * 0.55];
    for s in 0..3 {
        let yy = y + (2.5 + 2.2 * s as f32) * u;
        let inset = len * (0.1 + 0.12 * s as f32);
        pen.stroke(
            [x0 + inset, yy],
            [x1 - inset, yy],
            (1.2 - 0.3 * s as f32) * u,
            refl,
        );
    }
    // the dugout: long, low, its ends turned up a little, filled then outlined
    let n = 8;
    let mut top = [[0.0f32; 2]; 9];
    for (s, q) in top.iter_mut().enumerate() {
        let t = s as f32 / n as f32;
        let end = (2.0 * t - 1.0).abs();
        *q = [x0 + len * t, y - 3.2 * u - end.powi(4) * 3.5 * u];
    }
    for s in 0..n {
        let a = top[s];
        let c = top[s + 1];
        let t = (s as f32 + 0.5) / n as f32;
        let depth = 3.2 * u * (1.0 - (2.0 * t - 1.0).powi(4));
        pen.band(
            [a[0], a[1] + depth * 0.5],
            [c[0], c[1] + depth * 0.5],
            depth * 0.7 + 0.8 * u,
            HULL,
            1.0,
        );
    }
    pen.line(&top, 0.55 * k, BLACK);
    pen.line(
        &[
            [x0, top[0][1]],
            [x0 + len * 0.2, y + 0.4 * u],
            [x1 - len * 0.2, y + 0.4 * u],
            [x1, top[8][1]],
        ],
        0.5 * k,
        BLACK,
    );
    // a bundle of cargo in the middle
    let cloth = CLOTH[(b.v * 7.0) as usize % 3];
    pen.blot(
        [p[0] - b.dir * len * 0.08, y - 5.0 * u],
        3.4 * u,
        cloth,
        1.0,
    );
    // the boatman, at the stern
    let stern = p[0] - b.dir * len * 0.34;
    if b.standing {
        poler(pen, [stern, y - 3.0 * u], u, b, k);
    } else {
        paddler(pen, [stern, y - 3.0 * u], u, b, k);
    }
}

fn poler(pen: &mut Pen, feet: [f32; 2], u: f32, b: &Boat, k: f32) {
    // the stroke: the pole planted ahead, the body leaning on it as it walks it back, then lifted forward
    let ph = b.ph;
    let lean = if ph < 0.6 {
        ph / 0.6
    } else {
        1.0 - (ph - 0.6) / 0.4
    };
    let fwd = b.dir;
    let hip = [feet[0] - fwd * 1.0 * u, feet[1] - 11.0 * u];
    let neck = [
        hip[0] + fwd * (1.5 + 4.0 * lean) * u,
        hip[1] - 10.0 * u + 1.5 * lean * u,
    ];
    let head = [neck[0] + fwd * 1.2 * u, neck[1] - 3.2 * u];
    // legs, body: ink drawn on the strip, frame by frame
    pen.stroke(feet, hip, 0.7 * k, BLACK);
    pen.stroke([feet[0] + fwd * 3.0 * u, feet[1]], hip, 0.7 * k, BLACK);
    pen.band(hip, neck, 2.2 * u, CLOTH[0], 1.0);
    pen.stroke(hip, neck, 0.6 * k, BLACK);
    pen.blot(head, 2.4 * u, [0.18, 0.11, 0.07], 1.0);
    // the pole: its foot in the water ahead early in the stroke, behind by the end
    let lift = if ph < 0.6 {
        0.0
    } else {
        (1.0 - ((ph - 0.6) / 0.4 - 0.5).abs() * 2.0) * 6.0 * u
    };
    let foot = [
        feet[0] + fwd * (10.0 - 22.0 * lean) * u,
        feet[1] + 9.0 * u - lift,
    ];
    let hand = [neck[0] + fwd * 2.5 * u, neck[1] + 2.0 * u];
    let top = [
        hand[0] + (hand[0] - foot[0]) * 0.45,
        hand[1] + (hand[1] - foot[1]) * 0.45,
    ];
    pen.stroke(foot, top, 0.65 * k, [0.25, 0.17, 0.10]);
    pen.stroke(neck, hand, 0.6 * k, BLACK);
    pen.stroke(
        [neck[0], neck[1] + 1.5 * u],
        [hand[0] - fwd * 1.0 * u, hand[1] + 4.0 * u],
        0.6 * k,
        BLACK,
    );
}

fn paddler(pen: &mut Pen, seat: [f32; 2], u: f32, b: &Boat, k: f32) {
    let ph = b.ph;
    let fwd = b.dir;
    let neck = [seat[0] + fwd * 1.5 * u, seat[1] - 9.0 * u];
    pen.band(seat, neck, 2.4 * u, CLOTH[1], 1.0);
    pen.stroke(seat, neck, 0.6 * k, BLACK);
    pen.blot(
        [neck[0] + fwd * 0.8 * u, neck[1] - 3.0 * u],
        2.3 * u,
        [0.18, 0.11, 0.07],
        1.0,
    );
    // the paddle sweeps back along the side
    let a = (ph * TAU).cos();
    let blade = [
        seat[0] + fwd * a * 10.0 * u,
        seat[1] + 6.0 * u + (ph * TAU).sin().max(0.0) * -4.0 * u,
    ];
    let grip = [neck[0] + fwd * a * 3.0 * u, neck[1] - 1.0 * u];
    pen.stroke(grip, blade, 0.6 * k, [0.25, 0.17, 0.10]);
    pen.band(
        blade,
        [blade[0], blade[1] + 2.5 * u],
        1.3 * u,
        [0.25, 0.17, 0.10],
        1.0,
    );
    pen.stroke(neck, [grip[0], grip[1] + 2.0 * u], 0.55 * k, BLACK);
}

const FROG: [f32; 3] = [0.30, 0.62, 0.22];
const SPOT: [f32; 3] = [0.12, 0.30, 0.10];

fn frog(pen: &mut Pen, at: &Layout, f: &Frog) {
    let k = at.k;
    let u = at.unit() / 390.0 * f.size;
    let x = f.x * at.w;
    if f.in_water && f.hop.is_none() {
        hiding(pen, [x, f.y], u, k, f.dove);
        return;
    }
    // a hop: an arc up and over
    let air = f
        .hop
        .map_or(0.0, |(_, _, p)| (p * std::f32::consts::PI).sin());
    let lift = if f.in_water { 34.0 } else { 14.0 };
    let y = f.y - air * lift * u;
    // rained on and cross: hunched low, and a shiver
    let hunch = if f.annoyed > 0.0 { 4.0 * u } else { 0.0 };
    let shiver = if f.annoyed > 0.0 {
        (f.annoyed * 47.0).sin() * 0.9 * u
    } else {
        0.0
    };
    let c = [x + shiver, y - 7.0 * u + hunch];
    if f.annoyed > 0.0 {
        drops(pen, c, u, k, f.annoyed);
    }
    // the body: a round green blot, then the pen round it, thick and thin
    pen.blot([c[0], c[1] + 1.5 * u], 9.0 * u, FROG, 1.0);
    pen.blot([c[0], c[1] - 4.5 * u], 7.0 * u, FROG, 1.0);
    let mut rim = [[0.0f32; 2]; 13];
    for (i, q) in rim.iter_mut().enumerate() {
        let a = i as f32 / 12.0 * TAU;
        *q = [
            c[0] + a.cos() * 9.6 * u,
            c[1] + 1.0 * u + a.sin() * 8.6 * u
                - (a.sin() < 0.0) as u8 as f32 * 4.0 * u * (-a.sin()),
        ];
    }
    pen.line(&rim, 0.75 * k, BLACK);
    // its dots
    for s in 0..6 {
        let a = s as f32 * 1.7 + 0.4;
        let r = 3.0 + 3.5 * ((s * 37 % 10) as f32 / 10.0);
        pen.blot(
            [
                c[0] + a.cos() * r * u,
                c[1] + 2.0 * u + a.sin() * r * 0.8 * u,
            ],
            1.0 * u,
            SPOT,
            1.0,
        );
    }
    // the vocal sac swelling as it calls
    if f.calling > 0.0 {
        let s = (f.calling / 0.7 * std::f32::consts::PI * 3.0).sin().abs();
        pen.blot(
            [c[0], c[1] + 3.0 * u],
            (3.0 + 3.5 * s) * u,
            [0.94, 0.90, 0.70],
            1.0,
        );
        pen.ring(
            [c[0], c[1] + 3.0 * u],
            (3.0 + 3.5 * s) * u,
            0.4 * k,
            BLACK,
            1.0,
        );
    }
    frog_face(pen, f, c, y, u, k, air);
}

/// Rain bouncing off a cross frog's head: drops flicked up and away, a few at a time.
fn drops(pen: &mut Pen, c: [f32; 2], u: f32, k: f32, left: f32) {
    for j in 0..4 {
        let ph = (left * 2.6 + j as f32 * 0.25).fract();
        let side = if j % 2 == 0 { -1.0 } else { 1.0 };
        let p = [
            c[0] + side * (3.0 + 12.0 * ph) * u,
            c[1] - 13.0 * u - (ph * std::f32::consts::PI).sin() * 9.0 * u,
        ];
        pen.line(
            &[p, [p[0] + side * 2.6 * u, p[1] - 2.0 * u]],
            0.9 * k,
            [0.95, 0.97, 0.94],
        );
    }
}

/// A frog hiding in the shallows: only the top of its head and its eyes above the water, and a ring.
fn hiding(pen: &mut Pen, p: [f32; 2], u: f32, k: f32, dove: f32) {
    let c = [p[0], p[1] - 2.0 * u];
    // the splash where it went in, a ring spreading for half a second
    if dove < 0.7 {
        let q = dove / 0.7;
        for (n, r0) in [(0.0f32, 6.0f32), (0.25, 3.0)] {
            if q > n {
                let qq = (q - n) / (1.0 - n);
                pen.ring(
                    c,
                    (r0 + 26.0 * qq) * u,
                    (1.3 - 0.8 * qq) * k,
                    [0.95, 0.97, 0.94],
                    1.0 - qq,
                );
            }
        }
        // a crown of drops thrown up, then falling back
        for s in 0..7 {
            let a = -0.25 - s as f32 * 0.44;
            let r = (4.0 + 14.0 * q) * u;
            let up = (q * std::f32::consts::PI).sin() * 16.0 * u;
            pen.blot(
                [c[0] + a.cos() * r, c[1] + a.sin() * r * 0.5 - up],
                (1.9 - 0.8 * q) * u,
                [0.95, 0.97, 0.94],
                1.0 - q * q,
            );
        }
    }
    pen.line(
        &[
            [c[0] - 12.0 * u, c[1] + 2.0 * u],
            [c[0] - 6.0 * u, c[1] + 0.8 * u],
            [c[0] + 6.0 * u, c[1] + 0.8 * u],
            [c[0] + 12.0 * u, c[1] + 2.0 * u],
        ],
        0.45 * k,
        [0.62, 0.70, 0.74],
    );
    pen.blot([c[0], c[1] - 1.0 * u], 5.0 * u, FROG, 1.0);
    for side in [-1.0f32, 1.0] {
        let e = [c[0] + side * 3.4 * u, c[1] - 3.2 * u];
        pen.blot(e, 2.2 * u, [0.97, 0.96, 0.90], 1.0);
        pen.ring(e, 2.2 * u, 0.45 * k, BLACK, 1.0);
        pen.blot([e[0] + 0.3 * u, e[1] + 0.3 * u], 0.9 * u, BLACK, 1.0);
        // still sulking: the lids half down, slanting in
        pen.blot([e[0], e[1] - 1.2 * u], 1.7 * u, FROG, 1.0);
        pen.line(
            &[
                [e[0] + side * 2.6 * u, e[1] - 1.6 * u],
                [e[0] - side * 2.4 * u, e[1] + 0.1 * u],
            ],
            0.6 * k,
            BLACK,
        );
    }
}

/// The frog's eyes, its legs drawn on the strip, and the king's crown.
#[allow(clippy::too_many_arguments)] // the frog's place, size and hop, as `frog` worked them out
fn frog_face(pen: &mut Pen, f: &Frog, c: [f32; 2], y: f32, u: f32, k: f32, air: f32) {
    // beady eyes on top
    for side in [-1.0f32, 1.0] {
        let e = [c[0] + side * 4.2 * u, c[1] - 10.0 * u];
        pen.blot(e, 2.6 * u, [0.97, 0.96, 0.90], 1.0);
        pen.ring(e, 2.6 * u, 0.45 * k, BLACK, 1.0);
        pen.blot([e[0] + 0.4 * u, e[1] + 0.3 * u], 1.1 * u, BLACK, 1.0);
        if f.annoyed > 0.0 || (f.in_water && f.hop.is_some()) {
            // rained on and cross: the lids down over the top of the eyes, slanting in to a frown
            pen.blot([e[0], e[1] - 1.3 * u], 1.9 * u, FROG, 1.0);
            pen.line(
                &[
                    [e[0] + side * 2.8 * u, e[1] - 1.9 * u],
                    [e[0] - side * 2.6 * u, e[1] - 0.2 * u],
                ],
                0.6 * k,
                BLACK,
            );
        }
    }
    // the limbs, drawn on the strip: front legs straight down, hind legs folded (stretched in a hop)
    let leg = 0.7 * k;
    for side in [-1.0f32, 1.0] {
        let sh = [c[0] + side * 5.0 * u, c[1] + 4.0 * u];
        pen.line(
            &[
                sh,
                [sh[0] + side * 1.5 * u, y + 1.0 * u],
                [sh[0] + side * 4.0 * u, y + 1.5 * u],
            ],
            leg,
            BLACK,
        );
        let hip = [c[0] + side * 8.0 * u, c[1] + 4.0 * u];
        let knee = [
            hip[0] + side * (6.0 + 4.0 * air) * u,
            hip[1] - (2.0 - 6.0 * air) * u,
        ];
        let foot = [
            hip[0] + side * (2.0 + 8.0 * air) * u,
            y + 1.0 * u + 6.0 * air * u,
        ];
        pen.line(
            &[hip, knee, foot, [foot[0] + side * 5.0 * u, foot[1]]],
            leg,
            BLACK,
        );
    }
    // one of Gandji's frogs wears a little crown
    if f.crown {
        let t = c[1] - 13.5 * u;
        pen.band(
            [c[0] - 3.5 * u, t],
            [c[0] + 3.5 * u, t],
            1.5 * u,
            [0.95, 0.78, 0.15],
            1.0,
        );
        pen.line(
            &[
                [c[0] - 3.5 * u, t],
                [c[0] - 3.5 * u, t - 4.0 * u],
                [c[0] - 1.2 * u, t - 1.5 * u],
                [c[0], t - 4.5 * u],
                [c[0] + 1.2 * u, t - 1.5 * u],
                [c[0] + 3.5 * u, t - 4.0 * u],
                [c[0] + 3.5 * u, t],
            ],
            0.45 * k,
            BLACK,
        );
    }
    let _ = ink;
}
