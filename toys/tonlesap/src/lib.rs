//! Tonlé Sap (a working title): the river that runs backward. In the monsoon the Mekong rises above the
//! Great Lake, and the Tonlé Sap, which drains the lake into the Mekong at Phnom Penh, runs backward up into
//! it; the lake grows about fivefold over its forest and the water climbs the stilts of its villages; in
//! October the river turns and drains it (`river.rs`). Seen from a platform on the river's bank above
//! Phnom Penh, among stilt houses like Kampong Phluk's; the year runs a month every seven and a half seconds, and a
//! drag runs it by hand. Rafts of floating plants show which way the current runs (`drift.rs`).
//!
//! Made as the Archives of the Planet's operators made their colour plates (1909–1931): on Lumière
//! Autochromes, a mosaic of dyed potato-starch grains over a black-and-white emulsion, exposed for
//! seconds, reversed, and held to the light (`plate.rs`). The plate is always being exposed: what moves on
//! the river smears, what stands still stays sharp, and a held finger keeps the shutter open longer.

pub mod band;
pub mod disc;
pub mod drift;
pub mod plate;
pub mod river;
pub mod sound;

use drift::Drift;
use plate::{Plate, SceneU};
use river::{River, Rules};
use sound::Sound;
use toy_kit::later::Later;
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// Where it is: the Tonlé Sap's bank just above its meeting with the Mekong at Phnom Penh (lon, lat).
pub const PLACE: (f64, f64) = (104.918, 11.618);

/// The day it opens on (September 9: the river running backward, three and a half weeks before it turns,
/// so the first seconds hold the turn), and the
/// year's pace left alone (days a second: a month in seven and a half seconds).
const OPEN_DAY: f64 = 252.0;
const PACE: f64 = 4.0;
/// Days a drag across the plate's whole width runs.
const DRAG_DAYS: f64 = 150.0;
/// The exposure: its time constant at rest, the longest a held finger makes it, how fast it lengthens;
/// a snapshot's (the switch off: no plate was ever that fast).
const EXPOSURE: f32 = 0.45;
const LONGEST: f32 = 3.0;
const LENGTHEN: f32 = 2.2;
const SNAPSHOT: f32 = 0.02;
/// The exposure's gain: the lens's stop and the plate's speed together.
const GAIN: f32 = 2.9;
/// A grain's size on the screen, in points (real grains were a hundredth of a millimetre: SOURCES.md).
const GRAIN_PT: f32 = 1.3;
/// Points a finger moves before it is a drag; seconds before a still finger is a hold, not a tap.
const SLOP: f64 = 9.0;
const TAP: f64 = 0.3;

const RULES: [&str; 3] = [
    "The Mekong floods",
    "The lake fills",
    "Exposures of seconds",
];

struct Finger {
    id: u64,
    at: [f64; 2],
    last: [f64; 2],
    down: f64,
    dragged: bool,
}

pub struct TonleSap {
    plate: Later<Plate>,
    river: River,
    drift: Drift,
    sound: Sound,
    on: [bool; 3],
    day: f64,
    level: f32,
    current: f32,
    wet: f32,
    tau: f32,
    held: f32,
    finger: Option<Finger>,
    size_pt: [f64; 2],
    t: f64,
    /// when the plate was last drawn: the light since then is this frame's share of the exposure
    drawn: Option<f64>,
}

fn ease(x: &mut f32, to: f32, dt: f32, tau: f32) {
    *x += (to - *x) * (1.0 - (-dt / tau).exp());
}

/// The rains (0 dry .. 1 the monsoon's height): May to October.
fn rains(day: f64) -> f32 {
    let d = day.rem_euclid(365.0) as f32;
    let up = ((d - 110.0) / 40.0).clamp(0.0, 1.0);
    let down = ((310.0 - d) / 30.0).clamp(0.0, 1.0);
    (up * down).powf(0.8)
}

impl TonleSap {
    fn aspect(&self) -> f32 {
        ((self.size_pt[0] / self.size_pt[1].max(1.0)) as f32).clamp(0.2, 5.0)
    }
    fn rules(&self) -> Rules {
        Rules {
            monsoon: self.on[0],
            lake: self.on[1],
        }
    }
    /// A point (in points) on the plate as (u across from the centre, v down from the top), in plate heights.
    fn plate_point(&self, p: [f64; 2]) -> (f32, f32) {
        let h = self.size_pt[1].max(1.0);
        (
            ((p[0] - 0.5 * self.size_pt[0]) / h) as f32,
            (p[1] / h) as f32,
        )
    }
    /// The point (in points) where the river is at (x, z) at today's level.
    fn on_plate(&self, x: f32, z: f32) -> [f64; 2] {
        let h = self.size_pt[1];
        let u = x * drift::FOCAL / z;
        let v = drift::HORIZON + drift::FOCAL * (drift::EYE - self.level) / z;
        [self.size_pt[0] * 0.5 + u as f64 * h, v as f64 * h]
    }

    fn tap(&mut self, p: [f64; 2]) {
        let (u, v) = self.plate_point(p);
        self.sound.tap(1.0 - v.clamp(0.0, 1.0));
        if let Some(at) = drift::on_water(u, v, self.level) {
            // only where the river is, not on the bank's mud
            if at[1] > 4.0 && at[1] < 80.0 {
                let aspect = self.aspect();
                self.drift.drop(at, aspect);
            }
        }
    }

    fn uniform(&self, light: [u32; 2]) -> SceneU {
        let mut river = [self.current, self.day as f32, self.wet, 0.0];
        let things = self.drift.slots();
        river[3] = things[drift::WALKER][0];
        SceneU {
            a: [
                light[0] as f32,
                light[1] as f32,
                (self.t % 10_000.0) as f32,
                self.aspect(),
            ],
            cam: [drift::EYE, drift::HORIZON, drift::FOCAL, self.level],
            river,
            things,
        }
    }
}

impl Toy for TonleSap {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let river = River::new();
        let size_pt = ctx.points();
        let aspect = ((size_pt[0] / size_pt[1].max(1.0)) as f32).clamp(0.2, 5.0);
        let rules = Rules {
            monsoon: true,
            lake: true,
        };
        let today = river.at(OPEN_DAY, rules);
        let grain = GRAIN_PT * (ctx.width as f32 / size_pt[0].max(1.0) as f32);
        Ok(TonleSap {
            plate: {
                let (gpu, screen) = (ctx.gpu.clone(), [ctx.width, ctx.height]);
                Later::new(move || Plate::new(&gpu, screen, grain))
            },
            river,
            drift: Drift::new(1915, aspect),
            sound: Sound::default(),
            on: [true; 3],
            day: OPEN_DAY,
            level: today.level,
            current: today.current,
            wet: rains(OPEN_DAY),
            tau: EXPOSURE,
            held: 0.0,
            finger: None,
            size_pt,
            t: 0.0,
            drawn: None,
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size_pt = ctx.points();
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let p = [e.x, e.y];
        match e.phase {
            Phase::Down if self.finger.is_none() => {
                self.finger = Some(Finger {
                    id: e.id,
                    at: p,
                    last: p,
                    down: self.t,
                    dragged: false,
                });
                self.held = 0.0;
                self.sound.shutter(true);
                ctx.haptic();
            }
            Phase::Move => {
                let w = self.size_pt[0].max(1.0);
                if let Some(f) = self.finger.as_mut().filter(|f| f.id == e.id) {
                    if !f.dragged && (p[0] - f.at[0]).hypot(p[1] - f.at[1]) > SLOP {
                        f.dragged = true;
                    }
                    if f.dragged {
                        let dx = p[0] - f.last[0];
                        if dx.is_finite() {
                            self.day += dx / w * DRAG_DAYS;
                        }
                    }
                    f.last = p;
                }
            }
            Phase::Up | Phase::Cancel => {
                if let Some(f) = self.finger.take_if(|f| f.id == e.id) {
                    self.sound.shutter(false);
                    if e.phase == Phase::Up && !f.dragged && self.t - f.down < TAP {
                        self.tap(p);
                    }
                }
            }
            _ => {}
        }
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, dt: f64) {
        let dt = (dt as f32).clamp(0.0, 0.1);
        self.t = t;
        let dragging = self.finger.as_ref().is_some_and(|f| f.dragged);
        if !dragging {
            // while the shutter is held open the year all but waits for the plate, so the long exposure
            // smears what the current carries, not the season's rise
            let waiting = 0.06 + 0.94 * (-self.held / LENGTHEN).exp();
            self.day += PACE * (waiting * dt) as f64;
        }
        if !self.day.is_finite() {
            self.day = OPEN_DAY;
        }
        self.day = self.day.rem_euclid(365.0 * 1000.0);
        let today = self.river.at(self.day, self.rules());
        let before = self.current;
        ease(&mut self.level, today.level, dt, 0.45);
        ease(&mut self.current, today.current, dt, 0.45);
        let wet = if self.on[0] { rains(self.day) } else { 0.0 };
        ease(&mut self.wet, wet, dt, 0.6);
        if (before > 0.02 && self.current <= 0.02) || (before < 0.02 && self.current >= 0.02) {
            self.sound.turn();
        }
        // the shutter: open longer the longer a still finger holds it
        let still = self.finger.as_ref().is_some_and(|f| !f.dragged);
        if still {
            self.held += dt;
        } else {
            self.held = 0.0;
        }
        let target = if !self.on[2] {
            SNAPSHOT
        } else {
            EXPOSURE + (LONGEST - EXPOSURE) * (1.0 - (-self.held / LENGTHEN).exp())
        };
        let rate = if target > self.tau { 0.25 } else { 0.5 };
        ease(&mut self.tau, target, dt, rate);
        let aspect = self.aspect();
        self.drift
            .step(dt, self.current, self.day, aspect, self.level);
        if self.drift.dropped.take().is_some() {
            self.sound.splash();
        }
        for _ in self.drift.strokes.drain(..) {
            self.sound.oar(0.5);
        }
        self.sound
            .river(self.current, self.wet, self.drift.racing());
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let grain = GRAIN_PT * (ctx.width as f32 / self.size_pt[0].max(1.0) as f32);
        let screen = [ctx.width, ctx.height];
        let since = match self.drawn {
            Some(d) if self.t >= d => (self.t - d) as f32,
            _ => 1e3,
        };
        self.drawn = Some(self.t);
        let share = 1.0 - (-since.max(1.0 / 240.0) / self.tau.max(0.005)).exp();
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.plate.wait();
        let light = match self.plate.get_mut() {
            Some(plate) => {
                plate.fit(&ctx.gpu, screen, grain.clamp(1.5, 12.0));
                plate.light_size()
            }
            None => return,
        };
        let u = self.uniform(light);
        if let Some(plate) = self.plate.get_mut() {
            plate.frame(&ctx.gpu, &mut enc, target, &u, share, GAIN);
        }
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.plate.ready()
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        Some(format!("{:.3}", self.day.rem_euclid(365.0)))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        if let Ok(d) = saved.trim().parse::<f64>() {
            if d.is_finite() {
                self.day = d.rem_euclid(365.0);
                let today = self.river.at(self.day, self.rules());
                self.level = today.level;
                self.current = today.current;
            }
        }
        let aspect = self.aspect();
        self.drift.sanitise(aspect);
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let s = self.size_pt;
        vec![
            ("river".into(), self.on_plate(-3.0, 40.0)),
            ("house".into(), [s[0] * 0.55, s[1] * 0.3]),
            ("sky".into(), [s[0] * 0.3, s[1] * 0.12]),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let s = self.size_pt;
        Some(info::Demo::new(
            "A river that runs backward. Drag through the months.",
            vec![info::Stroke::drag(
                0.4,
                3.0,
                [s[0] * 0.2, s[1] * 0.62],
                [s[0] * 0.85, s[1] * 0.62],
            )],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "the Autochromes of the Archives of the Planet",
            maker: "Albert Kahn's operators",
            place: "Indochina",
            year: 1915,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum()
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Each monsoon the Mekong rises above Cambodia's Great Lake. Which way does the river between them run?",
            "Backward: left, away from the palace spire, up into the lake, which grows about fivefold. In October it turns; watch the stilts.",
            "Drag through the months. Tap the water to drop plants. Hold for a longer exposure.",
        ]))
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&RULES, &self.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(r) = self.on.get_mut(i) {
            *r = on;
        }
    }
}

/// The museum card's labels (`toy_kit::info::Exhibit`).
fn museum() -> Vec<info::Exhibit> {
    use info::Exhibit;
    vec![
        Exhibit::look(
            "Autochromes of the Archives of the Planet",
            "Léon Busy and Albert Kahn's other operators, 1909–1931",
            "Glass plates under a mosaic of dyed potato starch, exposed for seconds. Busy made his in Indochina from 1914.",
        )
        .see("See the plates at the Musée Albert-Kahn", "https://collections.albert-kahn.hauts-de-seine.fr/"),
        Exhibit::sound(
            "Léng-Prèy, a walk in the forest",
            "A mohori orchestra, recorded in Paris on 25 July 1931",
            "A 78 for the Musée de la parole et du geste: a 21-bar roneat and the chhing's little cymbals. Here the river plays them.",
        )
        .see("Listen at the CNRS sound archive", "https://archives.crem-cnrs.fr/archives/items/CNRSMH_I_1932_001_061_01/"),
        Exhibit::real(
            "The Tonlé Sap's flood pulse",
            "Cambodia's Great Lake and the river that feeds and drains it",
            "It runs up into the lake from May or June, and out again from October or November.",
        )
        .see("Read about the Tonlé Sap", "https://en.wikipedia.org/wiki/Tonl%C3%A9_Sap"),
        Exhibit::place(
            "Phnom Penh, and Kampong Phluk",
            "Bon Om Touk, the Water Festival, at November's full moon",
            "Boat races on the river at Phnom Penh as it turns. At Kampong Phluk, near Siem Reap, the houses stand on stilts six to nine metres tall.",
        )
        .see("Read about the Water Festival", "https://en.wikipedia.org/wiki/Bon_Om_Touk"),
    ]
}

toy_kit::ios_shell!(TonleSap);
