//! Q'eswachaka (a working title): the last Inca grass-rope bridge, over the Apurímac's gorge near Quehue,
//! Cusco, Peru, made new each June from q'oya grass by the four communities around it. A carrier with a
//! bundle crosses toward you; the bridge's six cables (`bridge.rs`) hang in the catenary their haul gives
//! them, dip under him and swing and roll in the gorge's gusts. Drag the anchor stones on the near bank to
//! haul the floor or the handrails in or pay them out: too slack and the span swings and rolls wide; too
//! tight and a cable parts. Hold anywhere else and he stops and crouches, both hands on the handrails, to
//! wait a gust out; let go and he walks on (`walker.rs`). A go is a crossing; each is a month on, so the
//! grass weakens until the bridge is new again, and each crossing made makes the next harder (`go.rs`).
//!
//! Modelled and shot as Walter Tournier made *Nuestro pequeño paraíso* in Lima in 1983: everything a piece
//! of plasticine (or cord, pebble, cotton wool, cellophane) on a set (`set.rs`, `figures.rs`), lit by the
//! stand's lamps and photographed a frame at a time on 35 mm (`clay.rs`, `camera.rs`), the figures moved
//! and re-touched between exposures, twelve a second. The sound is the print's optical track (`sound.rs`).

pub mod air;
pub mod bridge;
pub mod camera;
pub mod clay;
pub mod figures;
pub mod game;
pub mod go;
pub mod ground;
pub mod set;
pub mod sound;
pub mod walker;

use air::Puff;
use camera::{Camera, Print};
use clay::{Blob, Cam, Film, Light, Stand};
use game::Game;
use toy_kit::info::{Demo, Exhibit, Rules, Stroke, Style};
use toy_kit::switches::Switch;
use toy_kit::{Ctx, Phase, PointerEvent, Synth, Toy};

/// Q'eswachaka, over the Apurímac near Huinchiri, Quehue district (lon, lat; approximate).
pub const PLACE: (f64, f64) = (-71.385, -14.381);
/// Exposures a second: figures moved on twos under a 24-frame camera.
const DRAWINGS: f64 = 12.0;
/// How near an anchor stone a finger must come down to take hold of it (pt).
const GRAB_PT: f64 = 58.0;

const RULES: [&str; 3] = [
    "The handrails are tied to the floor",
    "Grass loses strength as it ages",
    "Gusts blow up the gorge",
];

/// A finger hauling a group of cables at the anchor stones.
struct Haul {
    id: u64,
    group: usize,
    which: usize,
    from: [f64; 2],
    slack0: f64,
}

pub struct Qeswachaka {
    g: Game,
    stand: Stand,
    camera: Camera,
    film: Film,
    cam: Cam,
    set: Vec<Blob>,
    set_dry: f32,
    blobs: Vec<Blob>,
    sound: sound::Sound,
    haul: Option<Haul>,
    held: Option<u64>,
    t: f64,
    size: [u32; 2],
    ppp: f64,
    still: bool,
    drawing: i64,
    drawn: Option<i64>,
    on: [bool; 3],
    hauled: f64,
    /// a finger has moved a stone
    touched: bool,
    /// the dust fingers have raised lately, and when a touch last missed the stones (the toy's clock)
    puffs: Vec<Puff>,
    missed: Option<f64>,
    /// the stone whose cable parted this go, and when (the toy's clock)
    burst: Option<(usize, f64)>,
    /// the clouds as hung, and how far the wind has drawn them along (m)
    clouds: Vec<Blob>,
    drift: f64,
}

/// The most puffs of dust kept at once.
const PUFFS: usize = 6;

/// Where the camera stands for this screen: on the near bank behind the anchors, a little upstream, looking
/// across the gorge and down to the river.
fn lens(size: [u32; 2]) -> Cam {
    let (w, h) = (size[0].max(1) as f64, size[1].max(1) as f64);
    // a long lens (on a phone held upright, 34 degrees across), so the carrier is a figure, not a speck
    let focal = if h >= w {
        (w * 0.5) / (17f64.to_radians()).tan()
    } else {
        (h * 0.5) / (28f64.to_radians()).tan()
    };
    // standing back from the anchor stones, at a man's height above the path, looking straight out along
    // the span: the carrier comes toward the lens, the span swings across the screen, and the stones are
    // under a thumb at the bottom
    let eye = [-6.0, 3.0, 0.1];
    let at = [16.0, -4.0, 0.0];
    Cam::look(eye, at, focal, [w, h], [w * 0.5, h * 0.46])
}

/// The key lamp on its stand above the set, up to the right of the camera, and where it is aimed: the
/// middle of the span, so the bridge and the stones are in its pool and the far hills fall dark.
const LAMP: [f64; 3] = [-8.0, 26.0, 20.0];
const AIM: [f64; 3] = [14.0, -3.0, 1.0];
/// A smaller lamp low on the left, aimed at the anchor stones, raking across them.
const LAMP2: [f64; 3] = [-14.0, 12.0, -10.0];
const AIM2: [f64; 3] = [-2.2, 0.2, 0.0];

impl Qeswachaka {
    /// Where the land at the back of the set meets the sky board on the film (px).
    fn horizon(&self) -> f64 {
        let x = 200.0;
        let y = set::ground(x - set::river_x(0.0), set::lip(0.0), 0.0);
        self.cam.px([x, y, 0.0]).0[1]
    }

    fn sheet_dry(&self) -> f32 {
        self.g.go.dry()
    }

    /// A point of the world on the screen (pt).
    fn pt(&self, p: [f64; 3]) -> [f64; 2] {
        let (q, _) = self.cam.px(p);
        [q[0] / self.ppp, q[1] / self.ppp]
    }

    /// An anchor stone's place on the screen (pt): 0 the floor's, 1 and 2 the handrails'.
    fn anchor_pt(&self, which: usize) -> [f64; 2] {
        let (p, r) = figures::stone(self.g.bridge.slack[usize::from(which > 0)], which);
        self.pt([p[0], p[1] + r * 0.3, p[2]])
    }

    /// The track a stone is dragged along on the screen: from where it sits paid right out to where it
    /// sits hauled right in (pt).
    fn track(&self, which: usize) -> ([f64; 2], [f64; 2]) {
        let (a, _) = figures::stone(bridge::SLACK_MAX, which);
        let (b, _) = figures::stone(bridge::SLACK_MIN, which);
        (self.pt(a), self.pt(b))
    }

    /// A drag's way along a stone's track toward hauling in (unit, pt), and the track's length (pt).
    fn haul_dir(&self, which: usize) -> ([f64; 2], f64) {
        let (a, b) = self.track(which);
        let d = [b[0] - a[0], b[1] - a[1]];
        let l = d[0].hypot(d[1]).max(1.0);
        ([d[0] / l, d[1] / l], l)
    }

    /// How much the stones rock to say they can be moved: a little every few seconds until a finger has
    /// moved one.
    fn beckon(&self) -> f64 {
        if self.touched || self.still {
            return 0.0;
        }
        let ph = self.t % 4.0;
        if (1.0..2.0).contains(&ph) {
            1.0
        } else {
            0.0
        }
    }

    fn walker_pt(&self) -> [f64; 2] {
        let f = self.g.walker.feet(&self.g.bridge);
        let (q, _) = self.cam.px([f[0], f[1] + 0.9, f[2]]);
        [q[0] / self.ppp, q[1] / self.ppp]
    }

    fn pose(&mut self, gpu: &toy_kit::Gpu) {
        let dry = self.sheet_dry();
        if (dry - self.set_dry).abs() > 1e-3 || self.set.is_empty() {
            self.set.clear();
            set::build(&mut self.set, dry);
            self.clouds.clear();
            set::clouds(&mut self.clouds, &mut set::Rng::new(0x00c1_00d5));
            let (mut v, mut i) = (Vec::new(), Vec::new());
            ground::mesh(dry, &mut v, &mut i);
            self.stand.set_ground(gpu, &v, &i);
            self.set_dry = dry;
        }
        self.blobs.clear();
        self.blobs.extend_from_slice(&self.set);
        let hand = figures::Hand {
            beckon: self.beckon(),
            missed: self.missed.map(|m| self.t - m),
            grip: self.haul.as_ref().map(|h| h.which),
            burst: self.burst.map(|(s, at)| (s, self.t - at)),
        };
        figures::bridge(
            &mut self.blobs,
            &self.g.bridge,
            self.g.go.month,
            self.drawing,
            &hand,
        );
        figures::walker(
            &mut self.blobs,
            &self.g.walker,
            &self.g.bridge,
            self.drawing,
        );
        if let Some(f) = self.g.fall.as_ref() {
            figures::fall(&mut self.blobs, f, self.g.go.load_kg);
        }
        figures::pile(&mut self.blobs, self.g.pile);
        if self.g.bridge.rules.wind {
            air::dust(&mut self.blobs, &self.g.go, self.g.go.t, self.drawing);
        }
        air::puffs(&mut self.blobs, &self.puffs, &self.cam, self.t);
        air::sun(&mut self.blobs, &self.cam, self.g.go.t);
        air::clouds(&mut self.blobs, &self.clouds, self.drift);
        figures::grass(
            &mut self.blobs,
            &self.g.go,
            self.g.go.t,
            dry,
            self.g.bridge.rules.wind,
        );
    }

    fn tell_sound(&self) {
        let e = &self.sound.0;
        e.wind.set(self.g.bridge.wind as f32);
        e.floor_kn.set((self.g.bridge.strain(0).0 / 1000.0) as f32);
        e.rail_kn.set((self.g.bridge.strain(1).0 / 1000.0) as f32);
        let mid = self.g.bridge.nodes[1][bridge::N / 2];
        let v = bridge::norm(bridge::sub(mid.p, mid.prev)) * 1800.0;
        e.motion.set(v.min(3.0) as f32);
        e.haul.set(self.hauled.min(1.0) as f32);
        let k = self.g.bridge.strain(0).1.max(self.g.bridge.strain(1).1);
        e.strain.set(figures::strained(k) as f32);
        let coming = if self.g.bridge.rules.wind {
            self.g.go.coming(self.g.go.t)
        } else {
            0.0
        };
        e.coming.set(coming as f32);
    }
}

impl Toy for Qeswachaka {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let stand = Stand::new(&ctx.gpu);
        let mut camera = Camera::new(&ctx.gpu);
        let film = Film::new(&ctx.gpu, size);
        camera.load(&ctx.gpu, &film);
        let sound = sound::Sound::default();
        sound.0.on.set(1.0);
        Ok(Qeswachaka {
            g: Game::new(),
            stand,
            camera,
            film,
            cam: lens(size),
            set: Vec::with_capacity(6000),
            set_dry: -1.0,
            blobs: Vec::with_capacity(clay::MAX_BLOBS),
            sound,
            haul: None,
            held: None,
            t: 0.0,
            size,
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
            drawing: 0,
            drawn: None,
            on: [true; 3],
            hauled: 0.0,
            touched: false,
            puffs: Vec::with_capacity(PUFFS),
            missed: None,
            burst: None,
            clouds: Vec::with_capacity(64),
            drift: 0.0,
        })
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        let a = self.stand.ready();
        let b = self.camera.ready();
        // the opening bridge settles under the carrier a slice at a time
        let c = self.g.settle(2);
        a && b && c
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.film = Film::new(&ctx.gpu, self.size);
        self.camera.load(&ctx.gpu, &self.film);
        self.cam = lens(self.size);
        // the set's lumps are sized by their distance from the lens
        self.set.clear();
        self.drawn = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let at = [e.x, e.y];
        match e.phase {
            Phase::Down => {
                if self.haul.is_some() {
                    return;
                }
                let near = |w: usize| {
                    let a = self.anchor_pt(w);
                    (a[0] - at[0]).hypot(a[1] - at[1])
                };
                let (which, d) =
                    (0..3)
                        .map(|w| (w, near(w)))
                        .fold((0, f64::MAX), |a, b| if b.1 < a.1 { b } else { a });
                if d < GRAB_PT {
                    let group = usize::from(which > 0);
                    self.haul = Some(Haul {
                        id: e.id,
                        group,
                        which,
                        from: at,
                        slack0: self.g.bridge.slack[group],
                    });
                    self.hauled = 1.0;
                    self.sound.0.grip.add(1.0);
                    ctx.haptic();
                } else {
                    // not there: a puff of dust where the finger came down, a pebble's knock, and the three
                    // stones hop to say which are to be dragged
                    let px = [at[0] * self.ppp, at[1] * self.ppp];
                    if self.puffs.len() >= PUFFS {
                        self.puffs.remove(0);
                    }
                    self.puffs
                        .push(Puff::at(&self.cam, px, self.ppp, 70.0, self.t));
                    self.missed = Some(self.t);
                    self.sound.0.tap.add(1.0);
                    if self.held.is_none() {
                        self.held = Some(e.id);
                        self.g.walker.held = true;
                    }
                }
            }
            Phase::Move => {
                if let Some(h) = self.haul.as_ref().filter(|h| h.id == e.id) {
                    // the stone follows the finger along its track
                    let (d, l) = self.haul_dir(h.which);
                    let pulled = (at[0] - h.from[0]) * d[0] + (at[1] - h.from[1]) * d[1];
                    let range = bridge::SLACK_MAX - bridge::SLACK_MIN;
                    let s =
                        (h.slack0 - pulled / l * range).clamp(bridge::SLACK_MIN, bridge::SLACK_MAX);
                    let g = h.group;
                    if (s - self.g.bridge.slack[g]).abs() > 1e-4 {
                        self.hauled = 1.0;
                        self.touched = true;
                    }
                    self.g.bridge.slack[g] = s;
                }
            }
            Phase::Up | Phase::Cancel => {
                if self.haul.as_ref().is_some_and(|h| h.id == e.id) {
                    self.haul = None;
                }
                if self.held == Some(e.id) {
                    self.held = None;
                    self.g.walker.held = false;
                }
            }
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.25)
        } else {
            0.0
        };
        self.t = t;
        self.hauled = (self.hauled - dt * 3.0).max(0.0);
        let h = self.g.step(dt);
        let e = &self.sound.0;
        if let Some(c) = h.parted {
            if self.burst.is_none() {
                self.burst = Some((figures::stone_of(c), t));
            }
        }
        // the clouds drawn along by the wind, faster as it builds
        self.drift += dt * (0.9 + 1.2 * (self.g.go.building(self.g.go.t) - 1.0));
        self.puffs.retain(|p| t - p.t0 < air::PUFF_S);
        if h.snapped {
            e.snap.add(1.0);
            ctx.feel(toy_kit::Haptic::Thud);
        }
        if h.dropped {
            e.drop.add(1.0);
        }
        if h.splash {
            e.splash.add(1.0);
        }
        if h.made {
            e.made.add(1.0);
        }
        if h.lost {
            e.lost.add(1.0);
        }
        if h.new_go {
            self.burst = None;
            // a finger held from the last go doesn't hold the next carrier
            self.g.walker.held = self.held.is_some();
        }
        if h.step > 0.0 {
            e.step.add(h.step as f32);
        }
        self.tell_sound();
        let rate = if self.still { DRAWINGS / 2.0 } else { DRAWINGS };
        self.drawing = (t * rate).floor() as i64;
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        if self.drawn != Some(self.drawing) {
            self.pose(&ctx.gpu);
            let light = Light {
                lamp: LAMP,
                aim: AIM,
                beam: 22f64.to_radians(),
                lamp2: LAMP2,
                aim2: AIM2,
                beam2: 11f64.to_radians(),
                warm: if self.g.go.afternoon { 1.0 } else { 0.4 },
                drawing: self.drawing as f64,
                ppp: self.ppp,
                dry: f64::from(self.g.go.dry()),
            };
            self.stand.expose(
                &ctx.gpu,
                &mut enc,
                &self.film,
                &self.cam,
                &light,
                &self.blobs,
            );
            self.drawn = Some(self.drawing);
        }
        let frame = (self.t * 24.0).floor();
        let mut r = set::Rng::new(frame as u64 ^ 0xF11C);
        let k = if self.still { 0.0 } else { 1.0 };
        let print = Print {
            weave: [
                (r.signed() * 0.7 * self.ppp * k) as f32,
                (r.signed() * 0.5 * self.ppp * k) as f32,
            ],
            flicker: (1.0 + 0.03 * r.signed() * k) as f32,
            frame: (frame % 10_000.0) as f32,
            toward_lamp: [0.75, -0.66],
            shadow_px_m: (self.cam.focal / 24.0) as f32,
            still: self.still,
            ppp: self.ppp as f32,
            dry: self.g.go.dry(),
            horizon: self.horizon() as f32,
        };
        self.camera
            .render(&ctx.gpu, &mut enc, target, [ctx.width, ctx.height], &print);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        Some(self.g.save())
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        self.g.restore(saved);
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let sky = [
            self.size[0] as f64 / self.ppp * 0.75,
            self.size[1] as f64 / self.ppp * 0.12,
        ];
        let along = |which: usize, k: f64| {
            let p = self.anchor_pt(which);
            let (d, l) = self.haul_dir(which);
            [p[0] + d[0] * l * k, p[1] + d[1] * l * k]
        };
        vec![
            ("floor".into(), along(0, 0.0)),
            ("rails".into(), along(2, 0.0)),
            ("floor-pulled".into(), along(0, 0.25)),
            ("rails-pulled".into(), along(2, 0.15)),
            ("floor-torn".into(), along(0, 0.6)),
            ("hold".into(), sky),
            ("walker".into(), self.walker_pt()),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<Demo> {
        let f = self.anchor_pt(0);
        let (d, l) = self.haul_dir(0);
        let to = [f[0] + d[0] * l * 0.12, f[1] + d[1] * l * 0.12];
        let sky = [
            self.size[0] as f64 / self.ppp * 0.72,
            self.size[1] as f64 / self.ppp * 0.14,
        ];
        Some(Demo::new(
            "Drag a roped stone back to tighten. Hold anywhere to make him wait.",
            vec![Stroke::drag(0.4, 1.0, f, to), Stroke::hold(2.0, 1.6, sky)],
        ))
    }

    fn rules(&self) -> Option<Rules> {
        Some(Rules::lines(&[
            "Bring the carrier to you over Q'eswachaka, a grass bridge.",
            "Slack, gusts throw him. Too tight, the grass parts.",
            "Drag a roped stone to tighten. Hold to make him wait.",
            "What if you switch one off? The rules are above.",
        ]))
    }

    fn style(&self) -> Option<Style> {
        Some(Style {
            name: "Nuestro pequeño paraíso",
            maker: "Walter Tournier",
            place: "Lima",
            year: 1983,
        })
    }

    fn museum(&self) -> Vec<Exhibit> {
        museum()
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&RULES, &self.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.on.get_mut(i) {
            *o = on;
        }
        self.g.bridge.rules = bridge::Rules {
            ties: self.on[0],
            ageing: self.on[1],
            wind: self.on[2],
        };
    }
}

/// The museum's labels (every link fetched first: SOURCES.md).
pub fn museum() -> Vec<Exhibit> {
    vec![
        Exhibit::look(
            "Nuestro pequeño paraíso",
            "Walter Tournier, Lima, 1983",
            "Plasticine over wire, shot a frame at a time on 35 mm, seen a month later at the lab.",
        ).at(-77.04, -12.05)
        .see(
            "Read his interview at Ibermedia",
            "https://www.programaibermedia.com/walter-tournier-constructor-de-fantasias/",
        ),
        Exhibit::sound(
            "The quena",
            "End-blown flute of the Andes, cane or wood",
            "Blown across a notch at its top end. Here it plays a short phrase when a crossing ends.",
        ).here()
        .see("Read about it", "https://en.wikipedia.org/wiki/Quena"),
        Exhibit::real(
            "A grass cable's pull",
            "John Ochsendorf's tests, MIT",
            "One cable held about 4,000 lb of pull. Grass rope out in the weather lasts a couple of years.",
        ).at(-71.09, 42.36)
        .see(
            "Read about it in Slate",
            "https://www.slate.com/articles/life/world_of_wonders/2011/02/the_last_incan_grass_bridge.single.html",
        ),
        Exhibit::place(
            "Q'eswachaka",
            "Apurímac gorge, Quehue, Cusco, Peru",
            "Rebuilt each June by Chaupibanda, Choccayhua, Huinchiri and Collana Quehue, on old stone bases.",
        )
        .see(
            "Read UNESCO's page",
            "https://ich.unesco.org/en/RL/knowledge-practices-and-rituals-related-to-the-annual-renewal-of-the-qeswachaka-bridge-00594",
        ),
    ]
}

toy_kit::ios_shell!(Qeswachaka);
