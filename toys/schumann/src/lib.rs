//! Schumann (a working title): the whole Earth on a vector monitor, ringing with its own lightning. About 44
//! flashes a second fall on it, mostly over land in the local afternoon, the Congo basin most of all; each
//! flash's radio pulse runs round between the ground and the ionosphere, and the cavity rings at 7.8 Hz and
//! its overtones (the Schumann resonances), drawn under the globe as one beam trace. At night the far
//! pulses hop in as tweeks; some big flashes send whistlers along the Earth's field to the other hemisphere.
//! A tap strikes (its ring runs round the globe), a held finger brews a storm cell, a drag spins the Earth
//! under the sun and lets it run on. Its light on Terra's globe is at Kifuka, DR Congo.
//!
//! Drawn as a vector display (`beam.rs`): a display list of line segments a beam draws each refresh, as
//! Atari's vector games did (Asteroids, 1979; Tempest's colour tube, 1981), in I Saw the TV Glow's colours
//! (Schoenbrun, 2024). Heard as natural radio on a VLF receiver (`sound.rs`).

pub mod beam;
pub mod earth;
pub mod scene;
pub mod sky;
pub mod sound;

use beam::{Beam, List};
use earth::{Earth, View};
use scene::{Frame, Trace};
use sky::{Rules, Sky};
use sound::Radio;
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// Where it is on Terra's globe: Kifuka, South Kivu, DR Congo (lon, lat), by the world's densest lightning
/// in the OTD/LIS record.
pub const PLACE: (f64, f64) = (27.73, -2.77);

/// The rules the sheet can switch off.
pub const RULES: [&str; 3] = [
    "The cavity rings",
    "The sun drives the storms",
    "Night lifts the ionosphere",
];

/// One day in this many seconds (the Earth turns under the sun 1,440 times faster than it does).
const DAY_S: f64 = 60.0;
/// The eye looks at the Earth this far east of where the sun is overhead (degrees): mid-afternoon.
const AHEAD: f64 = 52.0;
/// The opening hour (UT): mid-afternoon over Africa.
const START_UT: f64 = 14.0;
const START_LAT: f64 = 4.0;
/// A finger held this long (seconds) without moving brews a storm; moved this far (points) it drags.
const HOLD_S: f64 = 0.3;
const DRAG_PT: f64 = 9.0;

struct Finger {
    id: u64,
    at: [f64; 2],
    last: [f64; 2],
    last_t: f64,
    t0: f64,
    moved: bool,
    on_globe: bool,
    brewing: bool,
    /// the drag's speed (hours a second, degrees a second)
    vel: [f64; 2],
}

pub struct Schumann {
    earth: Earth,
    sky: Sky,
    beam: Beam,
    list: List,
    radio: Radio,
    ut: f64,
    lat0: f64,
    /// the Earth spinning on after a drag (hours a second) and tipping (degrees a second)
    spin: f64,
    tilt: f64,
    fingers: Vec<Finger>,
    t: f64,
    size: [f64; 2],
    on: [bool; 3],
    reduce: bool,
    opened: bool,
}

/// The globe's centre and radius and the trace's place, for a screen (points): the globe and its spectrum
/// one instrument filling the screen from a little below its top to a little above the menu, the globe as
/// wide as the screen allows and the trace close under it.
fn layout(size: [f64; 2]) -> ([f32; 2], f32, Trace) {
    let (w, h) = (size[0].max(1.0) as f32, size[1].max(1.0) as f32);
    let (top, gap, floor) = (h * 0.08, h * 0.035, h * 0.89);
    let r = (w * 0.48)
        .min((floor - top - gap - h * 0.12) / 2.0)
        .max(1.0);
    let th = (r * 1.2).min(floor - top - 2.0 * r - gap).max(1.0);
    let spare = (floor - (top + 2.0 * r + gap + th)).max(0.0);
    let cy = top + spare * 0.5 + r;
    let half = (w * 0.45).min(r * 1.1);
    let trace = Trace {
        x0: w * 0.5 - half,
        x1: w * 0.5 + half,
        base: (cy + r + gap + th).min(h - 12.0),
        h: th,
    };
    ([w * 0.5, cy], r, trace)
}

impl Schumann {
    fn rules(&self) -> Rules {
        Rules {
            cavity: self.on[0],
            sun: self.on[1],
            night: self.on[2],
        }
    }

    fn view(&self) -> View {
        let (c, r, _) = layout(self.size);
        let sub = -15.0 * (self.ut - 12.0);
        View::new(sub + AHEAD, self.lat0, c, r)
    }

    /// A place's screen point (points), if it faces the eye.
    fn at(&self, lon: f64, lat: f64) -> Option<[f64; 2]> {
        let (s, d) = self.view().project(earth::unit(lon, lat));
        (d > 0.0).then_some([s[0] as f64, s[1] as f64])
    }

    fn strike(&mut self, p: [f32; 3], touch: bool) {
        let (ut, rules, ear) = (self.ut, self.rules(), self.view().f);
        self.sky
            .flash(p, self.t, true, touch, ut, rules, ear, &self.radio);
    }

    fn drag(&mut self, i: usize, p: [f64; 2], t: f64) {
        let (_, r, _) = layout(self.size);
        let r = r as f64;
        let f = &mut self.fingers[i];
        let d = [p[0] - f.last[0], p[1] - f.last[1]];
        let dt = (t - f.last_t).max(1e-3);
        f.last = p;
        f.last_t = t;
        if !f.moved && (p[0] - f.at[0]).hypot(p[1] - f.at[1]) > DRAG_PT && !f.brewing {
            f.moved = true;
        }
        if f.brewing {
            return;
        }
        if !f.moved {
            return;
        }
        // a drag turns the Earth under the sun: across, the hour; down, the tilt toward the north
        let dh = d[0] / r * 12.0 / std::f64::consts::PI;
        let dl = d[1] / r * 180.0 / std::f64::consts::PI;
        let k = (dt / 0.06).min(1.0);
        f.vel = [
            f.vel[0] + (dh / dt - f.vel[0]) * k,
            f.vel[1] + (dl / dt - f.vel[1]) * k,
        ];
        let n = self.fingers.iter().filter(|f| f.moved).count().max(1) as f64;
        if dh.is_finite() && dl.is_finite() {
            self.ut = (self.ut + dh / n).rem_euclid(24.0);
            self.lat0 = (self.lat0 + dl / n).clamp(-60.0, 60.0);
        }
        self.spin = 0.0;
        self.tilt = 0.0;
    }
}

impl Toy for Schumann {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let earth = Earth::load();
        let mut sky = Sky::new(&earth);
        // the world has been storming a while before the toy opens: run it two seconds, unheard
        let quiet = Radio::default();
        let rules = Rules {
            cavity: true,
            sun: true,
            night: true,
        };
        let ear = earth::unit(-15.0 * (START_UT - 12.0) + AHEAD, START_LAT);
        for k in 0..60 {
            let t = -2.0 + k as f64 / 30.0;
            sky.step(t, 1.0 / 30.0, START_UT, rules, ear, &quiet);
        }
        Ok(Schumann {
            earth,
            sky,
            beam: Beam::new(&ctx.gpu),
            list: List::default(),
            radio: Radio::default(),
            ut: START_UT,
            lat0: START_LAT,
            spin: 0.0,
            tilt: 0.0,
            fingers: Vec::new(),
            t: 0.0,
            size: ctx.points(),
            on: [true; 3],
            reduce: ctx.reduce_motion,
            opened: false,
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = ctx.points();
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.reduce = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let p = [e.x, e.y];
        if !(p[0].is_finite() && p[1].is_finite()) {
            return;
        }
        match e.phase {
            Phase::Down => {
                if self.fingers.len() >= 10 || self.fingers.iter().any(|f| f.id == e.id) {
                    return;
                }
                let place = self.view().unproject(p);
                if let Some(q) = place {
                    // a touch on the Earth strikes it at once
                    self.strike(q, true);
                    ctx.haptic();
                }
                self.spin *= 0.2;
                self.tilt *= 0.2;
                self.fingers.push(Finger {
                    id: e.id,
                    at: p,
                    last: p,
                    last_t: e.t,
                    t0: self.t,
                    moved: false,
                    on_globe: place.is_some(),
                    brewing: false,
                    vel: [0.0; 2],
                });
            }
            Phase::Move => {
                if let Some(i) = self.fingers.iter().position(|f| f.id == e.id) {
                    self.drag(i, p, e.t);
                }
            }
            _ => {
                if let Some(i) = self.fingers.iter().position(|f| f.id == e.id) {
                    let f = self.fingers.remove(i);
                    if f.moved && !f.brewing {
                        let fresh = e.t - f.last_t < 0.08;
                        if fresh && f.vel.iter().all(|v| v.is_finite()) {
                            self.spin = f.vel[0].clamp(-8.0, 8.0);
                            self.tilt = f.vel[1].clamp(-60.0, 60.0);
                        }
                    }
                }
                self.sky.let_go(e.id);
            }
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        self.t = t;
        // the Earth turns under the sun, and runs on after a fling
        let pace = if self.reduce { 0.3 } else { 1.0 };
        let fling = self.spin * dt;
        self.ut = (self.ut + dt * 24.0 / DAY_S * pace + fling).rem_euclid(24.0);
        self.lat0 = (self.lat0 + self.tilt * dt).clamp(-60.0, 60.0);
        let k = (-dt / 0.8).exp();
        self.spin *= k;
        self.tilt *= k * k;
        if !self.opened && t >= 0.2 {
            self.opened = true;
            // it opens on a big flash in the Congo basin, its ring running out
            self.strike(earth::unit(PLACE.0 - 1.5, PLACE.1 - 1.0), true);
        }
        // fingers held still on the Earth brew a storm under them
        let view = self.view();
        let mut brews = Vec::new();
        for f in &mut self.fingers {
            if !f.moved && f.on_globe && t - f.t0 > HOLD_S {
                if !f.brewing {
                    ctx.haptic();
                }
                f.brewing = true;
            }
            if f.brewing {
                if let Some(q) = view.unproject(f.last) {
                    brews.push((q, f.id));
                }
            }
        }
        for (q, id) in brews {
            self.sky.brew(q, id, t);
        }
        let (ut, rules) = (self.ut, self.rules());
        self.sky.step(t, dt, ut, rules, view.f, &self.radio);
        let period = self.beam.period;
        self.radio
            .tube((1.0 / period) as f32, ((period - 0.008) / 0.02) as f32);
    }

    fn draw(&mut self, ctx: &mut Ctx, out: &wgpu::TextureView) {
        let (_, _, trace) = layout(self.size);
        let view = self.view();
        let frame = Frame {
            earth: &self.earth,
            sky: &self.sky,
            view,
            sun: sky::sun(self.ut),
            t: self.t,
            trace,
            cavity: self.on[0],
        };
        scene::build(&mut self.list, &frame);
        self.beam.draw(
            &ctx.gpu,
            out,
            &self.list,
            self.t,
            [ctx.width, ctx.height],
            ctx.ppp as f32,
        );
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.radio.synth())
    }

    fn save(&self) -> Option<String> {
        Some(format!("{:.4} {:.3}", self.ut, self.lat0))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let mut it = saved.split_whitespace().map(|s| s.parse::<f64>());
        if let (Some(Ok(ut)), Some(Ok(lat))) = (it.next(), it.next()) {
            if ut.is_finite() && lat.is_finite() {
                self.ut = ut.rem_euclid(24.0);
                self.lat0 = lat.clamp(-60.0, 60.0);
                self.spin = 0.0;
                self.tilt = 0.0;
                self.beam.reset();
            }
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let (c, r, trace) = layout(self.size);
        let mut a = vec![
            ("globe".to_string(), [c[0] as f64, c[1] as f64]),
            (
                "limb".to_string(),
                [c[0] as f64 + r as f64 * 0.8, c[1] as f64 - r as f64 * 0.3],
            ),
            (
                "trace".to_string(),
                [(trace.x0 + trace.x1) as f64 * 0.5, trace.base as f64],
            ),
        ];
        if let Some(k) = self.at(PLACE.0, PLACE.1) {
            a.push(("kifuka".to_string(), k));
        }
        a
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let (c, r, _) = layout(self.size);
        let (c, r) = ([c[0] as f64, c[1] as f64], r as f64);
        let tap = [c[0] - r * 0.25, c[1] + r * 0.1];
        let hold = [c[0] + r * 0.2, c[1] - r * 0.25];
        Some(info::Demo::new(
            "The whole Earth, ringing with lightning. Tap to strike.",
            vec![
                info::Stroke::tap(0.5, tap),
                info::Stroke::hold(2.0, 1.8, hold),
            ],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Asteroids",
            maker: "Atari",
            place: "United States",
            year: 1979,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        crate::museum()
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "About 44 flashes a second, mostly over land in the afternoon, the Congo most of all.",
            "Why does the Earth hum? Each flash's radio runs round under the ionosphere and rings it at 7.8 Hz and its overtones, drawn below.",
            "Tap to strike. Hold to brew a storm. Drag to spin. The rules are above.",
        ]))
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&RULES, &self.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(r) = self.on.get_mut(i) {
            *r = on;
        }
        if i == 0 && !on {
            self.sky.rings.clear();
        }
        if i == 2 && !on {
            self.sky.tweeks.clear();
        }
    }
}

toy_kit::ios_shell!(Schumann);

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Asteroids",
            "Lyle Rains and Ed Logg, Atari, 1979",
            "No pixels. A beam draws each line straight onto the glowing glass, and nothing else.",
        ).at(-122.03, 37.37)
        .see("See it at the ZKM, Karlsruhe", "https://zkm.de/en/asteroids"),
        Exhibit::sound(
            "Natural radio",
            "Stephen P. McGreevy, ground-based ELF-VLF recordings, 1991–2000",
            "Lightning's radio, heard straight as sound. It clicks, it chirps, it falls in pitch.",
        ).at(-118.06, 36.61)
        .see(
            "Listen at the University of Iowa",
            "https://space.physics.uiowa.edu/plasma-wave/mcgreevy",
        ),
        Exhibit::real(
            "The Schumann resonances",
            "The Earth–ionosphere cavity",
            "The ground and the ionosphere make a cavity, and lightning keeps it ringing at 7.8, 14.3, 20.8 Hz and up.",
        ).here()
        .see(
            "Read NASA's study",
            "https://ntrs.nasa.gov/api/citations/20120000051/downloads/20120000051.pdf",
        ),
        Exhibit::place(
            "Kifuka, South Kivu",
            "Democratic Republic of the Congo",
            "The most lightning-struck ground in the satellite record. The UK advises against all travel there for now.",
        )
        .see(
            "Read the travel advice",
            "https://www.gov.uk/foreign-travel-advice/democratic-republic-of-the-congo",
        ),
    ]
}
