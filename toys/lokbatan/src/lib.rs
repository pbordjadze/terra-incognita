//! Lökbatan (a working title): the mud volcanoes of the Absheron peninsula, Azerbaijan, where a
//! good share of the world's mud volcanoes stand. Close on a gryphon, a cone of grey mud a couple of
//! metres high, with a smaller one beside it and a salse, a pool of thinner mud, in front: methane from
//! far down comes up the pipe and gathers under the mud in domes that swell and tear (`mud.rs`). A tap
//! bursts a bubble; a finger held on a vent seals it and the gas gathers; held long on the cone, it
//! erupts, and the gas burns. Drawn as Azfilm's technical animation of 1933 was made: cut paper on a
//! stand, shot on black-and-white film (`cut.rs`, `camera.rs`); its sound a sound-on-film track of the
//! same years (`sound.rs`).

pub mod camera;
pub mod cut;
pub mod fire;
pub mod mud;
pub mod scene;
pub mod section;
pub mod sound;

use camera::Camera;
use cut::{hash, Stand};
use mud::{Event, Kind, Mud};
use scene::{Layout, Shot};
use toy_kit::chrome::Haptic;
use toy_kit::info::{Demo, Rules, Stroke, Style};
use toy_kit::switches::Switch;
use toy_kit::{Ctx, Phase, PointerEvent, Synth, Toy};

/// Lökbatan's mud volcano (lon, lat; Wikipedia's).
pub const PLACE: (f64, f64) = (49.7092, 40.3044);
pub const SEED: u32 = 0x1933_0ba7;

/// A tap: quicker than this, and moving less than this many points.
const TAP_S: f64 = 0.3;
const TAP_PT: f64 = 16.0;
const FINGERS: usize = 5;

struct Finger {
    id: u64,
    vent: usize,
    down: [f64; 2],
    down_t: f64,
    travelled: f64,
}

pub struct Lokbatan {
    mud: Mud,
    camera: Camera,
    stand: Stand,
    sound: sound::Sound,
    fingers: Vec<Finger>,
    at: Layout,
    ppp: f64,
    t: f64,
    steady: bool,
    /// The last exposure the pieces were laid for (they move on twos).
    laid: Option<i64>,
}

impl Lokbatan {
    fn layout(ctx: &Ctx) -> Layout {
        Layout::of(ctx.width as f32, ctx.height as f32, ctx.ppp as f32)
    }

    /// The vent a finger at `q` (pixels) works: the one it is on, or else the nearest.
    fn vent_at(&self, q: [f32; 2]) -> usize {
        let at = &self.at;
        let pool = at.vent(&self.mud, 2);
        let pr = mud::POOL_R * at.ppm * 1.3;
        let dx = (q[0] - pool[0]) / pr;
        let dy = (q[1] - pool[1]) / (pr * 0.5);
        if dx * dx + dy * dy < 1.0 {
            return 2;
        }
        let kid = at.vent(&self.mud, 1);
        let kid_foot = at.px(mud::KID_X, 0.0, 0.0);
        let on_kid = (q[0] - kid[0]).abs() < mud::KID_B * at.ppm * 0.7
            && q[1] > kid[1] - 0.5 * at.ppm
            && q[1] < kid_foot[1] + 0.2 * at.ppm;
        if on_kid {
            return 1;
        }
        // the cone, the sky over it, the section under it: the big crater
        if (q[0] - at.cx).abs() < mud::CONE_B * at.ppm || q[1] > at.face {
            return 0;
        }
        let d = |i: usize| {
            let v = at.vent(&self.mud, i);
            (v[0] - q[0]).hypot(v[1] - q[1])
        };
        (0..3).min_by(|&a, &b| d(a).total_cmp(&d(b))).unwrap_or(0)
    }

    fn feel(&mut self, ctx: &mut Ctx, events: &[Event]) {
        let mut strongest: Option<Haptic> = None;
        for e in events {
            let h = match e {
                Event::Erupt => Haptic::Thud,
                Event::Plop { big: true, .. } => Haptic::Firm,
                Event::Thump { .. } => Haptic::Soft,
                Event::Plop { size, .. } if *size > 0.12 => Haptic::Tick,
                _ => continue,
            };
            let rank = |h: Haptic| h as u8;
            if strongest.is_none_or(|s| rank(h) > rank(s)) {
                strongest = Some(h);
            }
        }
        if let Some(h) = strongest {
            ctx.feel(h);
        }
    }
}

impl Toy for Lokbatan {
    // (the film's print pipeline is made on a thread of its own: toy_kit::film)
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.camera.ready()
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        crate::museum()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let at = Self::layout(ctx);
        let mut mud = Mud::new(SEED);
        // a second and a half of the vents already going before the first frame
        for _ in 0..90 {
            mud.step(1.0 / 60.0);
        }
        mud.events.clear();
        Ok(Lokbatan {
            camera: Camera::new(&ctx.gpu, [ctx.width, ctx.height], ctx.ppp as f32),
            stand: Stand::new(ctx.ppp as f32),
            mud,
            sound: sound::Sound::default(),
            fingers: Vec::with_capacity(FINGERS),
            at,
            ppp: ctx.ppp,
            t: 0.0,
            steady: ctx.reduce_motion,
            laid: None,
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.at = Self::layout(ctx);
        self.ppp = ctx.ppp;
        self.stand = Stand::new(ctx.ppp as f32);
        self.camera
            .resize(&ctx.gpu, [ctx.width, ctx.height], ctx.ppp as f32);
        self.laid = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.steady = ctx.reduce_motion;
    }

    fn pointer(&mut self, _ctx: &mut Ctx, e: PointerEvent) {
        let k = self.ppp as f32;
        match e.phase {
            Phase::Down => {
                if self.fingers.len() >= FINGERS || self.fingers.iter().any(|f| f.id == e.id) {
                    return;
                }
                let vent = self.vent_at([e.x as f32 * k, e.y as f32 * k]);
                self.mud.hold(vent, true);
                self.fingers.push(Finger {
                    id: e.id,
                    vent,
                    down: [e.x, e.y],
                    down_t: e.t,
                    travelled: 0.0,
                });
            }
            Phase::Move => {
                if let Some(f) = self.fingers.iter_mut().find(|f| f.id == e.id) {
                    f.travelled = f.travelled.max((e.x - f.down[0]).hypot(e.y - f.down[1]));
                }
            }
            Phase::Up | Phase::Cancel => {
                let Some(i) = self.fingers.iter().position(|f| f.id == e.id) else {
                    return;
                };
                let f = self.fingers.swap_remove(i);
                let still_held = self.fingers.iter().any(|o| o.vent == f.vent);
                if still_held {
                    return;
                }
                let quick = e.t - f.down_t < TAP_S && f.travelled < TAP_PT;
                if quick && e.phase == Phase::Up {
                    self.mud.vents[f.vent].held = false;
                    self.mud.pop(f.vent);
                } else {
                    self.mud.hold(f.vent, false);
                }
            }
        }
    }

    fn update(&mut self, ctx: &mut Ctx, _t: f64, dt: f64) {
        let dt = dt.clamp(0.0, 0.1);
        self.t += dt;
        self.at = Self::layout(ctx);
        // a vent the eruption took from under a finger stays let go
        let erupting = self.mud.erupting();
        self.mud.step(dt as f32);
        if !erupting && self.mud.erupting() {
            self.fingers.retain(|f| f.vent != 0);
        }
        let mut events = std::mem::take(&mut self.mud.events);
        self.feel(ctx, &events);
        let flame = self.mud.eruption.as_ref().map_or(0.0, |e| e.flame());
        self.sound
            .tell(&mut events, self.mud.pressure(), flame, self.mud.surge);
        self.mud.events = events;
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let Some(d) = self.camera.due(&ctx.gpu, target, self.t) else {
            return;
        };
        // the animator moves the pieces every second exposure
        let lay = self.laid.is_none_or(|l| d / 2 != l / 2);
        if lay {
            let shake = self.mud.eruption.as_ref().map_or(0.0, |e| e.shake());
            let j = shake * 5.0 * ctx.ppp as f32;
            let f = (d / 2) as f32;
            let shot = Shot {
                mud: &self.mud,
                at: self.at,
                drawing: d,
                jolt: [(hash(f, 11.0) - 0.5) * j, (hash(f, 12.0) - 0.5) * j * 0.6],
            };
            shot.lay(&mut self.stand);
            self.camera.load(&ctx.gpu, &self.stand);
            self.laid = Some(d);
        }
        self.camera.expose(&ctx.gpu, target, d, self.steady);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let k = self.ppp;
        if k <= 0.0 {
            return Vec::new();
        }
        let pt = |q: [f32; 2]| [q[0] as f64 / k, q[1] as f64 / k];
        let at = &self.at;
        vec![
            ("cone".into(), pt(at.px(0.0, mud::CONE_H * 0.55, 0.0))),
            ("crater".into(), pt(at.vent(&self.mud, 0))),
            ("pool".into(), pt(at.vent(&self.mud, 2))),
            ("little cone".into(), pt(at.vent(&self.mud, 1))),
            (
                "pipe".into(),
                pt(section::pipe(
                    &Shot {
                        mud: &self.mud,
                        at: *at,
                        drawing: 0,
                        jolt: [0.0; 2],
                    },
                    0.4,
                )),
            ),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<Demo> {
        let a = self.anchors();
        let get = |n: &str| a.iter().find(|(k, _)| k == n).map(|(_, p)| *p);
        let (cone, pool) = (get("cone")?, get("pool")?);
        Some(Demo::new(
            "Mud volcanoes at Lökbatan. Hold the cone; tap the pool.",
            vec![Stroke::hold(0.4, 2.2, cone), Stroke::tap(3.3, pool)],
        ))
    }

    fn rules(&self) -> Option<Rules> {
        Some(Rules::lines(&[
            "Methane from oil beds far below comes up a pipe of cold mud.",
            "Thick mud traps the gas in a dome until it tears. Every few years Lökbatan erupts, and the gas can catch fire. The rules are above.",
            "Tap the pool to burst a bubble. Hold the cone to seal it; hold long and it erupts.",
        ]))
    }

    fn style(&self) -> Option<Style> {
        Some(Style {
            name: "the technical animation of Lökbatan",
            maker: "Azfilm",
            place: "Baku",
            year: 1933,
        })
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&mud::RULES, &self.mud.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        self.mud.set(i, on);
    }
}

impl Lokbatan {
    /// Whether vent `i` is a salse (for the check's plans and tests).
    pub fn is_pool(&self, i: usize) -> bool {
        self.mud.vents.get(i).is_some_and(|v| v.kind == Kind::Salse)
    }
}

toy_kit::ios_shell!(Lokbatan);

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Lökbatan and Oil Symphony",
            "Azfilm, Baku, 1933",
            "Cut paper on a stand brought from Moscow, shot in black and white for two oil documentaries.",
        ).at(49.87, 40.41)
        .see("Read about it at Azerbaijan.az", "https://azerbaijan.az/en/information/505"),
        Exhibit::sound(
            "The tar, kamancha and naghara",
            "Azerbaijani mugham, on a sound-on-film track of the 1930s",
            "Each bubble rings as its open cavity does. A tar answers on the nearest note of Shur.",
        ).at(49.87, 40.41)
        .see("Read about the tar at UNESCO", "https://ich.unesco.org/en/RL/craftsmanship-and-performance-art-of-the-tar-a-long-necked-string-musical-instrument-00671"),
        Exhibit::real(
            "Bubble ascent and rupture in mud volcanoes",
            "Rudolph, Manga, Hantz and others, Royal Society Open Science, 2024",
            "A bubble in thick mud swells into a dome, tears in many places at once and falls back as threads.",
        ).at(-122.26, 37.87)
        .see("Read the paper", "https://pmc.ncbi.nlm.nih.gov/articles/PMC11289644/"),
        Exhibit::place(
            "The mud volcanoes of Absheron and Gobustan",
            "Year round; Lökbatan erupts every few years",
            "Lökbatan is 15 km south-west of Baku. For walkways and a visitor centre, go to the Ghilinj volcanoes.",
        )
        .see("Plan a visit with Azerbaijan's tourism agency", "https://tourism.gov.az/en/news/president-lham-aliyev-attended-inauguration-of-mud-volcanoes-tourism-complex"),
    ]
}
