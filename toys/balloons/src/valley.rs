//! The valley round the flight: the other balloons of the mass ascension, each drifting in whichever wind
//! its height is in (so the box is seen: low ones south, high ones north); the air's streaks; the Sandias
//! with the sun coming up behind; the crowd on the field; the pole with its key.

use crate::draw::{balloon, flame, hash, Brush, Look, Parts, View, INK, PAINTS};
use crate::flight::{self, wind, POLE_TOP, POLE_X};
use toy_kit::paint::Painter;

/// The envelope's radius (m): a balloon some 17 m across.
pub const ENVELOPE: f64 = 8.5;

/// One of the others.
#[derive(Clone, Debug)]
pub struct Other {
    pub x: f64,
    pub h: f64,
    /// Its plane (1 nearest).
    pub d: f32,
    pub look: Look,
    /// The height it keeps to, its sway, and its burner.
    pub keep: f64,
    pub phase: f64,
    pub burn: f32,
    next: f64,
    /// Standing on the field, tethered (it never drifts).
    pub tethered: bool,
}

/// A streak of moving air.
#[derive(Clone, Copy, Debug)]
pub struct Streak {
    pub x: f64,
    pub h: f64,
    pub d: f32,
}

pub struct Valley {
    pub others: Vec<Other>,
    pub streaks: Vec<Streak>,
    t: f64,
}

const OTHERS: usize = 20;
const STREAKS: usize = 26;

impl Valley {
    pub fn new(seed: u32) -> Valley {
        let r = |i: usize, k: u32| hash(seed.wrapping_add(i as u32 * 31), k) as f64;
        let mut others: Vec<Other> = (0..OTHERS)
            .map(|i| {
                let d = 0.3 + 0.45 * r(i, 1) as f32;
                let keep = if i % 3 == 0 {
                    6.0 + 26.0 * r(i, 2)
                } else {
                    50.0 + 120.0 * r(i, 2)
                };
                Other {
                    x: -110.0 + 220.0 * r(i, 3),
                    h: keep,
                    d,
                    look: look(seed, i),
                    keep,
                    phase: std::f64::consts::TAU * r(i, 4),
                    burn: 0.0,
                    next: 8.0 * r(i, 5),
                    tethered: false,
                }
            })
            .collect();
        // three standing on the field, tethered, for the crowd
        for (k, x) in [-30.0, 40.0, -6.0].iter().enumerate() {
            others.push(Other {
                x: *x,
                h: 0.0,
                d: 0.5 + 0.08 * k as f32,
                look: look(seed ^ 0xbeef, k),
                keep: 0.0,
                phase: k as f64,
                burn: 0.0,
                next: 2.0 + 3.0 * k as f64,
                tethered: true,
            });
        }
        others.sort_by(|a, b| a.d.total_cmp(&b.d));
        let streaks = (0..STREAKS)
            .map(|i| Streak {
                x: -100.0 + 200.0 * r(i, 11),
                h: 4.0 + 150.0 * r(i, 12),
                d: 0.5 + 0.5 * r(i, 13) as f32,
            })
            .collect();
        Valley {
            others,
            streaks,
            t: 0.0,
        }
    }

    pub fn step(&mut self, dt: f64, view: &View, two_winds: bool, broken: f64) {
        self.t += dt;
        let t = self.t;
        for (i, o) in self.others.iter_mut().enumerate() {
            // burners in bursts, a few seconds apart
            o.next -= dt;
            if o.next <= 0.0 {
                let on = o.burn > 0.5;
                o.burn = if on { 0.0 } else { 1.0 };
                let k = hash(i as u32 * 13, (t * 10.0) as u32) as f64;
                o.next = if on { 4.0 + 9.0 * k } else { 1.5 + 2.0 * k };
            }
            if o.tethered {
                continue;
            }
            o.h = o.keep + 5.0 * (t * 0.11 + o.phase).sin();
            o.x += wind(o.h, two_winds, broken) * dt;
            let reach = view.reach(o.d);
            if o.x > reach {
                o.x -= 2.0 * reach;
            } else if o.x < -reach {
                o.x += 2.0 * reach;
            }
        }
        for s in self.streaks.iter_mut() {
            s.x += wind(s.h, two_winds, broken) * 1.3 * dt;
            let reach = view.reach(s.d);
            if s.x > reach {
                s.x -= 2.0 * reach;
            } else if s.x < -reach {
                s.x += 2.0 * reach;
            }
        }
    }
}

fn look(seed: u32, i: usize) -> Look {
    let n = PAINTS.len();
    let pick = |k: u32| PAINTS[(hash(seed.wrapping_add(i as u32 * 17), k) * n as f32) as usize % n];
    Look {
        c: [pick(21), pick(22), pick(23)],
        pattern: (hash(seed + i as u32, 24) * 3.0) as u8 % 3,
    }
}

/// The air colour a far plane is seen through (the sky's, roughly).
pub fn air(dawn: f32) -> [f32; 3] {
    let a = [0.62, 0.55, 0.66];
    let b = [0.86, 0.82, 0.78];
    [
        a[0] + (b[0] - a[0]) * dawn,
        a[1] + (b[1] - a[1]) * dawn,
        a[2] + (b[2] - a[2]) * dawn,
    ]
}

/// The Sandias' crest across the screen (a share of the screen's height above the horizon), from the
/// west: a long ridge, highest to the north, its face steep.
fn crest(u: f32) -> f32 {
    let a = 0.12 + 0.05 * (1.0 - (u - 0.3).abs() * 1.4).max(0.0);
    a + 0.012 * (u * 23.0).sin() + 0.007 * (u * 57.0 + 1.0).sin() + 0.004 * (u * 131.0).sin()
}

/// The far plate: stars while it is dark, the sun, the mountains, the air's streaks and the others.
#[allow(clippy::too_many_arguments)] // (the plate's brushes, the light and the morning)
pub fn plate(
    wash: &mut Brush,
    wax: &mut Brush,
    light: &mut Painter,
    v: &View,
    valley: &Valley,
    dawn: f32,
    sun: [f32; 2],
    boil: u32,
) {
    let ppp = v.ppp;
    // stars in white crayon: the night's ink runs off them
    let dark = (1.0 - dawn * 1.6).max(0.0);
    if dark > 0.0 {
        for i in 0..40u32 {
            let p = [hash(i, 1) * v.w, hash(i, 2) * v.horizon * 0.6];
            wax.disc(p, ppp * (0.8 + hash(i, 3)), [0.98, 0.96, 0.85, 0.9 * dark]);
        }
    }
    wash.disc(sun, v.w * 0.05, [1.0, 0.84, 0.42, 1.0]);
    light.glow(
        sun,
        sun,
        v.w * 0.04,
        v.w * 0.25,
        [1.0, 0.7, 0.35, 0.35 * dawn],
    );
    // the mountains, a wash from the crest down to the horizon; the crest's edge lit by the sun behind
    let n = 160;
    let step = v.w / n as f32;
    let blue = [
        0.36 + 0.22 * dawn,
        0.32 + 0.22 * dawn,
        0.50 + 0.16 * dawn,
        1.0,
    ];
    let mut ridge = Vec::with_capacity(n + 1);
    for i in 0..=n {
        let x = i as f32 * step;
        let top = v.horizon - crest(x / v.w) * v.h;
        wash.line(
            [x, top + step],
            [x, v.horizon + 4.0 * ppp],
            step * 0.7,
            blue,
        );
        ridge.push([x, top]);
    }
    wax.crayon(
        &ridge,
        1.6 * ppp,
        [0.98, 0.62, 0.42],
        0.55 + 0.4 * dawn,
        9,
        boil,
    );
    // the air moving
    for (i, s) in valley.streaks.iter().enumerate() {
        let a = v.at(s.x, s.h, s.d);
        let b = v.at(s.x + 5.0, s.h + 0.2, s.d);
        wax.crayon(
            &[a, b],
            1.1 * ppp * s.d,
            [0.98, 0.95, 0.9],
            0.6,
            i as u32 * 3,
            boil,
        );
    }
    let air = air(dawn);
    for (i, o) in valley.others.iter().enumerate() {
        let f = v.at(o.x, o.h, o.d);
        let parts = Parts::new(f, ENVELOPE as f32 * v.s * o.d);
        let veil = 0.7 * (1.0 - o.d) + 0.1;
        balloon(
            wash,
            wax,
            &parts,
            &o.look,
            veil,
            air,
            400 + i as u32 * 50,
            boil,
        );
        let flick = hash(i as u32, boil);
        flame(wax, light, &parts, o.burn, flick, o.d);
    }
}

/// The near cel's field: the crowd along the front and the pole with its key (or the pennants of those who
/// took it).
pub fn field(
    wash: &mut Brush,
    wax: &mut Brush,
    v: &View,
    pennants: &[[f32; 3]],
    key: bool,
    boil: u32,
    sway: f32,
) {
    let ppp = v.ppp;
    // the field's grass, hatched in crayon
    for i in 0..120u32 {
        let x = hash(i, 41) * v.w;
        let y = v.horizon + (0.004 + 0.2 * hash(i, 42)) * v.h;
        let l = ppp * (4.0 + 6.0 * hash(i, 43));
        let g = [0.36 + 0.1 * hash(i, 44), 0.46, 0.22];
        wax.crayon(
            &[[x, y], [x + l * 0.4, y - l]],
            ppp * 0.9,
            g,
            0.6,
            700 + i,
            boil,
        );
    }
    // the crowd: crayon heads and coats along the front of the field
    for i in 0..70u32 {
        let x = hash(i, 31) * v.w;
        let y = v.ground + (0.03 + 0.12 * hash(i, 32)) * v.h;
        let c = PAINTS[(hash(i, 33) * 9.0) as usize % 9];
        let s = ppp * (1.6 + 1.6 * (y - v.ground) / (0.15 * v.h));
        wax.crayon(&[[x, y], [x, y + 3.0 * s]], s * 0.9, c, 0.8, i * 5, boil);
        wax.disc([x, y - s * 0.6], s * 0.7, [0.3, 0.22, 0.2, 0.9]);
    }
    let top = pole(wash, wax, v, boil, sway);
    pennants_and_key(wash, wax, v, top, pennants, key, boil);
}

/// The pole: red and white bands, swaying a little when brushed. Its top, pixels.
fn pole(wash: &mut Brush, wax: &mut Brush, v: &View, boil: u32, sway: f32) -> [f32; 2] {
    let ppp = v.ppp;
    // the pole: red and white bands, swaying a little when brushed
    let base = v.at(POLE_X, 0.0, 1.0);
    let top = v.at(POLE_X, POLE_TOP, 1.0);
    let top = [top[0] + sway * v.s, top[1]];
    let bands = 9;
    for b in 0..bands {
        let k0 = b as f32 / bands as f32;
        let k1 = (b + 1) as f32 / bands as f32;
        let at = |k: f32| {
            [
                base[0] + (top[0] - base[0]) * k,
                base[1] + (top[1] - base[1]) * k,
            ]
        };
        let c = if b % 2 == 0 {
            [0.85, 0.22, 0.18, 1.0]
        } else {
            [0.97, 0.94, 0.88, 1.0]
        };
        wash.line(at(k0), at(k1), 0.4 * v.s, c);
    }
    let w = 0.4 * v.s;
    wax.crayon(
        &[[base[0] - w, base[1]], [top[0] - w, top[1]]],
        ppp,
        INK,
        0.9,
        91,
        boil,
    );
    wax.crayon(
        &[[base[0] + w, base[1]], [top[0] + w, top[1]]],
        ppp,
        INK,
        0.9,
        92,
        boil,
    );
    top
}

/// The pennants of those who took the key, and the key itself while it hangs there.
fn pennants_and_key(
    wash: &mut Brush,
    wax: &mut Brush,
    v: &View,
    top: [f32; 2],
    pennants: &[[f32; 3]],
    key: bool,
    boil: u32,
) {
    let ppp = v.ppp;
    // the pennants of those who took the key, each in its colour, one under another
    for (i, c) in pennants.iter().enumerate() {
        let y = top[1] + (1.2 + 2.6 * i as f32) * v.s;
        let x = top[0];
        let (h, l) = (2.0 * v.s, 4.2 * v.s);
        let tip = [x + l, y + h * 0.5];
        for k in 0..6 {
            let at = [x, y + h * k as f32 / 5.0];
            wash.line(at, tip, 0.22 * v.s, [c[0], c[1], c[2], 1.0]);
        }
        wax.crayon(
            &[[x, y], tip, [x, y + h]],
            0.9 * ppp,
            INK,
            0.75,
            120 + i as u32,
            boil,
        );
    }
    if key {
        // the keys, hung from the top on a ring, with their tag
        let k = [top[0], top[1] - 0.1 * v.s];
        wax.crayon(
            &[k, [k[0], k[1] + 0.7 * v.s]],
            0.8 * ppp,
            INK,
            0.9,
            140,
            boil,
        );
        let ring = [k[0], k[1] + 1.1 * v.s];
        wax.disc(ring, 0.75 * v.s, [0.92, 0.72, 0.2, 1.0]);
        wax.disc(ring, 0.35 * v.s, [0.97, 0.93, 0.85, 1.0]);
        let shaft = [ring[0] + 0.2 * v.s, ring[1] + 0.6 * v.s];
        wax.crayon(
            &[shaft, [shaft[0] + 0.3 * v.s, shaft[1] + 2.2 * v.s]],
            0.25 * v.s,
            [0.9, 0.68, 0.16],
            0.95,
            141,
            boil,
        );
        let tag = [ring[0] - 0.6 * v.s, ring[1] + 0.9 * v.s];
        wash.line(
            tag,
            [tag[0] - 0.3 * v.s, tag[1] + 1.0 * v.s],
            0.45 * v.s,
            [0.98, 0.93, 0.74, 1.0],
        );
        wax.crayon(&[ring, tag], 0.6 * ppp, INK, 0.8, 142, boil);
    }
}

/// The highest the flight shows (m), for the plans' and the checks' sense of the picture.
pub const TOP: f64 = flight::CEILING;
