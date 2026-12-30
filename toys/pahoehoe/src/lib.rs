//! Pāhoehoe (a working title): lava at Kalapana, on Kīlauea's south coast, advancing by toes toward the sea
//! (`flow.rs`): a glowing bud pushes out through the crust, its skin chills from yellow to black in a minute
//! and a half (eight times faster here),
//! pressure builds and a new toe breaks out, and where the lava reaches the sea it boils into steam and
//! shatters to black sand (`coast.rs`). A finger cracks the crust and a toe breaks out of the crack; a drag
//! drips water that skins the lava over.
//!
//! Drawn on batiked film, as Harry Smith made his Nos. 2 and 3 (1940s): every frame a set of stencils laid
//! on clear film (`stencil.rs`), sprayed with dyes round them and through them (`batik.rs`, `batik.wgsl`),
//! 24 frames a second, each laid and sprayed anew by hand. Its sound is a 78 of the time (`sound.rs`).

pub mod batik;
pub mod coast;
pub mod flow;
pub mod lobe;
pub mod sound;
pub mod stencil;

use batik::Batik;
use flow::{Event, Flow, CLOCK, CRUST, RULES};
use sound::{Hit, Sound};
use stencil::{hash, Stencil};
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// Where it is: Kalapana, Puna, on Kīlauea's south coast, Hawaiʻi (lon, lat).
pub const PLACE: (f64, f64) = (-154.98, 19.355);

/// Frames of film a second: Smith's films ran at sound speed, every frame painted.
const FPS: f64 = 24.0;
/// With Reduce Motion, a frame is held this many times as long.
const CALM_HOLD: f64 = 4.0;
/// The opening is run ahead this long (the toy's seconds), so it opens mid-advance.
const AHEAD: f32 = 44.0;
/// A slice of the run-ahead (`warm`).
const SLICE: f32 = 2.0;
const STEP: f32 = 1.0 / 30.0;
/// A finger moves this far before it is a drag (points), and pours a drop every so far along it.
const SLOP: f32 = 9.0;
const DROP_EVERY: f32 = 9.0;
/// A finger held still this long starts to pour.
const HOLD_S: f64 = 0.4;

struct Finger {
    id: u64,
    down: [f32; 2],
    at: [f32; 2],
    since: f64,
    dragging: bool,
    last_drop: [f32; 2],
    poured: f64,
}

pub struct Pahoehoe {
    flow: Flow,
    stencil: Stencil,
    batik: Batik,
    sound: Sound,
    fingers: Vec<Finger>,
    size_pt: [f64; 2],
    size_px: [u32; 2],
    ppp: f32,
    t: f64,
    drawn: Option<i64>,
    ahead: f32,
    calm: bool,
    seed: u32,
}

/// The flow as it opens, before the run-ahead: lava coming down from upslope (the top of the screen) in
/// several lobes, one of them already well down toward the sea.
fn opening(w: f32, h: f32, seed: u32) -> Flow {
    let mut f = Flow::new(w, h, seed);
    // the inflated sheet upslope, cold, its lobes every way but mostly downhill
    let n = (w * h * 0.14 / 500.0) as u32;
    for i in 0..n {
        let x = hash(seed, i * 4) * w;
        let y = hash(seed, i * 4 + 1) * h * 0.15 - 10.0;
        let a = 1.57 + (hash(seed, i * 4 + 2) - 0.5) * 2.6;
        let r = 9.0 + 10.0 * hash(seed, i * 4 + 3);
        let l = r * 1.4;
        let age = 60.0 + 60.0 * hash(seed, i * 4 + 9);
        f.old_lobe([x, y], [x + a.cos() * l, y + a.sin() * l], r, age);
    }
    let lobes = 7;
    for i in 0..lobes {
        let x = w * (0.06 + 0.88 * (i as f32 + 0.5) / lobes as f32);
        f.bud([x, h * 0.12], [0.0, 1.0], 0.9, false);
    }
    f.bud([w * 0.62, h * 0.6], [0.1, 1.0], 1.0, false);
    // and one arm already at the water
    let shore = f.coast.shore_at(w * 0.7);
    f.bud([w * 0.7, shore - 40.0], [-0.1, 1.0], 1.0, false);
    f.events.clear();
    f
}

impl Pahoehoe {
    fn pt(&self, e: &PointerEvent) -> [f32; 2] {
        [e.x as f32, e.y as f32]
    }

    fn rebuild(&mut self, ctx: &Ctx) {
        let (w, h) = (self.size_pt[0] as f32, self.size_pt[1] as f32);
        let on = self.flow.on;
        self.flow = opening(w, h, self.seed);
        self.flow.on = on;
        self.stencil
            .resize(&ctx.gpu, self.size_px, self.ppp, self.seed);
        self.batik.rebind();
        self.drawn = None;
        self.ahead = 0.0;
    }

    fn run_ahead(&mut self, seconds: f32) {
        let n = (seconds / STEP).ceil() as usize;
        for _ in 0..n {
            self.flow.step(STEP);
        }
        self.flow.events.clear();
        self.ahead += seconds;
    }

    /// The lava's events, to the sound and the hand.
    fn listen(&mut self, ctx: &mut Ctx) {
        for e in std::mem::take(&mut self.flow.events) {
            match e {
                // the bigger breakouts are struck; the small ones bud quietly
                Event::Breakout { size, touch, .. } => {
                    if touch || size > 0.55 {
                        self.sound.hit(Hit::Drum {
                            size,
                            amp: if touch { 1.0 } else { 0.5 + 0.3 * size },
                            now: touch,
                        })
                    }
                }
                Event::Crack { dry, .. } => {
                    if dry {
                        self.sound.hit(Hit::Rim { amp: 0.8 });
                    }
                }
                Event::Sizzle { heat, .. } => self.sound.hit(Hit::Sizzle {
                    amp: 0.25 + 0.75 * heat,
                }),
                Event::Collapse { .. } => {
                    self.sound.hit(Hit::Slump);
                    ctx.feel(toy_kit::Haptic::Thud);
                }
            }
        }
        let t = self.flow.t;
        let crust = self.flow.on[CRUST];
        let chilling: f32 = self
            .flow
            .toes
            .iter()
            .map(|toe| {
                let temp = flow::temperature(toe.ages(t, crust)[0] * CLOCK);
                if crust && (640.0..960.0).contains(&temp) {
                    1.0
                } else {
                    0.0
                }
            })
            .sum();
        let steam = self.flow.coast.steam.iter().filter(|p| p.age < 1.2).count() as f32;
        self.sound.levels(chilling, steam * 0.5);
    }

    fn pour(&mut self, p: [f32; 2]) {
        self.flow.drip(p);
    }
}

impl Toy for Pahoehoe {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size_pt = ctx.points();
        let size_px = [ctx.width.max(1), ctx.height.max(1)];
        let ppp = ctx.ppp as f32;
        let seed = 0x0B1A_C0A5;
        let flow = opening(size_pt[0] as f32, size_pt[1] as f32, seed);
        Ok(Pahoehoe {
            flow,
            stencil: Stencil::new(&ctx.gpu, size_px, ppp, seed),
            batik: Batik::new(&ctx.gpu),
            sound: Sound::default(),
            fingers: Vec::new(),
            size_pt,
            size_px,
            ppp,
            t: 0.0,
            drawn: None,
            ahead: 0.0,
            calm: ctx.reduce_motion,
            seed,
        })
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        if self.ahead < AHEAD {
            self.run_ahead(SLICE.min(AHEAD - self.ahead));
        }
        self.ahead >= AHEAD
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        let size_px = [ctx.width.max(1), ctx.height.max(1)];
        if size_px == self.size_px && (ctx.ppp as f32 - self.ppp).abs() < 1e-3 {
            return;
        }
        self.size_pt = ctx.points();
        self.size_px = size_px;
        self.ppp = ctx.ppp as f32;
        self.fingers.clear();
        self.rebuild(ctx);
        // a new screen opens mid-advance too (a few slices; resizes are rare)
        while !self.warm(ctx) {}
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.calm = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let p = self.pt(&e);
        if !(p[0].is_finite() && p[1].is_finite()) {
            return;
        }
        match e.phase {
            Phase::Down => {
                self.fingers.retain(|f| f.id != e.id);
                if self.fingers.len() >= 10 {
                    self.fingers.remove(0);
                }
                self.fingers.push(Finger {
                    id: e.id,
                    down: p,
                    at: p,
                    since: self.t,
                    dragging: false,
                    last_drop: p,
                    poured: self.t,
                });
                // the finger cracks the crust at once
                self.flow.crack(p);
                ctx.haptic();
                self.listen(ctx);
            }
            Phase::Move => {
                let mut drops = Vec::new();
                if let Some(f) = self.fingers.iter_mut().find(|f| f.id == e.id) {
                    f.at = p;
                    let d = ((p[0] - f.down[0]).powi(2) + (p[1] - f.down[1]).powi(2)).sqrt();
                    if d > SLOP {
                        f.dragging = true;
                    }
                    if f.dragging {
                        let step = ((p[0] - f.last_drop[0]).powi(2)
                            + (p[1] - f.last_drop[1]).powi(2))
                        .sqrt();
                        let n = (step / DROP_EVERY).floor().min(12.0) as usize;
                        for k in 1..=n {
                            let u = k as f32 / n as f32;
                            drops.push([
                                f.last_drop[0] + (p[0] - f.last_drop[0]) * u,
                                f.last_drop[1] + (p[1] - f.last_drop[1]) * u,
                            ]);
                        }
                        if n > 0 {
                            f.last_drop = p;
                        }
                    }
                }
                for q in drops {
                    self.pour(q);
                }
            }
            _ => self.fingers.retain(|f| f.id != e.id),
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        // a finger held still pours a slow stream of drops
        let mut held = Vec::new();
        for f in self.fingers.iter_mut() {
            if !f.dragging && t - f.since > HOLD_S && t - f.poured > 0.12 {
                f.poured = t;
                held.push(f.at);
            }
        }
        for (k, p) in held.into_iter().enumerate() {
            let j = hash(k as u32, (t * 60.0) as u32) - 0.5;
            self.pour([p[0] + j * 6.0, p[1] + j * 4.0]);
        }
        let mut left = (dt as f32).clamp(0.0, 0.25);
        while left > 1e-6 {
            let s = left.min(STEP);
            self.flow.step(s);
            left -= s;
        }
        self.listen(ctx);
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let fps = if self.calm { FPS / CALM_HOLD } else { FPS };
        let frame = (self.t * fps).floor() as i64;
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        if self.drawn != Some(frame) {
            self.drawn = Some(frame);
            let f = frame.rem_euclid(1 << 20) as u32;
            let crust = self.flow.on[CRUST];
            self.stencil
                .bake(&ctx.gpu, &mut enc, &mut self.flow.bake, self.flow.t, crust);
            let amp = if self.calm { 0.4 } else { 1.4 };
            self.stencil.lay(&ctx.gpu, &mut enc, &self.flow, f, amp);
            // the gate weaves a little, the lamp flickers a little
            let k = self.ppp / 3.0;
            let weave = if self.calm { 0.0 } else { 1.0 };
            let off = [
                (hash(f, 11) - 0.5) * 1.6 * k * weave,
                (hash(f, 12) - 0.5) * 2.0 * k * weave,
            ];
            let flicker = 1.0 + (hash(f, 13) - 0.5) * 0.035 * weave;
            self.batik
                .set(&ctx.gpu, self.size_px, f, self.ppp, off, flicker, self.calm);
        }
        self.batik.project(
            &ctx.gpu,
            &mut enc,
            self.stencil.view(),
            self.stencil.steam_view(),
            target,
        );
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        let on: Vec<&str> = self
            .flow
            .on
            .iter()
            .map(|b| if *b { "1" } else { "0" })
            .collect();
        Some(on.join(","))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        for (i, s) in saved.split(',').take(self.flow.on.len()).enumerate() {
            match s.trim() {
                "1" => self.flow.on[i] = true,
                "0" => self.flow.on[i] = false,
                _ => {}
            }
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let s = self.size_pt;
        let mut v = vec![
            ("sea".into(), [s[0] * 0.5, s[1] * 0.95]),
            ("left".into(), [s[0] * 0.2, s[1] * 0.5]),
            ("right".into(), [s[0] * 0.8, s[1] * 0.5]),
        ];
        // the front: the youngest toe still on land, and the crust just behind it
        if let Some(toe) = self
            .flow
            .toes
            .iter()
            .filter(|t| !t.in_sea)
            .max_by(|a, b| a.born.total_cmp(&b.born))
        {
            v.push(("front".into(), [toe.tip[0] as f64, toe.tip[1] as f64]));
            // cold crust near the front, for a tap to break
            let c = self.flow.cold_near(toe.tip).unwrap_or(toe.root);
            v.push(("crust".into(), [c[0] as f64, c[1] as f64]));
        }
        // the biggest glowing toe on land, end to end, for water to be dragged along
        if let Some(toe) = self
            .flow
            .toes
            .iter()
            .filter(|t| !t.in_sea && t.growing())
            .max_by(|a, b| a.r.total_cmp(&b.r))
        {
            let (a, b, d, r) = (toe.root, toe.tip, toe.dir, toe.r);
            v.push((
                "glow_from".into(),
                [(a[0] - d[0] * r) as f64, (a[1] - d[1] * r) as f64],
            ));
            v.push((
                "glow_to".into(),
                [(b[0] + d[0] * r) as f64, (b[1] + d[1] * r) as f64],
            ));
        }
        v
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let s = self.size_pt;
        let front = self
            .flow
            .toes
            .iter()
            .filter(|t| !t.in_sea && t.tip[1] < s[1] as f32 * 0.7)
            .max_by(|a, b| a.born.total_cmp(&b.born))
            .map(|t| [t.root[0] as f64, t.root[1] as f64])
            .unwrap_or([s[0] * 0.5, s[1] * 0.45]);
        Some(info::Demo::new(
            "Lava creeping seaward. Tap the crust, drag for water.",
            vec![
                info::Stroke::tap(0.4, front),
                info::Stroke::drag(
                    1.8,
                    1.2,
                    [s[0] * 0.25, s[1] * 0.5],
                    [s[0] * 0.75, s[1] * 0.56],
                ),
            ],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "the batiked films, Nos. 2 and 3",
            maker: "Harry Smith",
            place: "San Francisco Bay Area",
            year: 1947,
        })
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        crate::museum()
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Pāhoehoe lava moves in toes. A glowing bud pushes out and its skin chills from yellow to black: about 90 s on a real toe, eight times faster here.",
            "Lava still coming in builds pressure until the crust breaks and a new toe buds. At the sea it bursts into steam and black sand.",
            "The rules are above. Tap to crack the crust. Drag to drip water on it.",
        ]))
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&RULES, &self.flow.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(r) = self.flow.on.get_mut(i) {
            *r = on;
        }
    }
}

toy_kit::ios_shell!(Pahoehoe);

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Early Abstractions",
            "Harry Smith, 16mm film, 1937 to 1947",
            "Nos. 2 and 3 were batiked on the film: dots masked the strip, colour was sprayed over, Vaseline sealed it, the dots came off.",
        ).at(-122.42, 37.77)
        .see("See it at the Walker Art Center", "https://www.walkerart.org/collections/artwork/early-abstractions/"),
        Exhibit::sound(
            "Manteca",
            "Dizzy Gillespie's big band with Chano Pozo, New York, 1947",
            "Pozo brought the Cuban conga drum into bebop. The tune premiered at Carnegie Hall; it was recorded that December.",
        ).at(-73.99, 40.73)
        .see("Read about it at Carnegie Hall", "https://timeline.carnegiehall.org/stories/caribbean-and-latin-connections-in-jazz"),
        Exhibit::real(
            "Pāhoehoe toes",
            "U.S. Geological Survey, Kīlauea's coastal plain, July 2016",
            "Molten toes break out of the flow's leading edge, shiny and silvery over the old lava.",
        ).here()
        .see("See the photograph at the USGS", "https://www.usgs.gov/media/images/kilaueas-puu-oo-lava-flow-advances-toward-ocean-0"),
        Exhibit::place(
            "Hawaiʻi Volcanoes National Park",
            "Open day and night, all year; $30 a car",
            "Both pāhoehoe and ʻaʻā flows are in the park. Kīlauea now erupts inside Halemaʻumaʻu crater, seen from the rim.",
        )
        .see("Plan a visit at the National Park Service", "https://www.nps.gov/havo/learn/nature/lava.htm"),
    ]
}
