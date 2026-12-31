//! Water Bears (a working title): tardigrades in the film of water on a pavement moss in Sapporo, the moss
//! the strain YOKOZUNA-1's ancestors were collected from (Horikawa et al. 2008), under a microscope. They
//! lumber over the leaves on eight clawed legs and suck out the moss's cells (`bear.rs`); rotifers whirl
//! their wheels and nematodes thrash beside them, and a carnivorous water bear swallows rotifers whole
//! (`crowd.rs`, `life.rs`). As the film dries (a finger is the sun: `water.rs`) the leaves fold and twist
//! (`moss.rs`) and every animal curls up dry, the bears into tuns; a drop of water wakes them. painting-company
//! row 359's family (toy batch four).
//!
//! Drawn as Len Lye drew *Tusalava* (London, 1929): each drawing made anew in ink on paper, mark by mark,
//! sixteen a second (`ink.rs`, `draw_moss.rs`, `draw_life.rs`), photographed one frame at a time by a camera
//! cranked by hand (`camera.rs`, `camera.wgsl`). The sound is the one piano Ellitt's two-piano score got at
//! its showing, driven by every step and meal (`piano.rs`, `sound.rs`).

pub mod bear;
pub mod camera;
pub mod crowd;
pub mod draw_life;
pub mod draw_moss;
pub mod event;
pub mod ink;
pub mod life;
pub mod moss;
pub mod piano;
pub mod sound;
pub mod water;

#[cfg(test)]
mod clock_tests;
pub mod world;

use bear::State;
use camera::{Camera, DRAWINGS_HZ};
use crowd::ROT_LEN;
use event::Event;
use ink::Pen;
use life::{Life, RULES};
use moss::Moss;
use piano::Strike;
use sound::Sound;
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};
use water::Water;
use world::{dir, dist, h, mix, smooth, Rng, VIEW_UM};

/// Where it is: the moss on the concrete pavement in Sapporo, Japan, that Horikawa et al. (2008) collected
/// *Ramazzottius varieornatus* from in 2004, at 43°03'48"N, 141°22'24"E (lon, lat).
pub const PLACE: (f64, f64) = (141.3733, 43.0633);

/// A finger: where (µm), when it went down, how far it has moved (points), whether it touched an animal or
/// has become the sun.
struct Finger {
    id: u64,
    at: [f32; 2],
    down: f64,
    moved: f32,
    nudged: bool,
    sun: bool,
}

/// Seeds: the moss's leaves and the animals.
const SEED: u32 = 0x7A4D_1C0B;

pub struct WaterBears {
    water: Water,
    moss: Moss,
    life: Life,
    camera: Option<Camera>,
    sound: Sound,
    ev: Vec<Event>,
    strikes: Vec<Strike>,
    cover: Vec<([f32; 2], f32)>,
    fingers: Vec<Finger>,
    rain: Vec<(f64, [f32; 2], f32)>,
    rng: Rng,
    /// points a micrometre, and the field in micrometres and points
    k: f32,
    size: [f32; 2],
    size_pt: [f64; 2],
    t: f64,
    /// the shell's time at the first update: the toy's own clock starts there, at 0, on any shell
    origin: Option<f64>,
    still: bool,
    salt: u32,
}

/// Points a micrometre on a screen of `size` points: its shorter side is `VIEW_UM`.
fn scale(size: [f64; 2]) -> f32 {
    (size[0].min(size[1]) as f32 / VIEW_UM).max(1e-4)
}

impl WaterBears {
    fn world(size_pt: [f64; 2]) -> (f32, [f32; 2], Water, Moss, Life) {
        let k = scale(size_pt);
        let size = [size_pt[0] as f32 / k, size_pt[1] as f32 / k];
        let water = Water::new(size[0], size[1]);
        let mut moss = Moss::new(size[0], size[1], SEED);
        let mut life = Life::new(size, &mut moss, &water, SEED ^ 0xBEA2);
        // a moment's life before we look, so the opening is already under way
        let mut ev = Vec::new();
        let mut water = water;
        for _ in 0..20 {
            water.step(1.0 / 30.0, &[]);
            moss.step(&water, 1.0 / 30.0);
            life.step(1.0 / 30.0, &water, &mut moss, &mut ev, size);
        }
        (k, size, water, moss, life)
    }

    fn um(&self, x: f64, y: f64) -> [f32; 2] {
        [x as f32 / self.k, y as f32 / self.k]
    }

    fn pt(&self, p: [f32; 2]) -> [f64; 2] {
        [(p[0] * self.k) as f64, (p[1] * self.k) as f64]
    }

    /// A drop lands at `p` (µm), `size` 0..1.
    fn drop(&mut self, p: [f32; 2], size: f32) {
        self.water.drop(p, 200.0 + 140.0 * size);
        self.ev.push(Event::Drop {
            x: (p[0] / self.size[0]).clamp(0.0, 1.0),
            size,
        });
    }

    fn step(&mut self, dt: f32) {
        let now = self.t;
        let mut due = Vec::new();
        self.rain.retain(|r| {
            if r.0 <= now {
                due.push((r.1, r.2));
                false
            } else {
                true
            }
        });
        for (p, s) in due {
            self.drop(p, s);
        }
        let suns: Vec<[f32; 2]> = self
            .fingers
            .iter()
            .filter(|f| f.sun)
            .map(|f| f.at)
            .collect();
        self.water.step(dt, &suns);
        self.moss.step(&self.water, dt);
        self.life
            .step(dt, &self.water, &mut self.moss, &mut self.ev, self.size);
    }

    /// What each body covers, so the moss's marks under it are left out.
    fn covers(&mut self) {
        self.cover.clear();
        for b in &self.life.bears {
            let l = b.len();
            let w = l * 0.42 * (1.0 + 0.3 * b.tun + 0.4 * b.dead);
            let span = 0.32 * l * (1.0 - 0.45 * b.tun);
            for x in [-span, 0.0, span] {
                self.cover
                    .push((world::at(b.p, dir(b.head), x, 0.0), w * 0.55));
            }
        }
        for r in &self.life.rotifers {
            for u in [0.25, 0.55, 0.85] {
                self.cover.push((r.body(u), ROT_LEN * 0.11));
            }
        }
        for e in &self.life.eggs {
            self.cover.push((e.p, 42.0));
        }
    }

    /// Makes drawing `d`: a fresh sheet, every mark drawn again, and its frame's photography.
    fn make_drawing(&mut self, ctx: &Ctx, d: i64) {
        self.covers();
        let Some(cam) = self.camera.as_mut() else {
            return;
        };
        let ppp = ctx.ppp as f32;
        let n = if self.still {
            0
        } else {
            d.rem_euclid(1 << 30) as u32
        };
        let r = |i: u32| h(mix(n, 0xF11_0000 + i));
        let shift = if self.still {
            [0.0, 0.0]
        } else {
            [(r(1) - 0.5) * 0.9 * ppp, (r(2) - 0.5) * 0.9 * ppp]
        };
        let mut pen = Pen {
            p: &mut cam.painter,
            d: n,
            k: self.k * ppp,
            ppp,
            shift,
            size: [ctx.width as f32, ctx.height as f32],
            hand: 1.0,
        };
        // the water first: the leaves and the animals lie over its marks
        draw_moss::water(&mut pen, &self.water, &self.moss, &self.cover);
        draw_moss::moss(&mut pen, &self.moss, &self.cover);
        for c in &self.life.cuticles {
            draw_life::cuticle(&mut pen, c);
        }
        for e in &self.life.eggs {
            draw_life::egg(&mut pen, e, e.age / e.hatch);
        }
        for w in &self.life.worms {
            draw_life::worm(&mut pen, w);
        }
        for ro in &self.life.rotifers {
            draw_life::rotifer(&mut pen, ro);
        }
        for b in &self.life.bears {
            draw_life::bear(&mut pen, b);
        }
        // the crank, turned by hand: no two frames exposed alike, now and then one well off
        let off = if r(3) < 0.08 { (r(4) - 0.5) * 0.5 } else { 0.0 };
        cam.frame = camera::Frame {
            exposure: if self.still {
                1.0
            } else {
                1.0 + (r(5) - 0.5) * 0.16 + off
            },
            weave: if self.still {
                [0.0, 0.0]
            } else {
                [(r(6) - 0.5) * 1.0 * ppp, (r(7) - 0.5) * 1.8 * ppp]
            },
            seed: (n % 997) as f32,
            fog: 0.012 + 0.012 * r(8),
            dust: if self.still {
                0.0
            } else {
                0.025 + if r(9) < 0.1 { 0.12 } else { 0.0 }
            },
        };
        cam.shoot(&ctx.gpu);
    }
}

impl Toy for WaterBears {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size_pt = ctx.points();
        let (k, size, water, moss, life) = WaterBears::world(size_pt);
        Ok(WaterBears {
            water,
            moss,
            life,
            camera: Some(Camera::new(&ctx.gpu, [ctx.width.max(1), ctx.height.max(1)])),
            sound: Sound::default(),
            ev: Vec::with_capacity(256),
            strikes: Vec::with_capacity(512),
            cover: Vec::with_capacity(64),
            fingers: Vec::new(),
            rain: Vec::new(),
            rng: Rng::new(SEED ^ 0x5EED),
            k,
            size,
            size_pt,
            t: 0.0,
            origin: None,
            still: ctx.reduce_motion,
            salt: 0,
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        let size_pt = ctx.points();
        let k = scale(size_pt);
        let size = [size_pt[0] as f32 / k, size_pt[1] as f32 / k];
        if (size[0] - self.size[0]).abs() > 30.0 || (size[1] - self.size[1]).abs() > 30.0 {
            let (tuns, holds, eat) = (self.life.tuns, self.water.holds, self.life.eat);
            let (k, size, water, moss, life) = WaterBears::world(size_pt);
            (self.k, self.size, self.water, self.moss, self.life) = (k, size, water, moss, life);
            self.life.tuns = tuns;
            self.water.holds = holds;
            self.life.eat = eat;
            self.fingers.clear();
        }
        // a small change keeps the world (its grids have a margin) but not the old size: the scale and the field
        // must agree, or touches and the edges land off
        self.size = size;
        self.size_pt = size_pt;
        self.k = k;
        self.camera = None;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        if !(e.x.is_finite() && e.y.is_finite()) {
            return;
        }
        let p = self.um(e.x, e.y);
        match e.phase {
            Phase::Down => {
                self.fingers.retain(|f| f.id != e.id);
                let reach = 10.0 / self.k;
                let nudged = self.life.nudge(
                    p,
                    reach,
                    &self.water,
                    &mut self.moss,
                    &mut self.ev,
                    self.size,
                );
                // a tap on a tun is a drop on it (it rolls, and the water wakes it), not a nudge
                let on_tun = self.life.bears.iter().any(|b| {
                    matches!(b.state, State::Tun | State::Curl)
                        && dist(b.p, p) < b.len() * 0.4 + reach
                });
                let nudged = nudged && !on_tun;
                if nudged {
                    ctx.haptic();
                }
                if self.fingers.len() < 10 {
                    self.fingers.push(Finger {
                        id: e.id,
                        at: p,
                        down: self.t,
                        moved: 0.0,
                        nudged,
                        sun: false,
                    });
                }
            }
            Phase::Move => {
                let k = self.k;
                if let Some(f) = self.fingers.iter_mut().find(|f| f.id == e.id) {
                    f.moved += dist(f.at, p) * k;
                    f.at = p;
                    // a drag that began on a bear is still the sun once it has gone on past it
                    if f.moved > 12.0 && (!f.nudged || f.moved > 40.0) {
                        f.sun = true;
                    }
                }
            }
            Phase::Up | Phase::Cancel => {
                if let Some(i) = self.fingers.iter().position(|f| f.id == e.id) {
                    let f = self.fingers.remove(i);
                    let quick = self.t - f.down < 0.45;
                    if e.phase == Phase::Up && !f.nudged && !f.sun && quick {
                        self.drop(p, 1.0);
                        ctx.haptic();
                    }
                }
            }
        }
    }

    fn shaken(&mut self, ctx: &mut Ctx) {
        // rain: drops all over the field for a couple of seconds
        for _ in 0..18 {
            let p = [
                self.rng.range(0.05, 0.95) * self.size[0],
                self.rng.range(0.03, 0.97) * self.size[1],
            ];
            let at = self.t + self.rng.range(0.0, 2.4) as f64;
            if self.rain.len() < 80 {
                self.rain.push((at, p, self.rng.range(0.05, 0.4)));
            }
        }
        ctx.haptic();
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, dt: f64) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.25)
        } else {
            0.0
        };
        if t.is_finite() {
            self.t = t - *self.origin.get_or_insert(t);
        }
        // a held finger is the sun too
        let now = self.t;
        for f in &mut self.fingers {
            if !f.nudged && now - f.down > 0.35 {
                f.sun = true;
            }
        }
        let n = (dt / (1.0 / 30.0)).ceil().clamp(1.0, 8.0) as usize;
        for _ in 0..n {
            self.step((dt / n as f64) as f32);
        }
        self.strikes.clear();
        for e in self.ev.drain(..) {
            self.salt = self.salt.wrapping_add(1);
            sound::score(&e, &mut self.strikes, mix(self.salt, 77));
        }
        let pedal = smooth(0.35, 0.85, self.water.mean());
        self.sound.send(&self.strikes, pedal);
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        if self.camera.as_ref().is_none_or(|c| c.size != size) {
            self.camera = Some(Camera::new(&ctx.gpu, size));
        }
        let d = (self.t * DRAWINGS_HZ).floor() as i64;
        if self.camera.as_ref().is_some_and(|c| c.drawn != Some(d)) {
            self.make_drawing(ctx, d);
            if let Some(c) = self.camera.as_mut() {
                c.drawn = Some(d);
            }
        }
        if let Some(c) = self.camera.as_mut() {
            c.project(
                &ctx.gpu,
                target,
                size,
                ctx.ppp as f32,
                self.still,
                self.t as f32,
            );
        }
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let s = self.size_pt;
        let mut v = vec![
            ("middle".into(), [s[0] * 0.5, s[1] * 0.5]),
            ("top".into(), [s[0] * 0.5, s[1] * 0.2]),
            ("bottom".into(), [s[0] * 0.5, s[1] * 0.8]),
        ];
        let bears = &self.life.bears;
        if let Some(b) = bears
            .iter()
            .find(|b| b.state == State::Feed)
            .or(bears.first())
        {
            v.push(("bear".into(), self.pt(b.p)));
        }
        if let Some(b) = bears.iter().find(|b| b.state == State::Tun) {
            v.push(("tun".into(), self.pt(b.p)));
        }
        if let Some(b) = bears
            .iter()
            .find(|b| b.state.active() && b.kind == bear::Kind::Ram)
        {
            v.push(("walker".into(), self.pt(b.p)));
        }
        if let Some(r) = self.life.rotifers.first() {
            v.push(("rotifer".into(), self.pt(r.body(0.5))));
        }
        v
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let s = self.size_pt;
        Some(info::Demo::new(
            "Water bears in moss. Drag to dry it; tap to water it.",
            vec![
                info::Stroke::drag(
                    0.4,
                    1.4,
                    [s[0] * 0.15, s[1] * 0.5],
                    [s[0] * 0.85, s[1] * 0.52],
                ),
                info::Stroke::tap(4.0, [s[0] * 0.5, s[1] * 0.51]),
            ],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Tusalava",
            maker: "Len Lye",
            place: "London",
            year: 1929,
        })
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        crate::museum()
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "On a Sapporo pavement, water bears walk the film of water on moss and suck out its cells.",
            "When the moss dries they curl into tuns, ringed barrels that can wait years. Water wakes them. The rules are above.",
            "Drag to dry the moss, tap to drop water, touch a bear to nudge it. Shake for rain.",
        ]))
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&RULES, &[self.life.tuns, self.water.holds, self.life.eat])
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        match i {
            0 => self.life.tuns = on,
            1 => self.water.holds = on,
            2 => self.life.eat = on,
            _ => {}
        }
    }
}

toy_kit::ios_shell!(WaterBears);

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Tusalava",
            "Len Lye, London, 1929",
            "Some 4,400 ink drawings on cartoon paper, each shot once, sixteen to a second of film.",
        ).at(-0.13, 51.51)
        .see("See it at ACMI", "https://www.acmi.net.au/works/116609--tusalava/"),
        Exhibit::sound(
            "Jack Ellitt's score for Tusalava",
            "Jack Ellitt, London, 1929",
            "Written for the film's first showing, and since lost. The film is shown silent.",
        ).at(-0.13, 51.51)
        .see("Read about the film at ACMI", "https://www.acmi.net.au/works/116609--tusalava/"),
        Exhibit::real(
            "A water bear that dries and comes back",
            "Hashimoto, Horikawa and others, Japan, 2016",
            "Ramazzottius varieornatus, the moss eater here, dries to a tun and revives. Its genome shows some of how.",
        ).at(139.76, 35.71)
        .see("Read the study", "https://pmc.ncbi.nlm.nih.gov/articles/PMC5034306/"),
        Exhibit::place(
            "Moss on a wall or pavement, anywhere",
            "Whenever you find moss, dry or wet",
            "Soak a clump of moss in rainwater a few hours, squeeze it over a dish, and look under a microscope.",
        )
        .see("Read how to find them", "https://serc.carleton.edu/microbelife/topics/tardigrade/index.html"),
    ]
}
