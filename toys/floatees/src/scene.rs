//! A frame's particles and lights from the spill, the sparks and the people's toys, and the sea's sound: the
//! thirty voices moved, a note for each toy that lands, the people's toys chiming as they bob.

use crate::drift::{self, Spill, State, KINDS};
use crate::look::{Light, Part, View};
use crate::shapes;
use crate::sound::{Hit, Sound, VOICES};
use crate::sparks::{unit3, Sparks};
use crate::world::{Event, Floater};

/// A toy's bob (seconds): it chimes once a bob.
pub const BOB: f64 = 2.6;

/// How long a toy's streak is (steps of the sea): the film's shutter held open a quarter of a second (six frames
/// at 24 a second), so each point of light draws the line it moved along, as the Genesis Demo's sparks did.
pub fn shutter(days_per_s: f64) -> f32 {
    (days_per_s * 0.25 / drift::STEP) as f32
}

fn white(c: [f32; 3], k: f32) -> [f32; 3] {
    const BLEACHED: [f32; 3] = [0.95, 0.9, 0.8];
    [0, 1, 2].map(|j| c[j] + (BLEACHED[j] - c[j]) * k)
}

/// A 1992 toy's light: its kind's colour (the ducks and beavers bleached as the years go), its own brightness;
/// one on the beach dimmer, glinting now and then as the light catches it.
pub fn spill_colour(spill: &Spill, i: usize, fade: f32, bleach: f32, now: f64) -> [f32; 3] {
    let kind = i % 4;
    let mut c = KINDS[kind];
    if kind == 0 || kind == 3 {
        c = white(c, bleach);
    }
    let ashore = if matches!(spill.state[i], State::Ashore { .. }) {
        let beat = (now * 3.0 + (i % 97) as f64 * 0.37) as u32;
        if drift::hash(i as u32, beat).is_multiple_of(53) {
            1.5
        } else {
            0.2
        }
    } else {
        1.0
    };
    let k = 0.075 * spill.glow[i] * fade * ashore;
    c.map(|x| x * k)
}

fn lerp_lon(a: f32, b: f32, t: f32) -> f32 {
    let d = ((b - a + 540.0).rem_euclid(360.0)) - 180.0;
    a + d * t
}

/// How crowded each stretch of sea and beach is (cells of 0.15 degrees, the beach's and the water's counted
/// apart), so where the coast gathers hundreds into one corner, or a current packs the toys into one ribbon,
/// they share a few toys' light between them: a line of toys along the shore, never a white clump.
#[derive(Default)]
pub struct Beach(std::collections::HashMap<u32, u16>);

/// The most toys in a cell that each keep their whole light: on the beach, and afloat.
const BEACH_MOST: f32 = 3.0;
const AFLOAT_MOST: f32 = 10.0;

impl Beach {
    fn cell(lon: f32, lat: f32, ashore: bool) -> u32 {
        let x = ((lon + 180.0) / 0.15) as u32 % 2400;
        let y = (((90.0 - lat) / 0.15) as u32).min(1199);
        (y * 2400 + x) * 2 + ashore as u32
    }
    /// Counted again from the spill (it changes slowly: a few times a second is enough).
    pub fn count(&mut self, spill: &Spill) {
        let m = &mut self.0;
        m.clear();
        for i in 0..drift::COUNT {
            let ashore = matches!(spill.state[i], State::Ashore { .. });
            let n = m
                .entry(Beach::cell(spill.lon[i], spill.lat[i], ashore))
                .or_insert(0u16);
            *n = n.saturating_add(1);
        }
    }
    /// A toy's share of its cell's light: whole while few are there, less past.
    fn share(&self, lon: f32, lat: f32, ashore: bool) -> f32 {
        let n = self
            .0
            .get(&Beach::cell(lon, lat, ashore))
            .copied()
            .unwrap_or(1) as f32;
        let most = if ashore { BEACH_MOST } else { AFLOAT_MOST };
        (most / n).min(1.0).powf(if ashore { 0.8 } else { 0.6 })
    }
}

/// The bob of a toy sitting with `lead` (0..1 of a bob), and its swell (1 to 1.35 at its top).
fn bob(lead: u32, now: f64) -> (f32, f32) {
    let phase = (drift::hash(lead, 3) % 1000) as f64 / 1000.0 * BOB;
    let u = ((now - phase) / BOB).fract() as f32;
    let b = (u * std::f32::consts::TAU).cos() * 0.5 + 0.5;
    (u, 1.0 + 0.35 * b * b * b * b)
}

/// The most other people's toys drawn as figures (the rest, and those far from the middle, as points).
pub const FIGURES: usize = 16;

/// Everything drawn this frame: the spill at `alpha` of the way through its step (lon, lat: the shader turns
/// them), each a streak `open` steps long, the sparks, the people's toys (mine a figure of its kind traced in
/// light, the others' quieter) and the tethers between those that sit together.
#[allow(clippy::too_many_arguments)] // the frame's parts, each used once
pub fn parts(
    out: &mut Vec<Part>,
    spill: &Spill,
    beach: &Beach,
    alpha: f32,
    open: f32,
    sparks: &Sparks,
    toys: &[Floater],
    me: u32,
    now: f64,
    view: &View,
    zoom: f32,
) {
    out.clear();
    let (fade, bleach) = (spill.fade(), spill.bleach());
    let size = 1.25 * zoom.sqrt();
    // (the streak: back along the sea's carry under it for the shutter's days, from where it is now)
    let back = open * drift::STEP as f32;
    for i in 0..drift::COUNT {
        let (pl, pa, l, a) = (spill.plon[i], spill.plat[i], spill.lon[i], spill.lat[i]);
        let ashore = matches!(spill.state[i], State::Ashore { .. });
        let t1 = spill.alpha(i, alpha);
        let p1 = [lerp_lon(pl, l, t1), pa + (a - pa) * t1];
        let p0 = [p1[0] - spill.vlon[i] * back, p1[1] - spill.vlat[i] * back];
        let c = spill_colour(spill, i, fade, bleach, now);
        let k = beach.share(l, a, ashore);
        let c = c.map(|x| x * k);
        out.push(Part {
            a: [p0[0], p0[1], 0.0, if ashore { size * 0.8 } else { size }],
            b: [p1[0], p1[1], 0.0, 0.0],
            c: [c[0], c[1], c[2], 0.0],
        });
    }
    for s in &sparks.all {
        let k = (1.0 - s.age / s.life).clamp(0.0, 1.0);
        let b = [0, 1, 2].map(|j| s.p[j] - s.v[j] / 16.0);
        out.push(Part::new(b, s.p, s.size, s.c.map(|x| x * k * 0.5)));
    }
    people(out, toys, me, now, view, zoom);
}

/// The people's toys: mine a figure of its kind with its runners, a halo and a mark of light round it; the
/// others' quieter figures near the middle of the view, the rest small points, all one look.
fn people(out: &mut Vec<Part>, toys: &[Floater], me: u32, now: f64, view: &View, zoom: f32) {
    let mut near: Vec<(f32, usize)> = toys
        .iter()
        .enumerate()
        .take(crate::world::MOST + 1)
        .filter(|(_, t)| t.seat != me)
        .filter_map(|(i, t)| {
            let s = view.point(t.lon, t.lat)?;
            Some(((s[0] - view.centre[0]).hypot(s[1] - view.centre[1]), i))
        })
        .collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    let figured: Vec<usize> = near.iter().take(FIGURES).map(|n| n.1).collect();
    for (i, t) in toys.iter().enumerate().take(crate::world::MOST + 1) {
        let shown = t.shown(now);
        if shown <= 0.0 {
            continue;
        }
        let p = unit3(t.lon, t.lat);
        let c = KINDS[t.kind() as usize];
        let mine = t.seat == me;
        let (u, swell) = bob(t.lead, now);
        if mine {
            // its glow on the water, then the toy itself, traced in light
            out.push(Part::new(p, p, 10.0 * swell, c.map(|x| x * 0.06 * shown)));
            shapes::figure(
                out,
                view,
                &shapes::Figure {
                    at: p,
                    kind: t.kind() as usize,
                    half: 17.0,
                    light: shown,
                    colour: c,
                    t: now as f32,
                    bob: u,
                    runners: 14,
                },
            );
        } else if figured.contains(&i) {
            out.push(Part::new(p, p, 4.0, c.map(|x| x * 0.03 * shown)));
            shapes::figure(
                out,
                view,
                &shapes::Figure {
                    at: p,
                    kind: t.kind() as usize,
                    half: 7.0,
                    light: 0.5 * shown,
                    colour: c,
                    t: now as f32,
                    bob: u,
                    runners: 0,
                },
            );
        } else {
            let k = 0.35 * shown;
            out.push(Part::new(p, p, 1.6 * zoom.sqrt(), c.map(|x| x * k)));
            out.push(Part::new(p, p, 4.0 * swell, c.map(|x| x * 0.03 * k)));
        }
        if t.lead != t.seat {
            if let Some(o) = toys.iter().find(|o| {
                o.seat == t.lead && crate::sea::km((o.lon, o.lat), (t.lon, t.lat)) < 120.0
            }) {
                let q = unit3(o.lon, o.lat);
                out.push(Part::new(p, q, 0.6, c.map(|x| x * 0.2 * shown)));
            }
        }
    }
}

/// The local lights over the people's toys (mine first and strong, then a few of the nearest the eye, faint).
pub fn lights(toys: &[Floater], me: u32, view: &View, now: f64) -> Vec<Light> {
    let mut l: Vec<(f32, Light)> = toys
        .iter()
        .filter_map(|t| {
            let p = unit3(t.lon, t.lat);
            view.project(p)?;
            let d = if t.seat == me {
                -1.0
            } else {
                -(p[0] * view.eye[0] + p[1] * view.eye[1] + p[2] * view.eye[2])
            };
            let k = if t.seat == me { 1.0 } else { 0.22 };
            Some((d, (p, k * t.shown(now), KINDS[t.kind() as usize])))
        })
        .collect();
    l.sort_by(|a, b| a.0.total_cmp(&b.0));
    l.into_iter().take(9).map(|x| x.1).collect()
}

/// A pentatonic scale on A (A, B, C sharp, E, F sharp), the spill's chord when its toys have come ashore.
const SCALE: [f32; 5] = [0.0, 2.0, 4.0, 7.0, 9.0];

pub fn degree(n: i32) -> f32 {
    let (o, d) = (n.div_euclid(5), n.rem_euclid(5) as usize);
    110.0 * 2f32.powf(o as f32 + SCALE[d] / 12.0)
}

/// The chimes' notes for the four kinds: duck, turtle, frog, beaver.
pub const CHIME: [i32; 4] = [13, 10, 12, 8];

/// Smooth noise in 0..1 over `x`, keyed by `k`.
fn wander(k: u32, x: f64) -> f32 {
    let (i, f) = (x.floor(), (x - x.floor()) as f32);
    let a = 0.5 + 0.5 * drift::unit(k, i as i64 as u32);
    let b = 0.5 + 0.5 * drift::unit(k, (i + 1.0) as i64 as u32);
    let s = f * f * (3.0 - 2.0 * f);
    a + (b - a) * s
}

/// The thirty voices from the spill: each a thirtieth of the toys, wandering between 200 and 400 Hz while they
/// are adrift, settling onto its note of the chord as they come ashore, as loud as its share still in view.
pub fn voices(sound: &Sound, spill: &Spill, view: &View, quiet: f32) {
    let mut ashore = [0u32; VOICES];
    let mut seen = [0u32; VOICES];
    let mut x = [0.0f32; VOICES];
    let n = (drift::COUNT / VOICES) as f32;
    for i in (0..drift::COUNT).step_by(7) {
        let v = i % VOICES;
        if matches!(spill.state[i], State::Ashore { .. }) {
            ashore[v] += 1;
        }
        if let Some(s) = view.point(spill.lon[i], spill.lat[i]) {
            seen[v] += 1;
            x[v] += s[0];
        }
    }
    let w = view.centre[0] * 2.0;
    let fade = spill.fade();
    for v in 0..VOICES {
        let share = (ashore[v] as f32 * 7.0 / n).clamp(0.0, 1.0);
        let free = 200.0 * 2f32.powf(wander(v as u32, spill.day() / 30.0));
        let rest = degree((v as i32 * 7) % 15);
        let settle = share.sqrt();
        let hz = free * (1.0 - settle) + rest * settle;
        let vis = (seen[v] as f32 * 7.0 / n).clamp(0.0, 1.0);
        let pan = if seen[v] > 0 {
            (x[v] / seen[v] as f32 / w * 2.0 - 1.0) * 0.7
        } else {
            0.0
        };
        sound.voice(
            v,
            hz,
            0.014 * (0.25 + 0.75 * vis.sqrt()) * fade * quiet,
            pan,
        );
    }
}

/// What the sea did this frame, heard: the toys that landed (at most a few a second), the events.
pub struct Ears {
    landed_at: f64,
    chimed: Vec<(u32, f64)>,
}

impl Default for Ears {
    fn default() -> Ears {
        Ears {
            landed_at: 0.0,
            chimed: Vec::new(),
        }
    }
}

impl Ears {
    pub fn landed(&mut self, sound: &Sound, spill: &Spill, view: &View, now: f64) {
        for &(lon, lat) in &spill.landed {
            if now - self.landed_at < 0.22 {
                return;
            }
            if let Some(s) = view.point(lon, lat) {
                self.landed_at = now;
                let n = 8 + (drift::hash(lon.to_bits(), lat.to_bits()) % 8) as i32;
                let pan = (s[0] / (view.centre[0] * 2.0) * 2.0 - 1.0).clamp(-1.0, 1.0);
                sound.hit(Hit::Note {
                    hz: degree(n),
                    vel: 0.09,
                    pan,
                    bright: 0.5,
                });
            }
        }
    }

    /// The people's toys bob, and chime once a bob: those sitting together in step, a fifth apart; mine
    /// always, the others nearest the middle of the view, at most four.
    pub fn chimes(&mut self, sound: &Sound, toys: &[Floater], me: u32, view: &View, now: f64) {
        let mut heard: Vec<(f32, &Floater, [f32; 2])> = toys
            .iter()
            .filter(|t| t.gone.is_none())
            .filter_map(|t| {
                let s = view.point(t.lon, t.lat)?;
                let d = (s[0] - view.centre[0]).hypot(s[1] - view.centre[1]);
                Some((if t.seat == me { -1.0 } else { d }, t, s))
            })
            .collect();
        heard.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, t, s) in heard.into_iter().take(4) {
            let phase = (drift::hash(t.lead, 3) % 1000) as f64 / 1000.0 * BOB;
            let beat = ((now - phase) / BOB).floor();
            let last = self.chimed.iter().position(|c| c.0 == t.seat);
            match last {
                Some(i) if self.chimed[i].1 >= beat => continue,
                Some(i) => self.chimed[i].1 = beat,
                None => {
                    if self.chimed.len() > 128 {
                        self.chimed.remove(0);
                    }
                    self.chimed.push((t.seat, beat));
                    continue;
                }
            }
            let up = if t.lead != t.seat { 3 } else { 0 };
            let hz = degree(CHIME[t.kind() as usize] + up);
            // (another's chime is quieter and duller than mine, so many sound as one soft shimmer)
            let (vel, bright) = if t.seat == me {
                (0.16, 0.8)
            } else {
                (0.045, 0.3)
            };
            let pan = (s[0] / (view.centre[0] * 2.0) * 2.0 - 1.0).clamp(-1.0, 1.0);
            sound.hit(Hit::Note {
                hz,
                vel,
                pan,
                bright,
            });
        }
    }

    /// The world's events: a splash and a note where a toy goes in, a fifth where two meet, a falling note
    /// where one lets go; their sparks too.
    pub fn events(sound: &Sound, sparks: &mut Sparks, events: &[Event], view: &View) {
        use crate::sparks::{Burst, Rings};
        let pan = |lon: f32, lat: f32| {
            view.point(lon, lat)
                .map(|s| (s[0] / (view.centre[0] * 2.0) * 2.0 - 1.0).clamp(-1.0, 1.0))
        };
        for e in events.iter().take(16) {
            match *e {
                Event::Splash {
                    lon,
                    lat,
                    kind,
                    mine,
                } => {
                    let c = KINDS[kind as usize];
                    let (mut b, mut r) = (Burst::splash(c), Rings::drop(c));
                    if !mine {
                        // another's: a small, dim splash and two faint rings, one look for everyone else
                        (b.n, b.speed, b.life) = (36, b.speed * 0.6, 1.8);
                        b.colour = c.map(|x| x * 0.5);
                        (r.rings, r.reach, r.spacing) = (2, 0.025, 0.008);
                        r.each.colour = c.map(|x| x * 0.4);
                    }
                    sparks.burst(lon, lat, b);
                    sparks.rings(lon, lat, r);
                    if let Some(p) = pan(lon, lat) {
                        let vel = if mine { 0.9 } else { 0.12 };
                        sound.hit(Hit::Splash { vel, pan: p });
                        sound.hit(Hit::Note {
                            hz: degree(CHIME[kind as usize]),
                            vel: vel * 0.25,
                            pan: p,
                            bright: if mine { 1.0 } else { 0.3 },
                        });
                    }
                }
                Event::Meet { lon, lat, mine } => {
                    let mut b = Burst::splash([0.95, 0.9, 0.7]);
                    b.n = if mine { 70 } else { 30 };
                    b.speed *= 0.7;
                    sparks.burst(lon, lat, b);
                    if let Some(p) = pan(lon, lat) {
                        let vel = if mine { 0.2 } else { 0.08 };
                        sound.hit(Hit::Note {
                            hz: degree(10),
                            vel,
                            pan: p,
                            bright: 1.0,
                        });
                        sound.hit(Hit::Note {
                            hz: degree(13),
                            vel,
                            pan: p,
                            bright: 1.0,
                        });
                    }
                }
                Event::Leave { lon, lat } => {
                    if let Some(p) = pan(lon, lat) {
                        sound.hit(Hit::Note {
                            hz: degree(5),
                            vel: 0.06,
                            pan: p,
                            bright: 0.3,
                        });
                    }
                }
            }
        }
    }
}
