//! Tisza Blooming (a working title): *tiszavirágzás*, the Tisza's giant mayflies (Palingenia longicauda)
//! rising off the river at Nagykörű, Hungary, in one June evening, mating, flying upstream, laying and dying
//! on the water by dark; drawn as Émile Cohl drew *Fantasmagorie* (Gaumont, 1908), each drawing traced
//! from the last on a light box, shot twice and shown in negative, white lines on black.
//!
//! - `evening.rs` the clock and the sun; `swarm.rs` every fly's life, written down when the evening begins;
//!   `events.rs` the fish, the gulls and the finger's shade.
//! - `sheet.rs` draws a drawing with `glyph.rs`'s figures; `trace.rs` is the light box; `film.rs` and
//!   `film.wgsl` the camera's negative and the projector.
//! - `sound.rs`, `pianist.rs`, `piano.rs`: the hall's pianist playing to it.
//!
//! A finger drags the evening back and forth; a tap on the water brings a fish up to the nearest fly, a tap in
//! the air a gull through them; a finger held over the river shades it.

pub mod evening;
pub mod events;
pub mod film;
pub mod glyph;
pub mod pianist;
pub mod piano;
pub mod sheet;
pub mod sound;
pub mod swarm;
pub mod trace;
pub mod view;

use evening::{hour_of, sigma_end, sigma_of, OPENING_HOUR};
use events::{Events, Shade};
use film::{Film, FPS, TWOS};
use sheet::{Bank, Scene, Tally};
use sound::Ears;
use std::sync::Arc;
use swarm::{Swarm, FISH, RULES};
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Haptic, Phase, PointerEvent, Synth, Toy};
use trace::Tracer;
use view::View;

pub use evening::PLACE;

/// A finger held this long without moving is a shade (s); moved this far it drags (pt).
const HOLD_S: f64 = 0.3;
const MOVE_PT: f64 = 10.0;
/// A drag across the whole screen moves the evening this many show seconds (three hours).
const DRAG_SPAN: f64 = 90.0;
/// Each later evening begins here (CEST), before the first nymphs.
const NEXT_EVENING: f64 = 17.95;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Hand {
    Undecided,
    Drag { sigma0: f64 },
    Hold,
}

#[derive(Clone, Copy, Debug)]
struct Finger {
    id: u64,
    at0: [f64; 2],
    at: [f64; 2],
    t0: f64,
    hand: Hand,
}

pub struct Mayflies {
    swarm: Swarm,
    bank: Bank,
    events: Events,
    tracer: Tracer,
    film: Film,
    view: View,
    sigma: f64,
    day: u64,
    on: [bool; 4],
    finger: Option<Finger>,
    shade: Shade,
    shade_want: f64,
    ears: Arc<Ears>,
    drawing: u64,
    inked: bool,
    tally: Tally,
    t: f64,
    ppp: f64,
    still: bool,
    drag_rate: f64,
}

impl Mayflies {
    fn new_evening(&mut self, sigma: f64) {
        self.day = self.day.wrapping_add(1);
        self.swarm = Swarm::new(self.day, self.on);
        self.bank = Bank::new(self.day);
        self.sigma = sigma;
    }

    fn tap(&mut self, ctx: &mut Ctx, at: [f64; 2]) {
        match self.view.water_at(at) {
            Some((x, z)) => {
                let fish = self.on[FISH];
                self.events
                    .tap_water(&self.swarm, self.sigma, self.t, (x, z), fish, &self.view);
                if fish {
                    self.ears.fish.add(1.0);
                } else {
                    self.ears.lays.add(1.0);
                }
            }
            None => {
                self.events
                    .tap_air(&self.swarm, self.sigma, self.t, at, &self.view);
                self.ears.gulls.add(1.0);
            }
        }
        self.ears
            .at
            .set(((at[0] / self.view.size[0]) * 2.0 - 1.0) as f32);
        ctx.feel(Haptic::Soft);
    }

    /// Where the finger's shade falls: on the water under it, or, held in the sky, on the river below.
    fn shade_at(&mut self, at: [f64; 2]) {
        let (x, z) = self.view.water_at(at).unwrap_or_else(|| {
            let p = self.view.at_depth(at, 12.0);
            (p[0], 12.0)
        });
        self.shade.x = x;
        self.shade.z = z.clamp(1.0, 60.0);
        self.shade.r = 0.6 + 0.28 * self.shade.z;
    }

    fn finger_update(&mut self, t: f64) {
        let Some(f) = self.finger else { return };
        if f.hand == Hand::Undecided && t - f.t0 > HOLD_S {
            self.finger = Some(Finger {
                hand: Hand::Hold,
                ..f
            });
            self.shade_at(f.at);
            self.shade_want = 1.0;
        }
    }

    /// The evening runs by itself unless a finger is dragging it; past dark, the next evening.
    fn run_clock(&mut self, dt: f64) {
        let dragging = matches!(
            self.finger,
            Some(Finger {
                hand: Hand::Drag { .. },
                ..
            })
        );
        if !dragging {
            self.sigma += dt;
            self.drag_rate *= 0.8;
        }
        if self.sigma > sigma_end() {
            self.new_evening(sigma_of(NEXT_EVENING));
        }
    }

    fn tell(&mut self, s0: f64, dt: f64) {
        let e = &self.ears;
        let ds = self.sigma - s0;
        if ds > 0.0 && ds < 3.0 {
            let (splits, flowers, lays) = self.swarm.count_between(s0, self.sigma);
            e.splits.add(splits as f32);
            e.flowers.add(flowers as f32);
            e.lays.add(lays as f32);
        }
        let tl = &self.tally;
        e.swarm.set((tl.flying as f32 / 520.0).min(1.0));
        e.high.set((tl.high as f32 / 60.0).min(1.0));
        e.spent.set((tl.spent as f32 / 160.0).min(1.0));
        e.hour.set(hour_of(self.sigma) as f32);
        let dragging = matches!(
            self.finger,
            Some(Finger {
                hand: Hand::Drag { .. },
                ..
            })
        );
        e.drag.set(if dragging {
            (self.drag_rate.clamp(-3.0, 3.0) as f32).max(-3.0) + 1e-6
        } else {
            0.0
        });
        e.shade.set(self.shade.k as f32);
        e.running.set(1.0);
        let _ = dt;
    }
}

impl Toy for Mayflies {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let on = [true; 4];
        let size = ctx.points();
        Ok(Mayflies {
            swarm: Swarm::new(0, on),
            bank: Bank::new(0),
            events: Events::new(),
            tracer: Tracer::new(),
            film: Film::new(&ctx.gpu, [ctx.width, ctx.height]),
            view: View::new(size),
            sigma: sigma_of(OPENING_HOUR),
            day: 0,
            on,
            finger: None,
            shade: Shade::default(),
            shade_want: 0.0,
            ears: Arc::new(Ears::default()),
            drawing: u64::MAX,
            inked: false,
            tally: Tally::default(),
            t: 0.0,
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
            drag_rate: 0.0,
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.view = View::new(ctx.points());
        self.ppp = ctx.ppp;
        self.film.resize(&ctx.gpu, [ctx.width, ctx.height]);
        self.drawing = u64::MAX;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        if !e.x.is_finite() || !e.y.is_finite() {
            return;
        }
        let at = [e.x, e.y];
        match e.phase {
            Phase::Down => {
                if self.finger.is_none() {
                    self.finger = Some(Finger {
                        id: e.id,
                        at0: at,
                        at,
                        t0: self.t,
                        hand: Hand::Undecided,
                    });
                }
            }
            Phase::Move => {
                let Some(mut f) = self.finger.filter(|f| f.id == e.id) else {
                    return;
                };
                let prev = f.at;
                f.at = at;
                let moved = (at[0] - f.at0[0]).hypot(at[1] - f.at0[1]);
                if f.hand == Hand::Undecided && moved > MOVE_PT {
                    f.hand = Hand::Drag {
                        sigma0: self.sigma - (at[0] - f.at0[0]) / self.view.size[0] * DRAG_SPAN,
                    };
                }
                match f.hand {
                    Hand::Drag { sigma0 } => {
                        let lo = sigma_of(17.6);
                        let hi = sigma_end() - 0.5;
                        let s = (sigma0 + (at[0] - f.at0[0]) / self.view.size[0] * DRAG_SPAN)
                            .clamp(lo, hi);
                        let ds = (at[0] - prev[0]) / self.view.size[0] * DRAG_SPAN;
                        self.drag_rate = self.drag_rate * 0.6 + ds * 0.4;
                        self.sigma = s;
                    }
                    Hand::Hold => self.shade_at(at),
                    Hand::Undecided => {}
                }
                self.finger = Some(f);
            }
            Phase::Up | Phase::Cancel => {
                let Some(f) = self.finger.filter(|f| f.id == e.id) else {
                    return;
                };
                self.finger = None;
                match f.hand {
                    Hand::Undecided if e.phase == Phase::Up => self.tap(ctx, at),
                    Hand::Hold => self.shade_want = 0.0,
                    _ => {}
                }
            }
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        if t.is_finite() {
            self.t = t;
        }
        let s0 = self.sigma;
        self.finger_update(self.t);
        self.run_clock(dt);
        let k = (dt * 3.0).min(1.0);
        self.shade.k += (self.shade_want - self.shade.k) * k;
        let (fish, taken) = self.events.update(
            &mut self.swarm,
            self.sigma,
            self.t,
            self.tally.low,
            &self.view,
        );
        self.ears.fish.add(fish as f32);
        self.ears.taken.add(taken as f32);
        // a new drawing at Cohl's rate: sixteen frames a second, each drawing on two
        let n = (self.t.max(0.0) * FPS) as u64 / TWOS;
        if n != self.drawing {
            self.drawing = n;
            let scene = Scene {
                swarm: &self.swarm,
                events: &self.events,
                shade: self.shade,
                bank: &self.bank,
                view: self.view,
                sigma: self.sigma,
                t: self.t,
                n,
            };
            self.tally = sheet::draw(&mut self.tracer, &scene);
            self.inked = false;
        }
        self.tell(s0, dt);
        let _ = ctx;
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        if !self.inked {
            self.film.ink(&ctx.gpu, &mut enc, &self.tracer, self.ppp);
            self.inked = true;
        }
        self.film.project(
            &ctx.gpu,
            &mut enc,
            target,
            (self.t, self.drawing),
            self.ppp,
            self.still,
        );
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(sound::synth(self.ears.clone()))
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let s = self.view.size;
        let y = s[1] * 0.8;
        Some(info::Demo::new(
            "Mayflies at dusk. Drag right into dark.",
            vec![info::Stroke::drag(
                0.4,
                1.6,
                [s[0] * 0.25, y],
                [s[0] * 0.75, y],
            )],
        ))
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        crate::museum()
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Fantasmagorie",
            maker: "Émile Cohl",
            place: "Gaumont, Paris",
            year: 1908,
        })
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Three years in the Tisza's clay bank, then the giant mayflies rise on one June evening.",
            "Males moult on the reeds and ring each female; she flies upstream to lay. How long do they have? Until dark.",
            "The rules are above.",
            "Drag sideways to run the evening on or back. Tap for a fish or a gull. Hold a finger over the water: its shade turns them away.",
        ]))
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&RULES, &self.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.on.get_mut(i).filter(|_| i < RULES.len()) {
            *o = on;
            self.swarm.on = self.on;
        }
    }

    fn save(&self) -> Option<String> {
        Some(format!("{:.3} {}", self.sigma, self.day))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let mut it = saved.split_whitespace();
        let sigma = it
            .next()
            .and_then(|s| s.parse::<f64>().ok())
            .filter(|s| s.is_finite());
        let day = it.next().and_then(|s| s.parse::<u64>().ok());
        if let (Some(sigma), Some(day)) = (sigma, day) {
            self.day = day.wrapping_sub(1);
            self.new_evening(sigma.clamp(0.0, sigma_end()));
        }
    }
}

toy_kit::ios_shell!(Mayflies);

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Fantasmagorie",
            "Émile Cohl, Gaumont, Paris, 1908",
            "Cohl traced each drawing from the last over a lightbox, then printed it in negative: white lines on black.",
        ).at(2.35, 48.86)
        .see("Watch it at the Public Domain Review", "https://publicdomainreview.org/collection/emile-cohl-s-fantasmagorie-1908"),
        Exhibit::sound(
            "The cinema pianist",
            "Picture halls, around 1908",
            "A pianist in the hall played along to silent films, improvising to the screen.",
        ).at(2.35, 48.86)
        .see("Read about silent film music", "https://en.wikipedia.org/wiki/Silent_film"),
        Exhibit::real(
            "Palingenia longicauda, the Tisza mayfly",
            "Three years as a larva, a few hours as a winged adult",
            "Three years in the riverbed, then they rise together in June, mate, lay over the river and die by nightfall.",
        ).here()
        .see("Read the study", "https://journals.plos.org/plosone/article?id=10.1371/journal.pone.0031872"),
        Exhibit::place(
            "The Tisza at Nagykörű, Hungary",
            "Mid to late June, around sunset",
            "Stand on the bank on a warm evening: the 'Tisza blooming' rises along the middle river.",
        )
        .see("Read about Nagykörű", "https://en.wikipedia.org/wiki/Nagykörű"),
    ]
}
