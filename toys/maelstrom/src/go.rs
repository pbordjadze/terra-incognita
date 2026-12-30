//! The challenge, for whoever wants one (`toy_kit::challenge`): the boats that take people out to the
//! whirlpools at Saltstraumen run in close to them at full tide. A small boat lies moored in the still water
//! by the near shore; touch it and, after three beats, a finger in the water is where it steers (it makes
//! about 7 m/s through the water, and the race runs at up to 10). Each whirlpool it passes close by is one;
//! one that it runs into takes it, and so does the race carrying it out of sight. Each one passed, the next
//! must be passed closer. The tide holds at full
//! flood while it is out.
//!
//! Painted as everything else is, onto the board each phase: the hull a stroke of dark paint along its way,
//! its wake white behind it; the whirlpools passed are white strokes along the foot of the picture in fives,
//! and the best lies there dimmer while the boat is moored.

use crate::brush::{hash, mix, Hand};
use crate::flow::{Flow, U_MAX};
use crate::scene::{DEEP, FOAM};
use crate::view::Camera;
use crate::Maelstrom;
use std::collections::HashSet;
use std::f64::consts::PI;
use toy_kit::challenge::Now;
use toy_kit::rounds::Event;
use toy_kit::{Ctx, Haptic};

/// The boat through the water, m/s, and how fast it gets there (1/s).
const SPEED: f64 = 7.0;
const ANSWER: f64 = 1.6;
/// How near (m, from its middle, beyond the core) a whirlpool must come to count, and to take the boat,
/// and how fast its water must go round to do either (m/s).
const NEAR: f64 = 9.0;
const TAKES: f64 = 1.5;
const STRONG: f64 = 1.8;
/// Out of sight down the stream (m), and the longest a go lasts (s).
const GONE: f64 = 520.0;
const LONGEST: f64 = 150.0;
/// Where the boat is drawn if the mooring is off screen (shares of it), and a finger's reach for it (points).
const MOORING: [f64; 2] = [0.12, 0.56];
const REACH: f64 = 34.0;
const HULL: [f32; 3] = [0.10, 0.07, 0.05];

pub struct Boat {
    pub at: [f64; 2],
    pub vel: [f64; 2],
    /// the way it points (a unit vector), and where it steers for (None: its engine idles)
    pub head: [f64; 2],
    pub to: Option<[f64; 2]>,
    /// the whirlpools passed, by id
    pub passed: HashSet<u32>,
    /// where it was taken, and when (it is drawn going round and down a moment)
    pub taken: Option<(f64, [f64; 2])>,
}

impl Boat {
    fn moored(at: [f64; 2]) -> Boat {
        Boat {
            at,
            vel: [0.0; 2],
            head: [0.6, 0.8],
            to: None,
            passed: HashSet::new(),
            taken: None,
        }
    }
}

/// What a step of the boat came to.
#[derive(PartialEq, Debug)]
pub enum Step {
    On,
    Passed,
    Taken,
    Gone,
}

/// The boat on by `dt` in the race: the water carries it, its engine pushes it toward where it steers.
pub fn step(b: &mut Boat, flow: &Flow, dt: f64) -> Step {
    // each whirlpool passed, the next must be passed closer: 9 m at first, 3 m after a dozen
    let near = (NEAR - 0.5 * b.passed.len() as f64).max(3.0);
    let water = flow.velocity(b.at[0], b.at[1]);
    let want = match b.to {
        Some(to) => {
            let d = [to[0] - b.at[0], to[1] - b.at[1]];
            let l = d[0].hypot(d[1]);
            // easing in over the last few metres, so it holds a point rather than circling it
            let s = SPEED * (l / 6.0).min(1.0);
            if l > 0.1 {
                [d[0] / l * s, d[1] / l * s]
            } else {
                [0.0; 2]
            }
        }
        None => [0.0; 2],
    };
    let through = [b.vel[0] - water[0], b.vel[1] - water[1]];
    let k = (ANSWER * dt).min(1.0);
    let through = [
        through[0] + (want[0] - through[0]) * k,
        through[1] + (want[1] - through[1]) * k,
    ];
    b.vel = [water[0] + through[0], water[1] + through[1]];
    b.at = [b.at[0] + b.vel[0] * dt, b.at[1] + b.vel[1] * dt];
    // the shores hold it
    let edge = crate::flow::shore(b.at[1]) - 3.0;
    b.at[0] = b.at[0].clamp(-edge, edge);
    b.at[1] = b.at[1].max(4.0);
    let s = through[0].hypot(through[1]);
    if s > 0.5 {
        b.head = [through[0] / s, through[1] / s];
    }
    if b.at[1] > GONE {
        return Step::Gone;
    }
    let mut passed = false;
    for v in &flow.vortices {
        if v.swirl() < STRONG {
            continue;
        }
        let d = (v.x - b.at[0]).hypot(v.y - b.at[1]);
        if d < v.r + TAKES {
            b.taken = Some((0.0, [v.x, v.y]));
            return Step::Taken;
        }
        // (a whirlpool the boat drifts past doesn't count: only one it is steered past, under way)
        if d < v.r + near && b.to.is_some() && b.passed.insert(v.id) {
            passed = true;
        }
    }
    if passed {
        Step::Passed
    } else {
        Step::On
    }
}

impl Maelstrom {
    /// The mooring on the sea (m): in the still water by the near shore, 35 m down from the bridge, clear of
    /// the shear where the whirlpools roll.
    pub(crate) fn mooring(&self) -> [f64; 2] {
        let y = 35.0;
        [-(crate::flow::shore(y) - 8.0), y]
    }

    /// The boat on screen (points): out, or at its mooring.
    pub(crate) fn boat_on_screen(&self) -> [f64; 2] {
        let at = self.boat.as_ref().map_or(self.mooring(), |b| b.at);
        self.cam.sea(at[0], at[1]).map_or(
            [self.size_pt[0] * MOORING[0], self.size_pt[1] * MOORING[1]],
            |p| p.0,
        )
    }

    pub(crate) fn on_boat(&self, q: [f64; 2]) -> bool {
        let p = self.boat_on_screen();
        !self.go.playing() && (q[0] - p[0]).hypot(q[1] - p[1]) < REACH
    }

    /// A finger, as the challenge takes it: the moored boat touched, or while a go is out, the one finger
    /// that steers (nothing else then: no rocks, eiders or moon). False: the toy's own.
    pub(crate) fn challenge_pointer(&mut self, e: &toy_kit::PointerEvent) -> bool {
        use toy_kit::Phase;
        let q = [e.x, e.y];
        if self.boat_finger == Some(e.id) {
            if !matches!(e.phase, Phase::Down | Phase::Move) {
                self.boat_finger = None;
            }
            return true;
        }
        if e.phase == Phase::Down && self.on_boat(q) {
            self.start_or_stop(e.t);
            self.boat_finger = Some(e.id);
            return true;
        }
        if !self.go.on() {
            return false;
        }
        match e.phase {
            Phase::Down if self.steer.is_none() => self.steer = Some((e.id, q)),
            Phase::Move => {
                if let Some(s) = self.steer.as_mut().filter(|s| s.0 == e.id) {
                    s.1 = q;
                }
            }
            Phase::Up | Phase::Cancel if self.steer.is_some_and(|s| s.0 == e.id) => {
                self.steer = None;
            }
            _ => {}
        }
        true
    }

    /// The boat touched at its mooring: a go, the tide brought to full flood and held.
    pub(crate) fn start_or_stop(&mut self, t: f64) {
        self.go.toggle(t);
        if self.go.on() {
            self.boat = Some(Boat::moored(self.mooring()));
            if self.flow.flowing() < 0.7 * U_MAX {
                self.flow.theta = if self.flow.dir > 0.0 {
                    PI * 0.5
                } else {
                    PI * 1.5
                };
                self.flow.hurry = self.flow.hurry.max(25.0);
            }
        } else {
            self.boat = None;
        }
    }

    /// The go's boat, score and end, and its sound and feel.
    pub(crate) fn challenge_step(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.go.update(t);
        if self.go.playing() {
            let to = self
                .steer
                .and_then(|(_, q)| self.cam.unproject(q, crate::scene::FAR));
            let s = &self.sound.0;
            if let Some(b) = self.boat.as_mut() {
                b.to = to;
                match step(b, &self.flow, dt) {
                    Step::On => {}
                    Step::Passed => {
                        self.go.add(1.0);
                        s.passed.add(1.0);
                        ctx.feel(Haptic::Tick);
                    }
                    Step::Taken => {
                        s.taken.add(1.0);
                        ctx.feel(Haptic::Thud);
                        self.go.end();
                    }
                    Step::Gone => self.go.end(),
                }
            }
            if matches!(self.go.now(), Now::On { for_s, .. } if for_s > LONGEST) {
                self.go.end();
            }
        } else if let Some((k, _)) = self.boat.as_mut().and_then(|b| b.taken.as_mut()) {
            *k += dt;
        }
        for ev in self.go.take_events() {
            match ev {
                Event::Beat(_) => {
                    self.sound.0.beat.add(1.0);
                    ctx.feel(Haptic::Tick);
                }
                Event::Go => ctx.feel(Haptic::Soft),
                Event::Won(_) => {
                    let best = matches!(self.go.now(), Now::Over { new_best: true, .. });
                    if best {
                        self.sound.0.best.add(1.0);
                    }
                    toy_kit::log(&format!(
                        "maelstrom: the go is over, {} passed (best {})",
                        self.go.score(),
                        self.go.best()
                    ));
                }
                _ => {}
            }
        }
        if !self.go.on() {
            self.boat = None;
            self.skim = None;
        } else if self.go.playing() {
            self.skim = self.find_skim();
        }
    }

    /// A point beside the strongest whirlpool near the boat that it hasn't passed (points): where a good
    /// helmsman steers (the plans' `skim`).
    fn find_skim(&self) -> Option<[f64; 2]> {
        let b = self.boat.as_ref()?;
        let v = self
            .flow
            .vortices
            .iter()
            .filter(|v| v.swirl() > STRONG && !b.passed.contains(&v.id))
            .min_by(|p, q| {
                let dp = (p.x - b.at[0]).hypot(p.y - b.at[1]);
                let dq = (q.x - b.at[0]).hypot(q.y - b.at[1]);
                dp.total_cmp(&dq)
            })?;
        // on the side the boat is on, just outside the reach that takes it
        let side = if b.at[0] < v.x { -1.0 } else { 1.0 };
        let p = [v.x + side * (v.r + NEAR * 0.6), v.y];
        self.cam.sea(p[0], p[1]).map(|s| s.0)
    }
}

/// The boat, the count-in and the whirlpools passed, onto the board.
pub(crate) fn paint(
    hand: &mut Hand,
    cam: &Camera,
    go: &toy_kit::challenge::Challenge,
    boat: Option<&Boat>,
    mooring: [f64; 2],
    phase: u32,
) {
    let now = go.now();
    let (at, head, speed, taken) = match boat {
        Some(b) => (b.at, b.head, b.vel[0].hypot(b.vel[1]), b.taken),
        None => (mooring, [0.6, 0.8], 0.0, None),
    };
    paint_boat(hand, cam, at, head, speed, taken, phase);
    let Some((c, _)) = cam.sea(at[0], at[1]) else {
        return;
    };
    let c = [c[0] as f32, c[1] as f32];
    if let Now::Counting { left } = now {
        for i in 0..left.ceil().clamp(0.0, 3.0) as u32 {
            hand.dab([c[0] - 9.0 + 9.0 * i as f32, c[1] - 26.0], 2.6, FOAM, 0.0);
        }
    }
    let (n, light) = match now {
        Now::Off | Now::Counting { .. } => (go.best() as u32, 0.35),
        Now::On { .. } => (go.score() as u32, 1.0),
        Now::Over {
            new_best, for_s, ..
        } => {
            let blink = new_best && for_s < 3.0 && (for_s * 5.0).sin() < 0.0;
            (go.score() as u32, if blink { 0.4 } else { 1.0 })
        }
    };
    tally(hand, cam, n, light, phase);
}

/// The boat: a stroke of dark paint along its way, a lighter one for its gunwale, and its wake white
/// behind it as long as it is fast; taken, it goes round the whirlpool's eye and down.
fn paint_boat(
    hand: &mut Hand,
    cam: &Camera,
    at: [f64; 2],
    head: [f64; 2],
    speed: f64,
    taken: Option<(f64, [f64; 2])>,
    phase: u32,
) {
    let (at, head, sink) = match taken {
        Some((k, eye)) => {
            // round the eye, tighter and lower
            let a = k * 4.0;
            let r = (at[0] - eye[0]).hypot(at[1] - eye[1]) * (1.0 - k / 2.0).max(0.0);
            let p = [eye[0] + r * a.cos(), eye[1] + r * a.sin()];
            (p, [-a.sin(), a.cos()], (k / 1.6).min(1.0) as f32)
        }
        None => (at, head, 0.0),
    };
    if sink >= 1.0 {
        return;
    }
    let len = 7.0;
    let pt = |along: f64, across: f64| {
        cam.sea(
            at[0] + head[0] * along - head[1] * across,
            at[1] + head[1] * along + head[0] * across,
        )
        .map(|(p, _)| [p[0] as f32, p[1] as f32])
    };
    let Some((_, k)) = cam.sea(at[0], at[1]) else {
        return;
    };
    let w = ((k * 2.4) as f32).clamp(3.0, 18.0) * (1.0 - sink);
    let hull: Vec<[f32; 2]> = [-0.5, -0.2, 0.15, 0.5]
        .iter()
        .filter_map(|u| pt(u * len, 0.0))
        .collect();
    hand.stroke(&hull, w, HULL, 1.0, 0.1);
    let rail: Vec<[f32; 2]> = [-0.4, 0.0, 0.35]
        .iter()
        .filter_map(|u| pt(u * len, 0.25))
        .collect();
    hand.stroke(&rail, w * 0.35, mix(HULL, FOAM, 0.55), 0.8, 0.0);
    // the wake: two white arms from the stern, longer the faster
    let wake = (speed / 6.0).clamp(0.0, 1.0);
    if wake > 0.1 && sink == 0.0 {
        for side in [-1.0f64, 1.0] {
            let arm: Vec<[f32; 2]> = (0..4)
                .filter_map(|j| {
                    let u = j as f64 / 3.0;
                    pt(-len * (0.5 + 1.6 * u * wake), side * (0.6 + 2.2 * u * wake))
                })
                .collect();
            let tint = mix(FOAM, DEEP, 0.15 * hash(phase, side as u32 + 3));
            hand.stroke(&arm, w * 0.45, tint, 0.7, 0.3);
        }
    }
}

/// `n` whirlpools passed, white strokes in fives along the foot of the picture, `light` how bright.
fn tally(hand: &mut Hand, cam: &Camera, n: u32, light: f32, phase: u32) {
    let col = mix(DEEP, FOAM, light);
    let y = cam.size[1] as f32 - 22.0;
    let mid = cam.size[0] as f32 * 0.5;
    let groups = n.div_ceil(5).min(8);
    let gw = 24.0;
    let x0 = mid - groups as f32 * gw * 0.5;
    for g in 0..groups {
        let in_group = (n - g * 5).min(5);
        let gx = x0 + g as f32 * gw;
        for j in 0..in_group.min(4) {
            let x = gx + j as f32 * 4.5 + 2.0 * (hash(g * 7 + j, phase / 6) - 0.5);
            hand.stroke(&[[x, y - 7.0], [x, y + 7.0]], 2.2, col, 1.0, 0.0);
        }
        if in_group == 5 {
            hand.stroke(
                &[[gx - 2.0, y + 5.0], [gx + 16.0, y - 5.0]],
                2.2,
                col,
                1.0,
                0.0,
            );
        }
    }
}
