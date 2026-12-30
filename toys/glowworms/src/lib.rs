//! Waitomo (a working title): the Glowworm Grotto in the Waitomo Caves, New Zealand, from a boat drifting in
//! on the stream in the dark. The ceiling is a field of blue-green lights, Arachnocampa luminosa larvae, each
//! with a curtain of beaded silk snares hanging under it, all of it mirrored in the black water; midges hatched
//! from the stream fly up to the brightest lights and stick, and are hauled up and eaten (`colony.rs`). A tap
//! is a sound (an oar on the water, a voice on the rock) and the lights near it go out in a spreading wave and
//! come back one by one; a drag lifts midges off the water; a shake rocks the boat and the reflection breaks.
//!
//! Drawn as Jordan Belson and Henry Jacobs' Vortex (Morrison Planetarium, San Francisco, 1957–59) was shown: on
//! a dark dome, by a star projector whose pierced plates are the colony (`projector.rs`), its holes closing
//! in a spreading darkness, and the interference projector's moiré on the water (`water.rs`, `dome.wgsl`), with tape music turned round
//! a ring of speakers (`sound.rs`, `tape.rs`).

pub mod cave;
pub mod colony;
pub mod dome;
pub mod projector;
pub mod sound;
pub mod tape;
pub mod water;

#[cfg(test)]
mod clock_tests;

use cave::{dot, len, norm, sub, Camera, Hit, V3};
use colony::{Colony, Rng, RULES};
use dome::{Dome, Scene};
use projector::{Frame, Projector};
use sound::{Cue, Sound, SECTORS};
use toy_kit::later::Later;
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Haptic, Phase, PointerEvent, Synth, Toy};
use water::Water;

/// Where it is: the Glowworm Grotto, Waitomo Glowworm Caves, New Zealand (lon, lat).
pub const PLACE: (f64, f64) = (175.1036, -38.2608);

const SEED: u32 = 0x00A7_A0C1;
/// A touch that moves less than this (points) and lifts within `TAP_S` is a tap.
const TAP_PT: f64 = 14.0;
const TAP_S: f64 = 0.45;
/// A dragging finger lifts a midge off the water every so many points it moves.
const HATCH_PT: f64 = 9.0;

struct Finger {
    id: u64,
    from: [f64; 2],
    at: [f64; 2],
    t0: f64,
    moved: bool,
    debt: f64,
}

/// A stalactite over the stream: it drips on its own loop, always into the same place.
struct Drip {
    at: [f32; 2],
    period: f32,
    beats: [f32; 3],
    speed: f32,
}

/// The boat: where it drifts, and how hard it is rocking.
struct Boat {
    rock: f32,
    last_sway: f32,
}

pub struct Waitomo {
    colony: Colony,
    projector: Projector,
    water: Water,
    /// Its pipeline compiled off the frame (about 20 ms of the opening here): `warm` waits for it.
    dome: Later<Dome>,
    frame: Frame,
    sound: Sound,
    fingers: Vec<Finger>,
    drips: Vec<Drip>,
    boat: Boat,
    cam: Camera,
    rng: Rng,
    t: f64,
    /// the shell's time at the first update: the toy's own clock starts there, at 0, on any shell
    origin: Option<f64>,
    next_midge: f64,
    still: bool,
    /// the screen in points
    pts: [f64; 2],
}

/// Where the boat is at `t`: drifting in from the mouth, then easing along under the colony and back.
fn boat_at(t: f64) -> V3 {
    let t = t as f32;
    let z = 2.4 - 4.8 * (-t / 16.0).exp() + 1.4 * (t * 0.013).sin();
    [0.35 * (t * 0.031).sin(), 0.55, z]
}

fn camera(t: f64, rock: f32, w: f32, h: f32) -> Camera {
    let tt = t as f32;
    let yaw = 0.07 * (tt * 0.045 + 0.4).sin();
    let pitch = 0.2 + 0.03 * (tt * 0.06).sin() + 0.045 * rock * (tt * 3.9).sin();
    let roll = 0.07 * rock * (tt * 3.0 + 1.0).sin();
    let bob = 0.02 * rock * (tt * 3.9).cos();
    let at = boat_at(t);
    Camera::new([at[0], at[1] + bob, at[2]], yaw, pitch, roll, w, h)
}

/// The stalactites that drip, each on its own loop (Jacobs' loops of different lengths: they fall together
/// only now and then).
fn drips() -> Vec<Drip> {
    vec![
        Drip {
            at: [-0.9, 5.5],
            period: 4.3,
            beats: [0.4, 2.9, -1.0],
            speed: 1.0,
        },
        Drip {
            at: [1.4, 7.8],
            period: 5.9,
            beats: [1.7, 3.1, 5.0],
            speed: 0.8,
        },
        Drip {
            at: [0.2, 4.2],
            period: 7.1,
            beats: [2.2, -1.0, -1.0],
            speed: 1.25,
        },
        Drip {
            at: [-2.1, 10.5],
            period: 3.3,
            beats: [0.9, -1.0, -1.0],
            speed: 0.66,
        },
    ]
}

impl Waitomo {
    fn size(ctx: &Ctx) -> (f32, f32) {
        (ctx.width.max(1) as f32, ctx.height.max(1) as f32)
    }

    /// Where a sound at `p` comes from, as the eye hears it (radians, 0 ahead, positive right).
    fn az(&self, p: V3) -> f32 {
        let d = sub(p, self.cam.at);
        let f = norm([self.cam.f[0], 0.0, self.cam.f[2]]);
        let r = [f[2], 0.0, -f[0]];
        dot(d, r).atan2(dot(d, f))
    }

    fn ray(&self, ctx: &Ctx, at: [f64; 2]) -> Hit {
        let px = [(at[0] * ctx.ppp) as f32, (at[1] * ctx.ppp) as f32];
        cave::cast(self.cam.at, self.cam.ray(px))
    }

    /// Where a dragging finger lifts midges: in the air along its ray, no farther than an arm's length of
    /// water off (so they rise under the finger), or on the water where the ray meets it first.
    fn under_finger(&self, ctx: &Ctx, at: [f64; 2]) -> Option<V3> {
        let px = [(at[0] * ctx.ppp) as f32, (at[1] * ctx.ppp) as f32];
        let d = self.cam.ray(px);
        let reach = match cave::cast(self.cam.at, d) {
            Hit::Water(w) | Hit::Rock(w) => len(sub(w, self.cam.at)),
            Hit::Nothing => return None,
        };
        let p = cave::add(self.cam.at, cave::mul(d, reach.min(3.2)));
        Some([p[0], p[1].max(0.03), p[2]])
    }

    fn tap(&mut self, ctx: &mut Ctx, at: [f64; 2]) {
        let t = self.t as f32;
        match self.ray(ctx, at) {
            Hit::Water(w) => {
                // the oar: a splash on the water and a knock the whole ceiling above hears
                self.water.strike([w[0], w[2]], 1.0, t);
                let above = match cave::cast(w, [0.0, 1.0, 0.0]) {
                    Hit::Rock(p) => p,
                    _ => [w[0], 3.0, w[2]],
                };
                self.colony.disturb(above, 1.0, t);
                self.sound.send(&[Cue::Oar { az: self.az(w) }]);
                ctx.feel(Haptic::Thud);
            }
            Hit::Rock(p) => {
                let speed = 0.75 + 0.5 * self.rng.unit();
                self.colony.disturb(p, 0.9, t);
                self.sound.send(&[Cue::Voice {
                    az: self.az(p),
                    speed,
                }]);
                ctx.haptic();
            }
            Hit::Nothing => {}
        }
    }

    fn drag(&mut self, ctx: &Ctx, i: usize, to: [f64; 2]) {
        let f = &mut self.fingers[i];
        let step = ((to[0] - f.at[0]).powi(2) + (to[1] - f.at[1]).powi(2)).sqrt();
        if !step.is_finite() {
            return;
        }
        f.debt += step;
        let dir = [(to[0] - f.at[0]) as f32, (to[1] - f.at[1]) as f32];
        f.at = to;
        let mut n = 0;
        while self.fingers[i].debt >= HATCH_PT && n < 4 {
            self.fingers[i].debt -= HATCH_PT;
            n += 1;
            let Some(w) = self.under_finger(ctx, to) else {
                continue;
            };
            let j = [self.rng.range(-0.08, 0.08), self.rng.range(-0.08, 0.08)];
            let at = [w[0] + j[0], w[1], w[2] + j[1]];
            let side = dir[0] / (dir[0].abs() + dir[1].abs() + 1e-3);
            let v = [
                self.cam.r[0] * side * 0.3,
                0.55 + 0.3 * self.rng.unit(),
                self.cam.r[2] * side * 0.3 + 0.1,
            ];
            self.colony.hatch(at, v);
            if at[1] < 0.1 {
                self.water.strike([at[0], at[2]], 0.25, self.t as f32);
            }
        }
        if self.fingers[i].debt > HATCH_PT * 4.0 {
            self.fingers[i].debt = 0.0;
        }
    }

    /// The colony as it is when the boat comes in: settled, a few midges about, one already caught on a snare
    /// in view.
    fn open(&mut self, w: f32, h: f32) {
        for i in 0..60 {
            self.colony.step(0.05, -3.0 + i as f32 * 0.05);
        }
        let cam = camera(0.0, 0.0, w, h);
        // the snare nearest the upper middle of the view, within a few metres, with a long thread
        let want = [w * 0.5, h * 0.3];
        let mut best: Option<(usize, f32)> = None;
        for (i, l) in self.colony.larvae.iter().enumerate() {
            let d = len(sub(l.p, cam.at));
            let Some((px, _)) = cam.project(l.p) else {
                continue;
            };
            if !(1.8..4.5).contains(&d) || l.longest < 0.2 {
                continue;
            }
            let off = ((px[0] - want[0]).powi(2) + (px[1] - want[1]).powi(2)).sqrt();
            if best.is_none_or(|(_, o)| off < o) {
                best = Some((i, off));
            }
        }
        let best = best.map(|(i, _)| i);
        if let Some(i) = best {
            self.colony.larvae[i].hunger = 0.9;
            self.colony.caught_on(i);
        }
        // the drips have been ringing the water
        for (k, d) in self.drips.iter().enumerate() {
            self.water.strike(d.at, 0.45, -0.4 - k as f32 * 0.7);
        }
        for k in 0..5 {
            let at = [
                self.rng.range(-2.0, 2.0),
                0.6 + k as f32 * 0.4,
                self.rng.range(2.0, 7.0),
            ];
            self.colony.hatch(at, [0.0, 0.3, 0.0]);
        }
        self.cam = cam;
    }

    fn drip(&mut self, t0: f64, t1: f64) {
        let mut cues = Vec::new();
        for k in 0..self.drips.len() {
            let d = &self.drips[k];
            for &b in &d.beats {
                if b < 0.0 {
                    continue;
                }
                let n0 = ((t0 as f32 - b) / d.period).floor();
                let n1 = ((t1 as f32 - b) / d.period).floor();
                if n1 > n0 {
                    let (at, speed) = (d.at, d.speed);
                    self.water.strike(at, 0.45, t1 as f32);
                    let az = self.az([at[0], 0.0, at[1]]);
                    let near = 1.0 / (1.0 + len(sub([at[0], 0.0, at[1]], self.cam.at)) * 0.15);
                    cues.push(Cue::Drip {
                        az,
                        speed,
                        amp: 0.45 * near,
                    });
                }
            }
        }
        self.sound.send(&cues);
    }

    /// The boat rocks: the hull rings the water fore and aft at each swing, and the larvae nearest feel it.
    fn rock(&mut self, dt: f32) {
        let b = &mut self.boat;
        b.rock *= (-dt / 3.0).exp();
        if b.rock < 0.08 {
            return;
        }
        let sway = (self.t as f32 * 3.9).sin();
        if sway.signum() != b.last_sway.signum() {
            let at = self.cam.at;
            let (f, amp) = (norm([self.cam.f[0], 0.0, self.cam.f[2]]), b.rock);
            let t = self.t as f32;
            self.water
                .strike([at[0] + f[0] * 1.6, at[2] + f[2] * 1.6], amp, t);
            self.water
                .strike([at[0] - f[0] * 0.9, at[2] - f[2] * 0.9], amp * 0.8, t);
        }
        b.last_sway = sway;
    }

    fn listen(&mut self) {
        let mut cues = Vec::new();
        let mut by = [0u32; SECTORS];
        let sector = |az: f32| {
            ((az.rem_euclid(std::f32::consts::TAU) / std::f32::consts::TAU * SECTORS as f32)
                as usize)
                .min(SECTORS - 1)
        };
        for &p in &self.colony.heard.dimmed {
            by[sector(self.az(p))] += 1;
        }
        for (k, &n) in by.iter().enumerate() {
            if n > 0 {
                let az = (k as f32 + 0.5) / SECTORS as f32 * std::f32::consts::TAU;
                cues.push(Cue::Dim { az, n });
            }
        }
        for &p in &self.colony.heard.caught {
            cues.push(Cue::Caught { az: self.az(p) });
        }
        for &p in &self.colony.heard.eaten {
            cues.push(Cue::Eaten { az: self.az(p) });
        }
        self.sound.send(&cues);
        let mut midges = [0.0f32; SECTORS];
        for m in &self.colony.midges {
            if m.state == colony::State::Flying && len(sub(m.p, self.cam.at)) < 9.0 {
                midges[sector(self.az(m.p))] += 1.0;
            }
        }
        let n = self.colony.larvae.len().max(1) as f32;
        let dim = self.colony.larvae.iter().map(|l| l.dim).sum::<f32>() / n;
        self.sound
            .mood(self.colony.all_light(), (1.0 - dim) * 3.0, midges);
    }
}

impl Toy for Waitomo {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let (w, h) = Self::size(ctx);
        let projector = Projector::new(SEED);
        let colony = Colony::new(&projector.places(), SEED ^ 0x5eed);
        let mut toy = Waitomo {
            colony,
            projector,
            water: Water::default(),
            dome: {
                let gpu = ctx.gpu.clone();
                Later::new(move || Dome::new(&gpu))
            },
            frame: Frame::default(),
            sound: Sound::default(),
            fingers: Vec::new(),
            drips: drips(),
            boat: Boat {
                rock: 0.0,
                last_sway: 0.0,
            },
            cam: camera(0.0, 0.0, w, h),
            rng: Rng(SEED ^ 0xbeef),
            t: 0.0,
            origin: None,
            next_midge: 0.8,
            still: ctx.reduce_motion,
            pts: ctx.points(),
        };
        toy.open(w, h);
        Ok(toy)
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        if !(e.x.is_finite() && e.y.is_finite()) {
            return;
        }
        let at = [e.x, e.y];
        match e.phase {
            Phase::Down => {
                self.fingers.retain(|f| f.id != e.id);
                if self.fingers.len() < 10 {
                    self.fingers.push(Finger {
                        id: e.id,
                        from: at,
                        at,
                        t0: self.t,
                        moved: false,
                        debt: HATCH_PT * 0.9,
                    });
                }
            }
            Phase::Move => {
                if let Some(i) = self.fingers.iter().position(|f| f.id == e.id) {
                    let f = &mut self.fingers[i];
                    let d = ((at[0] - f.from[0]).powi(2) + (at[1] - f.from[1]).powi(2)).sqrt();
                    if d > TAP_PT {
                        f.moved = true;
                    }
                    if self.fingers[i].moved {
                        self.drag(ctx, i, at);
                    }
                }
            }
            Phase::Up => {
                if let Some(i) = self.fingers.iter().position(|f| f.id == e.id) {
                    let f = self.fingers.swap_remove(i);
                    if !f.moved && self.t - f.t0 < TAP_S {
                        self.tap(ctx, at);
                    }
                }
            }
            Phase::Cancel => self.fingers.retain(|f| f.id != e.id),
        }
    }

    fn shaken(&mut self, ctx: &mut Ctx) {
        self.boat.rock = if self.still { 0.3 } else { 1.0 };
        let above = [self.cam.at[0], 3.0, self.cam.at[2] + 1.0];
        self.colony.disturb(above, 0.45, self.t as f32);
        self.sound.send(&[Cue::Rock, Cue::Oar { az: 0.0 }]);
        ctx.feel(Haptic::Thud);
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        let t0 = self.t;
        self.t = if t.is_finite() {
            t - *self.origin.get_or_insert(t)
        } else {
            t0 + dt
        };
        let (w, h) = Self::size(ctx);
        self.pts = ctx.points();
        let rock = if self.still { 0.0 } else { self.boat.rock };
        self.cam = camera(if self.still { t0 * 0.3 } else { self.t }, rock, w, h);
        self.rock(dt as f32);
        self.drip(t0, self.t);
        if self.t >= self.next_midge {
            // midges hatch from the stream on their own now and then
            let b = self.cam.at;
            let at = [
                b[0] + self.rng.range(-2.5, 2.5),
                0.03,
                b[2] + self.rng.range(1.5, 8.0),
            ];
            self.colony.hatch(at, [0.0, 0.5, 0.0]);
            self.water.strike([at[0], at[2]], 0.2, self.t as f32);
            self.next_midge = self.t + 0.8 + 2.0 * self.rng.unit() as f64;
        }
        self.colony.step(dt as f32, self.t as f32);
        self.water.step(self.t as f32);
        self.listen();
        self.projector.frame(
            &self.colony,
            &self.cam,
            &self.water,
            self.t as f32,
            &mut self.frame,
        );
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let scene = Scene {
            t: self.t as f32,
            exposure: 6.0,
            floor: self.projector.ambient * 0.004,
            rings: &self.water.rings,
        };
        self.dome.wait();
        let dome = self.dome.get_mut().expect("the dome, made by wait");
        dome.draw(
            &ctx.gpu,
            target,
            [ctx.width.max(1), ctx.height.max(1)],
            &self.cam,
            &self.frame,
            &scene,
        );
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.dome.ready()
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let s = self.pts;
        vec![
            ("ceiling".into(), [s[0] * 0.5, s[1] * 0.3]),
            ("water".into(), [s[0] * 0.25, s[1] * 0.75]),
        ]
    }

    fn demo(&self, ctx: &Ctx) -> Option<info::Demo> {
        let s = ctx.points();
        Some(info::Demo::new(
            "Glowworms lure midges. Drag up from the water.",
            vec![info::Stroke::drag(
                0.4,
                1.4,
                [s[0] * 0.3, s[1] * 0.8],
                [s[0] * 0.5, s[1] * 0.55],
            )],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Vortex",
            maker: "Jordan Belson and Henry Jacobs",
            place: "San Francisco",
            year: 1957,
        })
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        crate::museum()
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "At Waitomo, glowworms hang sticky threads from the cave roof and glow to lure midges up from the stream.",
            "A hungry one glows brighter. A noise puts the lights near it out; they relight one by one. The rules are above.",
            "Tap the water for an oar, the ceiling for a voice: either is a noise. Drag up from the water to raise midges, the pale specks. Shake to rock the boat.",
        ]))
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&RULES, &self.colony.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(r) = self.colony.on.get_mut(i) {
            *r = on;
        }
    }
}

toy_kit::ios_shell!(Waitomo);

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Vortex",
            "Jordan Belson and Henry Jacobs, Morrison Planetarium, San Francisco, 1957",
            "Star, interference and zoomer projectors thrown on a black dome, the sound whirled round it by hand.",
        ).at(-122.42, 37.77)
        .see("See it at the Center for Visual Music", "https://www.centerforvisualmusic.org/Belson"),
        Exhibit::sound(
            "Vortex's tape music",
            "Henry Jacobs and the composers whose tapes he played, San Francisco, 1957 to 1959",
            "Tape pieces played through speakers round the dome, the sound moved from one to the next by hand.",
        ).at(-122.42, 37.77)
        .see("Read about the concerts", "https://www.centerforvisualmusic.org/Belson"),
        Exhibit::real(
            "Cave glowworms glowing together",
            "Andrew Maynard and David Merritt, University of Queensland, 2013",
            "A cave colony's light rises and falls as one, so it glows brightest when the prey are flying.",
        ).at(153.01, -27.50)
        .see("Read the study", "https://academic.oup.com/icb/article/53/1/154/627390"),
        Exhibit::place(
            "Waitomo Glowworm Caves, New Zealand",
            "Daily, on a guided boat tour",
            "By boat through the grotto, under thousands of glowworms. Book ahead.",
        )
        .see("Plan a visit", "https://www.waitomo.com/glowworms-and-caves/waitomo-glowworm-caves"),
    ]
}
