//! Hatchlings (a working title): green turtle hatchlings at Tortuguero, on the Caribbean coast of Costa
//! Rica, boiling up out of their nest at night and crawling down the black sand to the sea under a waning
//! crescent. They head for the lowest, brightest horizon, which on a dark beach is the open sea, away from
//! the tall dark dune (`beach.rs`, `hatch.rs`); a light nearer and brighter pulls them astray, so a finger
//! held on the sand is a torch they turn to and circle, and the village keeps its lights off (a switch turns
//! them on). painting-company's terra-toy-claims.md, batch seven: the Paint by Moonlight homages.
//!
//! Painted as Georges Schwizgebel paints his films (Geneva; *La Course à l'abîme*, 1992; *L'Année du daim*,
//! 1995; *Jeu*, 2006): every drawing a whole painting in acrylic gouache on a cel, large touches of colour
//! with a hard brush, never an outline (`brush.rs`, `scene.rs`, `figures.rs`), painted anew twelve times a
//! second so the strokes boil, while the camera never cuts: it sways along one painted beach and now and
//! then turns round to the dune and the village (`land.rs`, `drawing.rs`), always when the village is lit. In
//! Paint by Moonlight's paints, with its fill moment where each hatchling reaches the water (a flood and two
//! gold sparkles) and its note per fill on the piano (`sound.rs`).

pub mod beach;
pub mod brush;
pub mod drawing;
pub mod figures;
pub mod hatch;
pub mod land;
pub mod scene;
pub mod sound;
pub mod village;

use beach::{
    Beach, Camera, Lamp, Rng, Surf, RULES, SWAY, SWAY_S, TORCH_BRIGHT, WINDOW_BRIGHT, WINDOW_EVERY,
    WINDOW_Y,
};
use brush::Cel;
use drawing::{View, World};
use figures::{Fill, Light, FILL_S};
use hatch::{Event, Hatchery, State, STROKES};
use land::Land;
use scene::Pen;
use sound::Sound;
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// Where it is: the beach at Tortuguero, Limón, Costa Rica (lon, lat).
pub const PLACE: (f64, f64) = (-83.52, 10.55);
/// Drawings a second: a film shot on twos.
const DRAWINGS: f64 = 12.0;
/// Seconds the toy has already been running when it opens: one nest's first hatchlings at the water, a
/// second nest boiling up.
const AHEAD: f64 = 24.0;
const SECOND_NEST: f64 = -7.0;
/// Seconds the camera takes to turn round, and its unhurried round: out to sea for most of it, then a
/// while turned to the land (seconds into each round it turns, and turns back).
const TURN_S: f32 = 1.8;
const ROUND_S: f64 = 75.0;
const LAND_FROM: f64 = 40.0;
const LAND_TO: f64 = 58.0;

struct Finger {
    id: u64,
    at: [f32; 2],
}

pub struct Hatchlings {
    beach: Beach,
    surf: Surf,
    hy: Hatchery,
    /// the camera's two places, out to sea and turned to the land, and how far it has turned (0 to 1)
    sea: View,
    land: View,
    look: f32,
    dune: f32,
    /// seconds since it opened (the host's clock may start anywhere)
    age: f64,
    cel: Cel,
    fills: Vec<Fill>,
    order: Vec<(f32, usize)>,
    sound: Sound,
    finger: Option<Finger>,
    torch: f32,
    torch_at: [f32; 2],
    windows: f32,
    t: f64,
    drawn: Option<i64>,
    still: bool,
    ppp: f32,
    rng: Rng,
    next_nest: f64,
    rising: bool,
    tap_owed: f32,
    taps: Vec<(f32, f32)>,
}

impl Hatchlings {
    /// A nest somewhere in view, ahead of the camera's slide, not on top of the last.
    fn place_nest(&mut self) {
        let last = self.hy.nests.last().map(|n| n.at[0]);
        for _ in 0..8 {
            let y = 0.72 + 0.3 * self.rng.f();
            let cam = &self.sea.cam;
            let half = cam.w * 0.5 / cam.f * y * 0.8;
            let x = cam.x + half * (self.rng.s() * 0.75 + 0.15);
            if last.is_none_or(|l| (l - x).abs() > 0.5) {
                self.hy.nest([x, y]);
                return;
            }
        }
        self.hy.nest([self.sea.cam.x, 1.0]);
    }

    fn lamps(&mut self) {
        self.beach.lamps.clear();
        if self.torch > 0.02 {
            self.beach.lamps.push(Lamp {
                at: self.torch_at,
                bright: TORCH_BRIGHT * self.torch,
            });
        }
        if self.windows > 0.02 {
            let k0 = (self.sea.cam.x / WINDOW_EVERY).round() as i32;
            for k in k0 - 1..=k0 + 1 {
                self.beach.lamps.push(Lamp {
                    at: [beach::house_x(k), WINDOW_Y],
                    bright: WINDOW_BRIGHT * self.windows,
                });
            }
        }
    }

    /// The camera looking now: out to sea until it is half way round.
    fn cam(&self) -> &Camera {
        if self.look < 0.5 {
            &self.sea.cam
        } else {
            &self.land.cam
        }
    }

    fn pan(&self, x: f32) -> f32 {
        let c = self.cam();
        ((x - c.x) * c.face / 1.5).clamp(-1.0, 1.0)
    }

    /// Whether the camera wants to be turned to the land: while the village is lit or the dune is
    /// flattened (what changed is there), and for a while each round.
    fn landward(&self) -> bool {
        let round = self.age.rem_euclid(ROUND_S);
        !self.beach.on[0]
            || !self.beach.on[2]
            || (!self.still && (LAND_FROM..LAND_TO).contains(&round))
    }

    /// The step's news: fills and notes where they reached the water, the surf's waves, the flippers.
    fn hear(&mut self, dt: f32) {
        for e in std::mem::take(&mut self.hy.events) {
            match e {
                Event::Sea(p) => {
                    if self.fills.len() >= 32 {
                        self.fills.remove(0);
                    }
                    self.fills.push(Fill { at: p, t0: self.t });
                    self.sound.sea(self.pan(p[0]));
                }
                Event::Boil(_) => self.sound.wave(0.15),
            }
        }
        let t = self.t;
        self.fills.retain(|f| ((t - f.t0) as f32) < FILL_S);
        let rising = self.surf.rising(t);
        if rising && !self.rising {
            let size = self
                .surf
                .waves
                .iter()
                .rev()
                .find(|w| w.at <= t)
                .map_or(0.6, |w| w.reach / 1.8);
            self.sound.wave(size);
        }
        self.rising = rising;
        // each flipper stroke a tap, the nearer the louder: as many as are rowing
        let rowing: Vec<(f32, f32)> = self
            .hy
            .all
            .iter()
            .filter(|h| {
                h.state == State::Crawling && h.rest <= 0.0 || matches!(h.state, State::Emerging(_))
            })
            .map(|h| {
                let near = ((h.p[1] - self.cam().y).abs()).max(0.8);
                (self.pan(h.p[0]), (0.6 / near).min(0.5))
            })
            .collect();
        self.tap_owed += rowing.len() as f32 * STROKES * dt * 0.5;
        self.taps.clear();
        while self.tap_owed >= 1.0 && self.taps.len() < 6 {
            self.tap_owed -= 1.0;
            let i = (self.rng.f() * rowing.len() as f32) as usize;
            if let Some(&tap) = rowing.get(i) {
                self.taps.push(tap);
            }
        }
        self.tap_owed = self.tap_owed.min(3.0);
        self.sound.taps(&self.taps);
        let height =
            1.0 - (self.finger.as_ref().map_or(0.5, |f| f.at[1]) / self.cam().h).clamp(0.0, 1.0);
        self.sound.lights(self.torch, height, self.windows);
    }

    fn step(&mut self, dt: f32) {
        if !self.still {
            let x = SWAY * (std::f64::consts::TAU * self.t / SWAY_S).sin() as f32;
            self.sea.cam.x = x;
            self.land.cam.x = x;
        }
        let to = if self.landward() { 1.0 } else { 0.0 };
        self.look = if self.still {
            to
        } else {
            let most = dt / TURN_S;
            self.look + (to - self.look).clamp(-most, most)
        };
        let flat = if self.beach.on[2] { 1.0 } else { 0.0 };
        self.dune += (flat - self.dune) * (1.0 - (-dt / 0.8).exp());
        self.surf.step(self.t);
        let want = if self.finger.is_some() { 1.0 } else { 0.0 };
        self.torch +=
            (want - self.torch) * (1.0 - (-dt / if want > 0.5 { 0.06 } else { 0.25 }).exp());
        if let Some(f) = &self.finger {
            // a finger above the horizon holds its light far out on the sand
            let cam = *self.cam();
            let at = [f.at[0], f.at[1].max(cam.horizon() + 4.0 * self.ppp)];
            if let Some(g) = cam.unproject(at) {
                // a finger off the screen or a garbage point keeps the torch on the beach in view
                let x = g[0].clamp(cam.x - 6.0, cam.x + 6.0);
                if x.is_finite() && g[1].is_finite() {
                    self.torch_at = [x, g[1].clamp(0.6, 12.0)];
                }
            }
        }
        let lit = if self.beach.on[0] { 0.0 } else { 1.0 };
        self.windows += (lit - self.windows) * (1.0 - (-dt / 0.3).exp());
        self.lamps();
        self.hy.step(&self.beach, &self.surf, self.t, dt);
        if self.hy.quiet() {
            if self.next_nest < 0.0 {
                self.next_nest = self.t + 1.5;
            } else if self.t >= self.next_nest {
                self.next_nest = -1.0;
                self.place_nest();
            }
        }
    }

    fn paint(&mut self, ctx: &mut Ctx, d: i64) {
        let world = World {
            beach: &self.beach,
            surf: &self.surf,
            hy: &self.hy,
            fills: &self.fills,
            light: Light {
                torch: (self.torch > 0.02).then_some((self.torch_at, self.torch)),
                windows: self.windows,
            },
            land: Land {
                dune: self.dune,
                windows: self.windows,
            },
            t: self.t,
        };
        let mut pen = Pen {
            strokes: &mut self.cel.strokes,
            d: if self.still { 0.0 } else { d as f32 },
            ppp: self.ppp,
            ox: 0.0,
            smear: 0.0,
        };
        // turning, the one view slides out as the other slides in, every stroke dragged by the turn
        let u = self.look * self.look * (3.0 - 2.0 * self.look);
        let w = self.sea.cam.w;
        pen.smear = w * 0.2 * (u * std::f32::consts::PI).sin();
        if u < 0.999 {
            pen.ox = -u * w;
            drawing::paint(&mut pen, &self.sea, &world, &mut self.order);
        }
        if u > 0.001 {
            pen.ox = (1.0 - u) * w;
            drawing::paint(&mut pen, &self.land, &world, &mut self.order);
        }
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.cel.paint(&ctx.gpu, &mut enc, self.ppp, scene::NIGHT);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn reframe(&mut self, ctx: &Ctx) {
        // a garbage size or scale must not stall the painting: at least a pixel, a sane scale
        self.ppp = (ctx.ppp as f32).clamp(0.5, 8.0);
        let (w, h) = (ctx.width.max(1) as f32, ctx.height.max(1) as f32);
        let x = self.sea.cam.x;
        self.sea = View::new(Camera::new(x, w, h), self.ppp);
        self.land = View::new(Camera::landward(x, w, h), self.ppp);
    }
}

impl Toy for Hatchlings {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let ppp = (ctx.ppp as f32).clamp(0.5, 8.0);
        let (w, h) = (ctx.width.max(1) as f32, ctx.height.max(1) as f32);
        let mut toy = Hatchlings {
            beach: Beach::new(),
            surf: Surf::new(0x5EA_7017),
            hy: Hatchery::new(0x7047_7E1E),
            sea: View::new(Camera::new(0.0, w, h), ppp),
            land: View::new(Camera::landward(0.0, w, h), ppp),
            look: 0.0,
            dune: 1.0,
            age: 0.0,
            cel: Cel::new(&ctx.gpu, [ctx.width.max(1), ctx.height.max(1)]),
            fills: Vec::with_capacity(32),
            order: Vec::with_capacity(hatch::MOST),
            sound: Sound::default(),
            finger: None,
            torch: 0.0,
            torch_at: [0.0, 2.0],
            windows: 0.0,
            t: 0.0,
            drawn: None,
            still: ctx.reduce_motion,
            ppp,
            rng: Rng(0x0B5E_55ED),
            next_nest: -1.0,
            rising: false,
            tap_owed: 0.0,
            taps: Vec::with_capacity(8),
        };
        // one nest's first hatchlings already at the water when it opens, and a second boiling up
        toy.hy.nest([0.25, 1.0]);
        let dt = 1.0 / 30.0;
        let mut t = -AHEAD;
        let mut second = false;
        while t < 0.0 {
            if !second && t >= SECOND_NEST {
                second = true;
                toy.hy.nest([-0.2, 0.78]);
            }
            toy.t = t;
            toy.step(dt as f32);
            t += dt;
        }
        toy.hy.events.clear();
        toy.fills.clear();
        toy.look = 0.0;
        toy.t = 0.0;
        Ok(toy)
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.cel
            .resize(&ctx.gpu, [ctx.width.max(1), ctx.height.max(1)]);
        self.reframe(ctx);
        self.drawn = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let at = [(e.x * ctx.ppp) as f32, (e.y * ctx.ppp) as f32];
        match e.phase {
            Phase::Down => {
                if self.finger.is_none() {
                    self.finger = Some(Finger { id: e.id, at });
                    self.sound.touch();
                    ctx.haptic();
                }
            }
            Phase::Move => {
                if let Some(f) = self.finger.as_mut().filter(|f| f.id == e.id) {
                    f.at = at;
                }
            }
            _ => {
                if self.finger.as_ref().is_some_and(|f| f.id == e.id) {
                    self.finger = None;
                }
            }
        }
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, dt: f64) {
        let dt = if dt.is_finite() {
            (dt as f32).clamp(0.0, 0.1)
        } else {
            0.0
        };
        if t.is_finite() {
            self.t = t;
        }
        self.age += dt as f64;
        // the crawl keeps to short steps however long the frame
        let n = (dt / (1.0 / 30.0)).ceil().max(1.0) as usize;
        for _ in 0..n {
            self.step(dt / n as f32);
        }
        self.hear(dt);
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let d = (self.t * DRAWINGS).floor() as i64;
        if self.drawn != Some(d) {
            self.drawn = Some(d);
            self.paint(ctx, d);
        }
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.cel.layer.composite(&mut enc, target);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let k = 1.0 / self.ppp as f64;
        let pt = |p: [f32; 2]| [p[0] as f64 * k, p[1] as f64 * k];
        let mut out = Vec::new();
        if let Some(n) = self.hy.nests.last() {
            let cam = *self.cam();
            if let Some((p, _)) = cam.ground(n.at[0], n.at[1]) {
                out.push(("nest".into(), pt(p)));
                if let Some((q, _)) = cam.ground(n.at[0] + 0.9, n.at[1] + 1.4) {
                    out.push(("ahead".into(), pt(q)));
                }
                if let Some((q, _)) = cam.ground(n.at[0] - 0.7, n.at[1] + 1.6) {
                    out.push(("left".into(), pt(q)));
                }
            }
        }
        out
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let (w, h) = (
            self.sea.cam.w as f64 / self.ppp as f64,
            self.sea.cam.h as f64 / self.ppp as f64,
        );
        Some(info::Demo::new(
            "Turtle hatchlings at night. Hold to shine a torch.",
            vec![info::Stroke::hold(0.4, 3.0, [w * 0.78, h * 0.66])],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "paint on cels",
            maker: "Georges Schwizgebel",
            place: "Geneva",
            year: 1992,
        })
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        crate::museum()
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Green turtle hatchlings dig out at Tortuguero, Costa Rica, at night. Which way is the sea?",
            "Toward the lowest, brightest horizon, away from the dark dune. A nearer light pulls them astray.",
            "Hold a finger down to shine a torch. The rules are above.",
        ]))
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&RULES, &self.beach.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(r) = self.beach.on.get_mut(i) {
            *r = on;
        }
    }
}

toy_kit::ios_shell!(Hatchlings);

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Jeu",
            "Georges Schwizgebel, Geneva, 2006",
            "Every frame a whole painting, acrylic on cel. The camera never cuts.",
        ).at(6.14, 46.20)
        .see("Watch it at the National Film Board of Canada", "https://www.nfb.ca/film/jeu/"),
        Exhibit::sound(
            "His films' piano and string quartet",
            "Louis Schwizgebel, piano; Quatuor Ortys",
            "The music is chosen first, the film cut to it: piano, string quartet, a few weighty sounds.",
        ).at(6.14, 46.20)
        .see(
            "Read the director's portrait at Swiss Films",
            "https://www.swissfilms.ch/upload/media/legacy/2723/5566_Schwizgebel_en.pdf",
        ),
        Exhibit::real(
            "Hatchlings finding the sea",
            "Kenneth and Catherine Lohmann, Journal of Experimental Biology, 1996",
            "They crawl toward the lower, brighter horizon, away from dark dunes and trees.",
        ).at(-79.05, 35.91)
        .see("Read the review", "https://doi.org/10.1242/jeb.199.1.73"),
        Exhibit::place(
            "Tortuguero National Park, Costa Rica",
            "June to November, at night",
            "Its black-sand beach holds the Atlantic's largest green turtle nesting population.",
        )
        .see(
            "Join the Sea Turtle Conservancy's night patrols",
            "https://www.conserveturtles.org/tortuguero-national-park/",
        ),
    ]
}
