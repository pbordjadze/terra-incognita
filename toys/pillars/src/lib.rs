//! Light Pillars (a working title): the Tsugaru Strait off Hakodate on a winter night, from the cliff at
//! Tachimachi Cape. Squid boats fish under rows of lamps; in still air well below freezing, flat plate crystals
//! of ice fall face down, wobbling a few degrees, and every one is a little mirror. The ones tilted just so
//! send a lamp's light to the eye, and together they stand a pillar of light over every boat (漁火光柱, isaribi
//! kōchū, seen over Hakodate on 24 November 2016 and since). A tap lights a boat or puts one out; a sideways drag
//! is wind, which leans and fans the pillars; a shake is a gust that tumbles the crystals.
//!
//! Filmed as László Moholy-Nagy filmed his Light Prop for an Electric Stage (Berlin, 1930) in *Ein Lichtspiel
//! schwarz weiss grau*: coloured lamps switched by a drum (`fleet.rs`), small moving mirrors catching them
//! (`air.rs`), the light they throw on the dark (`scene.wgsl`), shot on black-and-white film (`film.rs`).

pub mod air;
pub mod film;
pub mod fleet;
pub mod lab;
pub mod machine;
pub mod optics;
pub mod sound;

#[cfg(test)]
mod clock_tests;

use air::{Air, RULES};
use film::{Pictures, Shot, FPS};
use fleet::{Fleet, Switched};
use machine::Machine;
use optics::Camera;
use sound::{Engine, Sound, Tick, Wire};
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// Where it is: the sea off Tachimachi Cape, Hakodate, Hokkaido (lon, lat).
pub const PLACE: (f64, f64) = (140.728, 41.742);

/// A tap is shorter than this (s) and moves less than this (points).
const TAP_S: f64 = 0.35;
const TAP_PT: f32 = 12.0;
/// The scale the Trautoniums' wires are marked in (semitones over each one's lowest note): fourths and fifths.
const SCALE: [f32; 8] = [0.0, 5.0, 7.0, 10.0, 12.0, 15.0, 17.0, 19.0];
/// The three Trautoniums' lowest notes (Hz): D2, D3, D4, bass, middle and high.
const REGISTERS: [f32; 3] = [73.42, 146.83, 293.66];

struct Finger {
    id: u64,
    from: [f32; 2],
    at: [f32; 2],
    t0: f64,
    t: f64,
    moved: bool,
}

pub struct LightPillars {
    cam: Camera,
    fleet: Fleet,
    air: Air,
    pics: Pictures,
    sound: Sound,
    fingers: Vec<Finger>,
    t: f64,
    /// the shell's time at the first update: the toy's own clock starts there, at 0, on any shell
    origin: Option<f64>,
    /// the film frame the air last flashed for
    frame: i64,
    seed: u32,
    /// the Light Prop's turning parts in front of the lamps
    machine: Machine,
    slow: bool,
}

impl LightPillars {
    fn camera(ctx: &Ctx) -> Camera {
        let p = ctx.points();
        Camera::new([p[0] as f32, p[1] as f32])
    }

    fn pan(&self, x: f32) -> f32 {
        ((x / self.cam.w) * 2.0 - 1.0).clamp(-1.0, 1.0) * 0.85
    }

    fn rnd(&mut self) -> u32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed
    }

    fn tap(&mut self, ctx: &mut Ctx, p: [f32; 2]) {
        let ray = self.cam.ray(p);
        let sea = self.cam.sea_distance(p);
        let seed = self.rnd();
        self.fleet.tap(ray, sea, self.cam.f, self.t, seed);
        ctx.haptic();
    }

    /// The fleet's switching: relays click, and a newly lit boat's pillar finds its crystals.
    fn switched(&mut self) {
        for ev in std::mem::take(&mut self.fleet.events) {
            match ev {
                Switched::On(id) | Switched::Off(id) => {
                    let Some(b) = self.fleet.boats.iter().find(|b| b.id == id).copied() else {
                        continue;
                    };
                    if matches!(ev, Switched::On(_)) {
                        self.air.lamp_lit(&b);
                    }
                    let x = self.cam.point([b.a, 0.0])[0];
                    self.sound.click(0.5, self.pan(x));
                }
                Switched::Phase => self.sound.click(0.4, -0.6),
            }
        }
    }

    /// The film's next frame: which crystals flash, and their ticks.
    fn flash(&mut self, ppp: f32) {
        self.air.flash(&self.fleet.boats, &self.cam, ppp);
        let mut onsets: Vec<&air::Glint> = self.air.glints.iter().filter(|g| g.onset).collect();
        onsets.sort_by(|a, b| b.bright.total_cmp(&a.bright));
        let mut ticks = Vec::with_capacity(6);
        for (i, g) in onsets.iter().take(6).enumerate() {
            let deg = SCALE[((g.e / 0.3 * 8.0).max(0.0) as usize).min(7)];
            ticks.push(Tick {
                delay: i as f32 / (6.0 * FPS as f32),
                hz: 587.33 * 2f32.powf(deg / 12.0),
                amp: (g.bright.sqrt() * 0.07).min(0.16),
                pan: ((g.at[0] / self.cam.w) * 2.0 - 1.0).clamp(-1.0, 1.0) * 0.85,
            });
        }
        if !ticks.is_empty() {
            self.sound.tick(&ticks);
        }
    }

    /// A place on the open sea in the widest gap between the lit boats (points), for the demo's tap to light
    /// a new one rather than put one out.
    fn open_sea(&self) -> [f64; 2] {
        let c = &self.cam;
        let lit: Vec<f32> = self
            .fleet
            .boats
            .iter()
            .filter(|b| b.on)
            .map(|b| c.point([b.a, 0.0])[0])
            .collect();
        let x = (0..=24)
            .map(|i| c.w * (0.2 + 0.6 * i as f32 / 24.0))
            .max_by(|a, b| {
                let gap = |x: f32| lit.iter().map(|l| (l - x).abs()).fold(f32::MAX, f32::min);
                gap(*a).total_cmp(&gap(*b))
            })
            .unwrap_or(c.w * 0.5);
        [x as f64, c.yh as f64 + 45.0]
    }

    /// The three brightest pillars as three Trautoniums, and every lit boat's generator.
    fn voices(&self) {
        let st = self.air.stats();
        let calm = (0.04 / st.sigma).min(1.0);
        // each pillar's light: its steady glow, and the flashes in it this frame
        let mut lit: Vec<(f32, &fleet::Boat)> = self
            .fleet
            .boats
            .iter()
            .filter(|b| b.level > 0.02)
            .map(|b| {
                let rk = (b.d * 0.001).max(0.8);
                let glow = b.strength() * st.fill * (st.plates * calm + 0.06) / rk;
                // by the boat's id: the fleet may have changed since the film's last frame
                let flashes = self.air.flashes(b.id);
                (glow * 0.55 + (flashes * 4.0).sqrt() * 0.6, b)
            })
            .collect();
        lit.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut top: Vec<(f32, &fleet::Boat)> = lit.iter().take(3).copied().collect();
        top.sort_by(|a, b| a.1.d.total_cmp(&b.1.d));
        let mut wires = [Wire::default(); 3];
        let bend = st.lean[0] * 40.0;
        for (i, (light, b)) in top.iter().enumerate() {
            let deg = SCALE[(((b.a + 0.25) / 0.5 * 8.0).max(0.0) as usize).min(7)];
            let formant = match b.lamp {
                fleet::Lamp::White => 1500.0,
                fleet::Lamp::Green => 950.0,
                fleet::Lamp::Sodium => 540.0,
            };
            wires[i] = Wire {
                hz: REGISTERS[i] * 2f32.powf((deg + bend) / 12.0),
                level: (light * 0.12).min(0.14),
                formant,
                pan: self.pan(self.cam.point([b.a, 0.0])[0]),
                shake: (self.air.stir * 0.3).min(1.0),
            };
        }
        let engines: Vec<Engine> = self
            .fleet
            .boats
            .iter()
            .map(|b| Engine {
                level: 0.09 * b.level / (b.d * 0.001).max(0.6).powf(0.7),
                pan: self.pan(self.cam.point([b.a, 0.0])[0]),
                rate: 1.0 + ((b.id * 37) % 11) as f32 * 0.004 - 0.02,
            })
            .collect();
        self.sound.play(wires, &engines);
    }
}

impl Toy for LightPillars {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let cam = Self::camera(ctx);
        let fleet = Fleet::new();
        let mut air = Air::new(&fleet.boats, &cam);
        // the crystals have been falling a while
        for _ in 0..40 {
            air.step(&fleet.boats, &cam, 0.05);
        }
        Ok(LightPillars {
            cam,
            fleet,
            air,
            pics: Pictures::new(ctx),
            sound: Sound::default(),
            fingers: Vec::new(),
            t: 0.0,
            origin: None,
            frame: -1,
            seed: 0x0B0A_7123,
            machine: Machine::default(),
            slow: ctx.reduce_motion,
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.cam = Self::camera(ctx);
        if !self.pics.fits(ctx) {
            self.pics = Pictures::new(ctx);
        }
        self.pics.frame = None;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        if !(e.x.is_finite() && e.y.is_finite()) {
            return;
        }
        let p = [e.x as f32, e.y as f32];
        match e.phase {
            Phase::Down => {
                self.fingers.retain(|f| f.id != e.id);
                if self.fingers.len() < 10 {
                    self.fingers.push(Finger {
                        id: e.id,
                        from: p,
                        at: p,
                        t0: self.t,
                        t: self.t,
                        moved: false,
                    });
                }
                self.fleet.touch(self.t);
            }
            Phase::Move => {
                let t = self.t;
                if let Some(f) = self.fingers.iter_mut().find(|f| f.id == e.id) {
                    let dt = (t - f.t).max(1.0 / 120.0) as f32;
                    let vx = (p[0] - f.at[0]) / dt;
                    f.at = p;
                    f.t = t;
                    if (p[0] - f.from[0]).hypot(p[1] - f.from[1]) > TAP_PT {
                        f.moved = true;
                    }
                    if f.moved && vx.is_finite() {
                        self.air.blow(vx, dt);
                    }
                }
                self.fleet.touch(t);
            }
            Phase::Up => {
                if let Some(i) = self.fingers.iter().position(|f| f.id == e.id) {
                    let f = self.fingers.remove(i);
                    if !f.moved && self.t - f.t0 < TAP_S {
                        self.tap(ctx, p);
                    }
                }
            }
            _ => self.fingers.retain(|f| f.id != e.id),
        }
    }

    fn shaken(&mut self, ctx: &mut Ctx) {
        self.air.gust();
        self.machine.gust();
        self.fleet.touch(self.t);
        ctx.haptic();
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1) as f32
        } else {
            0.0
        };
        let t = if t.is_finite() {
            t - *self.origin.get_or_insert(t)
        } else {
            self.t + dt as f64
        };
        self.t = t;
        self.fleet.step(t, dt);
        self.switched();
        self.air.step(&self.fleet.boats, &self.cam, dt);
        self.slow = ctx.reduce_motion;
        self.machine.step(dt, self.fleet.drumming(t), self.slow);
        let frame = (t * FPS).floor() as i64;
        if frame != self.frame {
            self.frame = frame;
            self.flash(ctx.ppp as f32);
        }
        self.voices();
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if !self.pics.fits(ctx) {
            self.cam = Self::camera(ctx);
            self.pics = Pictures::new(ctx);
        }
        if self.pics.frame != Some(self.frame) {
            let shot = Shot {
                cam: &self.cam,
                boats: &self.fleet.boats,
                glints: &self.air.glints,
                stats: self.air.stats(),
                sea_sigma: 0.05 + self.air.wind.abs() * 0.004 + self.air.stir * 0.01,
                wind: self.air.wind,
                t: (self.frame as f64 / FPS) as f32,
                machine: &self.machine,
            };
            self.pics.expose(ctx, &shot);
            self.pics.frame = Some(self.frame);
        }
        let negative = self.machine.negative(self.slow);
        self.pics.project(ctx, target, negative);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let c = &self.cam;
        let mut out = vec![
            ("sea".into(), self.open_sea()),
            ("near-sea".into(), [c.w as f64 * 0.3, c.yh as f64 + 160.0]),
            ("sky".into(), [c.w as f64 * 0.5, c.yh as f64 * 0.4]),
            ("left".into(), [c.w as f64 * 0.15, c.yh as f64 + 30.0]),
            ("right".into(), [c.w as f64 * 0.85, c.yh as f64 + 30.0]),
        ];
        if let Some(b) = self.fleet.boats.iter().find(|b| b.on) {
            let e = -(optics::H_EYE - optics::Y_LAMP) / b.d;
            let p = c.point([b.a, e]);
            out.push(("boat".into(), [p[0] as f64, p[1] as f64]));
        }
        out
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        Some(info::Demo::new(
            "Every ice crystal is a mirror. Tap the sea.",
            // held a little longer than a bare tap (still a tap to the toy), so the ghost is seen pressing
            vec![info::Stroke {
                start: 0.5,
                seconds: 0.3,
                path: vec![self.open_sea()],
            }],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "the Light Prop for an Electric Stage",
            maker: "László Moholy-Nagy",
            place: "Berlin",
            year: 1930,
        })
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        crate::museum()
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Off Hakodate, on the coldest still nights, flat ice crystals drift down almost level.",
            "Each crystal is a mirror. Those tilted just right send a squid boat's lamps to your eye, and together stand a pillar over it. The rules are above.",
            "Tap the sea to light a boat or put one out. Drag sideways for wind; shake for a gust.",
        ]))
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&RULES, &self.air.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(r) = self.air.on.get_mut(i) {
            *r = on;
        }
    }
}

toy_kit::ios_shell!(LightPillars);

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Light Prop for an Electric Stage",
            "László Moholy-Nagy, Berlin, 1930",
            "Bulbs switched by a drum lit moving mirrors, glass and perforated metal; he filmed the light it threw.",
        ).at(13.40, 52.52)
        .see("See it at the Harvard Art Museums", "https://harvardartmuseums.org/art/299819"),
        Exhibit::sound(
            "The Trautonium",
            "Friedrich Trautwein and Oskar Sala, Berlin, 1930",
            "A neon tube's sawtooth through two resonant circuits, played by pressing a wire to a rail.",
        ).at(13.40, 52.52)
        .see("See it at the Deutsches Museum", "https://artsandculture.google.com/story/the-legacy-of-oskar-sala/2AXRwg7z734RKQ"),
        Exhibit::real(
            "Light pillars",
            "Kenneth Sassen, Journal of the Optical Society of America A, 1987",
            "Plate crystals' tilts spread in a bell curve about level. Each is a mirror; together, a column over every light.",
        ).at(-111.85, 40.76)
        .see("Read the study", "https://opg.optica.org/abstract.cfm?URI=josaa-4-3-570"),
        Exhibit::place(
            "The Tsugaru Strait off Hakodate, Japan",
            "June to January, the squid boats' season",
            "The boats' lamps line the strait at night. On a still, freezing night their light can stand in pillars.",
        )
        .see("Read Hakodate's page on the boats' lights", "https://www.hakobura.jp/features/8"),
    ]
}
