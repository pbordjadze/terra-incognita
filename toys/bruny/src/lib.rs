//! The Neck (a working title): dusk at the Neck on Bruny Island, Tasmania, from the boardwalk on the dune.
//! Short-tailed shearwaters that wheel in from the sea in their thousands and drop to their burrows in the
//! dunes (`birds.rs`), and little penguins that wait in the surf for last light and cross the beach in
//! small groups (`penguins.rs`); through the small hours, and at dawn out again (`world.rs`). A held finger
//! is a torch: the penguins in its light turn back to the sea, the shearwaters won't land in it.
//!
//! It is played as Ludwig Hirschfeld-Mack played his colour light plays at the Bauhaus in Weimar
//! (1922–23): coloured lamps behind a translucent screen, each throwing its light through cut card
//! stencils that hands move, so what you see is coloured light and the cards' coloured shadows
//! (`cards.rs`, `lamps.rs`, `screen.wgsl`), to organ music played as it goes (`sound.rs`).

pub mod birds;
pub mod cards;
pub mod lamps;
pub mod penguins;
pub mod sound;
pub mod world;

use birds::{Birds, Env};
use cards::Cards;
use lamps::{Lamp, Lamps};
use penguins::{Penguins, State as Walk};
use sound::{Hit, Sound};
use toy_kit::later::Later;
use toy_kit::voice::Glide;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};
use world::View;

pub use world::PLACE;

/// The rules a reader can switch off.
pub const RULES: [&str; 3] = ["Wait for dark", "Cross together", "Shy of white light"];
const WAIT: usize = 0;
const TOGETHER: usize = 1;
const SHY: usize = 2;

/// How long the opening is run ahead, so the birds are already up (s), and a step of it.
const AHEAD: f64 = 12.0;
const STEP: f64 = 1.0 / 30.0;

/// The torch's pool, as a fraction of the screen's height.
const TORCH_R: f64 = 0.075;

struct Torch {
    id: u64,
    at: [f64; 2],
}

pub struct Bruny {
    birds: Birds,
    pens: Penguins,
    cards: Cards,
    lamps: Later<Lamps>,
    sound: Sound,
    on: [bool; 3],
    torch: Option<Torch>,
    /// the torch's brightness, gliding on and off
    glow: Glide,
    tau: f64,
    t: f64,
    ahead: f64,
    size: [u32; 2],
    ppp: f64,
    still: bool,
    wave: i64,
}

impl Bruny {
    fn view(&self) -> View {
        View {
            w: self.size[0] as f64,
            h: self.size[1] as f64,
        }
    }

    fn env(&self) -> Env {
        let torch = self
            .torch
            .as_ref()
            .map(|tc| (tc.at, TORCH_R * self.size[1] as f64));
        Env {
            t: self.t,
            tau: self.tau,
            light: world::light(self.tau),
            wait: self.on[WAIT],
            shy: self.on[SHY],
            view: self.view(),
            torch,
        }
    }

    /// One step of the evening.
    fn run(&mut self, dt: f64) {
        self.tau = (self.tau + dt).rem_euclid(world::CYCLE);
        let e = self.env();
        self.birds.run(&e, dt);
        let burrows = std::mem::take(&mut self.birds.burrows);
        self.pens.run(&e, &burrows, self.on[TOGETHER], dt);
        self.birds.burrows = burrows;
    }

    fn hear(&mut self) {
        for ev in &self.birds.ev {
            self.sound.hit(match *ev {
                birds::Ev::Thump { pan, vel } => Hit::Thump { pan, vel },
                birds::Ev::Croon { pan, near } => Hit::Croon { pan, near },
                birds::Ev::Off { pan } => Hit::Off { pan },
                birds::Ev::Cry { pan } => Hit::Cry { pan },
            });
        }
        for ev in &self.pens.ev {
            self.sound.hit(match *ev {
                penguins::Ev::Step { pan, up } => Hit::Step { pan, up },
                penguins::Ev::Bray { pan } => Hit::Bray { pan },
                penguins::Ev::Alarm { pan } => Hit::Alarm { pan },
                penguins::Ev::Call { pan } => Hit::Call { pan },
                penguins::Ev::Splash { pan } => Hit::Splash { pan },
            });
        }
        let l = world::light(self.tau);
        let (_, band) = world::twilight(l);
        let ears = &self.sound.0;
        ears.sky.set((0.3 + l) as f32);
        ears.band.set(band as f32);
        ears.sea.set(l as f32);
        ears.torch.set(match &self.torch {
            Some(tc) => (1.0 - tc.at[1] / self.size[1].max(1) as f64) as f32,
            None => -1.0,
        });
    }

    /// The lamps as they burn now.
    fn frame(&self) -> lamps::Frame {
        let (w, h) = (self.size[0] as f64, self.size[1] as f64);
        let l = world::light(self.tau);
        let (edge, band) = world::twilight(l);
        let flick = |i: f64| {
            if self.still {
                1.0
            } else {
                1.0 + 0.012 * (self.t * 13.1 + i * 2.3).sin() + 0.008 * (self.t * 31.7 + i).sin()
            }
        };
        let torch = self
            .torch
            .as_ref()
            .map(|tc| tc.at)
            .unwrap_or([w * 0.5, h * 0.8]);
        let glow = self.glow.v as f64;
        // the hands behind the screen carry each lamp slowly along, each at its own pace, so its coloured
        // light moves behind the cards and their shadows swing round
        let wt = if self.still { 0.0 } else { self.t };
        let sweep = |rate: f64, ph: f64, by: f64| 0.5 + by * (wt * rate + ph).sin();
        let lamps = [
            Lamp {
                foot: [
                    w * sweep(0.11, 4.4, 0.38),
                    h * (0.07 + 0.04 * (wt * 0.07).sin()),
                ],
                size: h * 0.18,
                on: (0.36 + 0.75 * l) * flick(0.0),
                color: [0.22, 0.34, 1.0],
            },
            Lamp {
                foot: [w * sweep(0.083, 0.6, 0.34), h * (world::YH - edge - 0.06)],
                size: h * 0.12,
                on: 1.15 * flick(1.0),
                color: [1.0, 0.42, 0.42],
            },
            Lamp {
                foot: [w * sweep(0.097, 1.2, 0.4), h * 0.5],
                size: h * 0.12,
                on: (0.36 + 0.6 * l) * flick(2.0),
                color: [0.08, 0.66, 0.58],
            },
            Lamp {
                foot: [w * sweep(0.071, 3.7, 0.4), h * 0.86],
                size: h * 0.14,
                on: (0.46 + 0.6 * l) * flick(3.0),
                color: [1.0, 0.78, 0.5],
            },
            Lamp {
                foot: torch,
                size: h * 0.03,
                on: 1.0 * glow * flick(4.0),
                // a plain white lamp, the one with no gel: the torch
                color: [0.92, 0.96, 1.0],
            },
        ];
        lamps::Frame {
            t: self.t,
            light: l,
            edge,
            band,
            torch: [
                torch[0],
                torch[1],
                if glow > 0.003 { TORCH_R * h } else { 0.0 },
            ],
            still: self.still,
            ppp: self.ppp,
            lamps,
        }
    }

    /// Where the penguins crossing the beach are (points), the nearest of them to the dune.
    fn crossing_pt(&self) -> Option<[f64; 2]> {
        let v = self.view();
        let q = self
            .pens
            .p
            .iter()
            .filter(|q| q.s == Walk::Cross)
            .min_by(|a, b| a.d.total_cmp(&b.d))?;
        let p = v.px([q.x, q.d, world::ground(q.d) + 0.2]).0;
        Some([p[0] / self.ppp, p[1] / self.ppp])
    }

    /// Where the penguins waiting are (points): the gathered first, else the raft, else the beach.
    fn group_pt(&self) -> [f64; 2] {
        let v = self.view();
        let pick = |s: Walk| {
            let g: Vec<_> = self.pens.p.iter().filter(|q| q.s == s).collect();
            (!g.is_empty()).then(|| {
                let n = g.len() as f64;
                let x = g.iter().map(|q| q.x).sum::<f64>() / n;
                let d = g.iter().map(|q| q.d).sum::<f64>() / n;
                v.px([x, d, 0.15]).0
            })
        };
        let q = pick(Walk::Gather)
            .or_else(|| pick(Walk::Cross))
            .or_else(|| pick(Walk::Swim))
            .unwrap_or([v.w * 0.5, v.h * 0.68]);
        [q[0] / self.ppp, q[1] / self.ppp]
    }

    fn pts(&self, fx: f64, fy: f64) -> [f64; 2] {
        [
            self.size[0] as f64 * fx / self.ppp,
            self.size[1] as f64 * fy / self.ppp,
        ]
    }
}

impl Toy for Bruny {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let gpu = ctx.gpu.clone();
        Ok(Bruny {
            birds: Birds::new(),
            pens: Penguins::new(),
            cards: Cards::new(),
            lamps: Later::new(move || Lamps::new(&gpu)),
            sound: Sound::default(),
            on: [true; 3],
            torch: None,
            glow: Glide::default(),
            tau: world::OPEN - AHEAD,
            t: 0.0,
            ahead: 0.0,
            size,
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
            wave: 0,
        })
    }

    // the opening's run-ahead, a fifth of a second at a time, and the screen's pipeline made off the frame
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        if self.ahead < AHEAD {
            // a fifth of a second of the evening each slice, well inside a frame's budget
            const N: usize = 6;
            for _ in 0..N {
                self.run(STEP);
            }
            self.ahead += N as f64 * STEP;
            if self.ahead >= AHEAD {
                self.tau = world::OPEN;
                let e = self.env();
                let burrows = std::mem::take(&mut self.birds.burrows);
                self.pens.open(&e, &burrows);
                self.birds.burrows = burrows;
            }
            return false;
        }
        self.lamps.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let at = [e.x * self.ppp, e.y * self.ppp];
        if !(at[0].is_finite() && at[1].is_finite()) {
            return;
        }
        match e.phase {
            Phase::Down => {
                if self.torch.is_none() {
                    self.torch = Some(Torch { id: e.id, at });
                    ctx.haptic();
                }
            }
            Phase::Move => {
                if let Some(tc) = self.torch.as_mut().filter(|tc| tc.id == e.id) {
                    tc.at = at;
                }
            }
            Phase::Up | Phase::Cancel => {
                if self.torch.as_ref().is_some_and(|tc| tc.id == e.id) {
                    self.torch = None;
                }
            }
        }
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        let dt = dt.clamp(0.0, 0.1);
        self.glow.to(
            if self.torch.is_some() { 1.0 } else { 0.0 },
            (dt * 14.0).min(1.0) as f32,
        );
        self.run(dt);
        let w = (t / 8.0).floor() as i64;
        if w != self.wave {
            self.wave = w;
            self.sound.hit(Hit::Wave);
        }
        self.hear();
        let v = self.view();
        let l = world::light(self.tau);
        self.cards.lay(&v, t, l, &self.birds, &self.pens);
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let f = self.frame();
        let size = [ctx.width.max(1), ctx.height.max(1)];
        self.lamps.wait();
        let Some(lamps) = self.lamps.get_mut() else {
            return;
        };
        lamps.draw(
            &ctx.gpu,
            target,
            size,
            &f,
            &self.cards.pieces,
            &self.cards.mouths,
        );
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        Some(format!("{:.3}", self.tau))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        if let Some(tau) = saved
            .split_whitespace()
            .next()
            .and_then(|s| s.parse::<f64>().ok())
            .filter(|x| x.is_finite())
        {
            self.tau = tau.rem_euclid(world::CYCLE);
            self.birds.settle(self.tau);
            self.pens.settle(self.tau);
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let g = self.group_pt();
        let c = self.crossing_pt().unwrap_or(g);
        vec![
            ("group".into(), g),
            // just short of the nearest penguin on its way up the beach
            (
                "ahead".into(),
                [c[0], c[1] + self.size[1] as f64 * 0.07 / self.ppp],
            ),
            ("crossing".into(), c),
            ("beach".into(), self.pts(0.5, 0.72)),
            ("sky".into(), self.pts(0.5, 0.25)),
            ("dune".into(), self.pts(0.5, 0.92)),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let g = self.group_pt();
        let dy = self.size[1] as f64 * 0.05 / self.ppp;
        let from = [g[0] - 30.0, g[1] + dy];
        let to = [g[0] + 30.0, g[1] + dy * 0.6];
        Some(info::Demo::new(
            "Dusk on Bruny Island. Hold to shine a torch.",
            vec![info::Stroke::drag(0.4, 3.6, from, to)],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Dusk at the Neck, on Bruny Island, Tasmania. Shearwaters wheel in from the sea and drop to their burrows in the dunes.",
            "Little penguins wait in the surf for last light, then cross the beach in small groups.",
            "A white light sends them back to the sea. Hold to shine a torch. The rules are above.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Reflektorische Farbenlichtspiele",
            maker: "Ludwig Hirschfeld-Mack",
            place: "Weimar",
            year: 1923,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum()
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&RULES, &self.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.on.get_mut(i) {
            *o = on;
        }
    }
}

pub fn museum() -> Vec<info::Exhibit> {
    use info::Exhibit;
    vec![
        Exhibit::look(
            "Reflektorische Farbenlichtspiele",
            "Ludwig Hirschfeld-Mack, Bauhaus, Weimar, 1922–23",
            "Coloured lamps behind a screen, their light thrown through card stencils moved by hand. He later taught art in Geelong, Victoria.",
        ).at(11.33, 50.98)
        .see(
            "Read about it at the Center for Visual Music",
            "https://centerforvisualmusic.org/CKSLAexc.htm",
        ),
        Exhibit::sound(
            "Music for the light plays",
            "Ludwig Hirschfeld-Mack, Weimar, 1923",
            "He wrote his own music for the plays, played as the colours moved. Here a small organ, each lamp holding a note.",
        ).at(11.33, 50.98)
        .see(
            "Read the paper",
            "https://koara.lib.keio.ac.jp/xoonips/modules/xoonips/download.php/KO12002001-20110331-0343.pdf?file_id=52698",
        ),
        Exhibit::real(
            "Penguin watching guidelines",
            "Natural Resources and Environment Tasmania",
            "Penguins leave the water at last light, under cover of darkness. Disturbed by torchlight, they stay at sea longer.",
        ).here()
        .see(
            "Read the guidelines",
            "https://nre.tas.gov.au/wildlife-management/penguin-watching-guidelines",
        ),
        Exhibit::place(
            "The Neck, Bruny Island, Tasmania",
            "Boardwalks and a viewing platform on the dunes",
            "The sand neck joining North and South Bruny. Penguins and shearwaters nest in its dunes, and people watch them come in from the boardwalk in the dark.",
        )
        .see(
            "Read about it",
            "https://discovertasmania.com.au/things-to-do/nature-and-wildlife/brunyislandneck/",
        ),
    ]
}

toy_kit::ios_shell!(Bruny);
