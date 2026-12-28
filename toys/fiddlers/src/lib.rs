//! Fiddlers (a working title): the mud at East Point, Darwin, at low tide, fiddler crabs (*Austruca
//! mjoebergi*) at their burrows waving their big yellow claws, and females walking among them. A female goes
//! to the male who waves first after a quiet moment, so every male tries to lead and his neighbours join in
//! the moment they see him, and the beach falls into bursts of waves together (`beach.rs`). A party game for
//! as many as sit round the phone or iPad: each player has the crab in front of them, a tap waves its claw,
//! and the females' visits are pressed into the mud at their edge (`game.rs`). A round is one low tide, about
//! a minute; then the water comes back, everyone goes down, and the last female goes into the burrow of the
//! male with the most visits and he follows her in. No one playing, the beach plays itself.
//!
//! Shot as Arthur and Corinne Cantrill shot their three-colour separations: three exposures on
//! black-and-white negative through red, green and blue filters, each at its own moment, printed together
//! (`separation.rs`, `print.wgsl`), so a claw that moved flares in colour; its sound in the manner of Arthur
//! Cantrill's soundtracks (`sound.rs`).

pub mod beach;
pub mod game;
pub mod picture;
pub mod separation;
pub mod sound;

use beach::{Beach, Said};
use game::{Event, Match, Phase, Rules, Seats};
use picture::Tally;
use separation::Camera;
use sound::{Ears, Sound};
use std::sync::Arc;
use toy_kit::chrome::Haptic;
use toy_kit::info::{Demo, Exhibit, Stroke, Style};
use toy_kit::switches::Switch;
use toy_kit::{Ctx, Phase as Touch, PointerEvent, Synth, Toy};

/// East Point Reserve, Darwin (lon, lat; the study site as the papers give it, 12°24′32″ S, 130°49′50″ E).
pub const PLACE: (f64, f64) = (130.8306, -12.4089);
/// A round: one low tide (seconds).
pub const ROUND_S: f64 = 60.0;
/// After a round, the tide stays in this long before the beach goes back to playing itself.
const AFTER_S: f64 = 14.0;
const SEED: u32 = 0x00DA_4817;

#[derive(serde::Serialize, serde::Deserialize)]
struct Saved {
    on: [bool; 3],
}

pub struct Fiddlers {
    beach: Beach,
    seats: Seats,
    game: Match,
    cam: Camera,
    ears: Arc<Ears>,
    size_pt: [f32; 2],
    ppp: f32,
    t: f64,
    tide: f32,
    phase: Phase,
    shown: f32,
}

fn seat_count(size: [f32; 2]) -> usize {
    if size[0].min(size[1]) >= 600.0 {
        6
    } else {
        4
    }
}

fn beach_for(size: [f32; 2], seats: &Seats, on: [bool; 3]) -> Beach {
    let homes: Vec<_> = (0..seats.len())
        .map(|i| (seats.seats[i].home, seats.inward(i)))
        .collect();
    let females = if size[0].min(size[1]) >= 600.0 { 3 } else { 2 };
    let mut b = Beach::new(size, &homes, females, SEED);
    b.on = on;
    // three seconds of the beach already waving before the first frame, so it opens in step
    for _ in 0..180 {
        b.step(1.0 / 60.0);
    }
    b.said.clear();
    b
}

impl Fiddlers {
    fn layout(&mut self, ctx: &Ctx) {
        let size = [
            (ctx.width as f64 / ctx.ppp.max(0.1)) as f32,
            (ctx.height as f64 / ctx.ppp.max(0.1)) as f32,
        ];
        let size = [size[0].max(1.0), size[1].max(1.0)];
        self.size_pt = size;
        self.ppp = ctx.ppp.max(0.1) as f32;
        let n = seat_count(size);
        self.seats = Seats::facing(n, size);
        self.beach = beach_for(size, &self.seats, self.beach.on);
        self.game.mend(n, self.t);
        self.beach.set_humans(&self.game.human);
        if self.game.phase == Phase::Won {
            let c = self.game.winner.and_then(|w| self.beach.seat_male(w));
            self.beach.flood(c);
        }
        for s in 0..n.min(sound::SEATS) {
            let p = self.seats.seats[s].home;
            self.ears.pans[s].set(((p[0] / size[0]) * 2.0 - 1.0) * 0.8);
        }
    }

    fn seat_point(&self, s: usize) -> [f32; 2] {
        self.beach
            .seat_male(s)
            .map_or(self.seats.seats[s].home, |m| self.beach.males[m].pos)
    }

    fn hear(&mut self, ctx: &mut Ctx) {
        let said = std::mem::take(&mut self.beach.said);
        for s in &said {
            match *s {
                Said::Wave { male, lead } => match self.beach.males[male].seat {
                    Some(seat) if seat < sound::SEATS => {
                        self.ears.waves[seat].add(1.0);
                        if lead {
                            self.ears.leads[seat].add(1.0);
                        }
                    }
                    _ => {
                        self.ears.beach_waves.add(1.0);
                        if lead {
                            self.ears.beach_leads.add(1.0);
                        }
                    }
                },
                Said::Visit { male } => {
                    let seat = self.beach.males[male].seat;
                    self.game.point(seat, self.t);
                    match seat {
                        Some(s) if s < sound::SEATS => {
                            self.ears.visits[s].add(1.0);
                            if self.game.human.get(s).copied().unwrap_or(false) {
                                ctx.feel(Haptic::Firm);
                            }
                        }
                        _ => self.ears.beach_visits.add(1.0),
                    }
                }
                Said::Sealed { male } => {
                    let seat = self.beach.males[male].seat.map_or(-1.0, |s| s as f32);
                    self.ears.sealed_seat.set(seat);
                    self.ears.sealed.add(1.0);
                    ctx.feel(Haptic::Thud);
                }
            }
        }
        self.beach.said = said;
        self.beach.said.clear();
    }

    /// The water: out in a round until its last seconds, rising over them, in once it is won.
    fn tide_goal(&self) -> f32 {
        match self.game.phase {
            Phase::Playing | Phase::Countdown => {
                let e = self.game.elapsed(self.t) as f32;
                let s = ((e - 42.0) / 18.0).clamp(0.0, 1.0);
                0.32 * s * s * (3.0 - 2.0 * s)
            }
            Phase::Won => {
                let s = (self.game.elapsed(self.t) as f32 / 8.0).clamp(0.0, 1.0);
                0.32 + 0.68 * s * s * (3.0 - 2.0 * s)
            }
            Phase::Ready => 0.0,
        }
    }
}

impl Fiddlers {
    /// The scene's picture for the camera's next drawing, when one is due.
    fn take(&mut self) {
        let Some(d) = self.cam.due(self.t) else {
            return;
        };
        let tally = Tally {
            seats: &self.seats,
            scores: self.game.scores(),
            shown: self.shown,
            winner: if self.game.phase == Phase::Won {
                self.game.winner
            } else {
                None
            },
        };
        let (beach, ppp, tide) = (&self.beach, self.ppp, self.tide);
        self.cam.slot(d).take(beach, &tally, ppp, tide);
    }
}

impl Toy for Fiddlers {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let ears = Arc::new(Ears::default());
        let size = [1.0, 1.0];
        let seats = Seats::facing(1, size);
        let mut toy = Fiddlers {
            beach: Beach::new(size, &[], 0, SEED),
            seats,
            game: Match::new(Rules {
                players: 1,
                seconds: ROUND_S,
                countdown: 0.0,
                point_pause: AFTER_S,
            }),
            cam: Camera::new(&ctx.gpu, [ctx.width, ctx.height], ctx.ppp as f32),
            ears,
            size_pt: size,
            ppp: 1.0,
            t: 0.0,
            tide: 0.0,
            phase: Phase::Ready,
            shown: 0.0,
        };
        toy.cam.steady = ctx.reduce_motion;
        toy.layout(ctx);
        Ok(toy)
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.cam.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.cam
            .resize(&ctx.gpu, [ctx.width, ctx.height], ctx.ppp as f32);
        self.layout(ctx);
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.cam.steady = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let pts: Vec<[f32; 2]> = (0..self.seats.len()).map(|s| self.seat_point(s)).collect();
        let Some(seat) = self.seats.finger(&e, &|s| pts[s]) else {
            return;
        };
        if e.phase != Touch::Down {
            return;
        }
        let was = self.game.phase;
        let restarted = self.game.touch(seat, self.t);
        if was == Phase::Won && !restarted {
            return;
        }
        self.beach.set_humans(&self.game.human);
        if restarted && was == Phase::Won {
            // the next low tide: the water goes out, everyone comes up
            self.beach.ebb();
            self.tide = self.tide.min(0.6);
            ctx.feel(Haptic::Soft);
            return;
        }
        if self.beach.wave_seat(seat) {
            ctx.feel(Haptic::Tick);
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        self.t = if t.is_finite() { t } else { self.t + dt };
        self.beach.step(dt as f32);
        self.game.update(self.t);
        for ev in self.game.take_events() {
            if let Event::Won(w) = ev {
                let chosen = w.and_then(|s| self.beach.seat_male(s));
                self.beach.flood(chosen);
            }
        }
        if self.phase == Phase::Won && self.game.phase == Phase::Ready {
            self.beach.ebb();
            self.beach.set_humans(&self.game.human);
        }
        self.phase = self.game.phase;
        self.hear(ctx);
        let goal = self.tide_goal();
        let rate = if goal < self.tide { 1.2 } else { 4.0 };
        self.tide += (goal - self.tide) * (dt as f32 * rate).min(1.0);
        self.ears.tide.set(self.tide);
        let show = if self.game.phase == Phase::Ready {
            0.0
        } else {
            1.0
        };
        self.shown += (show - self.shown) * (dt as f32 * 3.0).min(1.0);
        self.take();
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        self.cam.expose(&ctx.gpu);
        let d = self.cam.drawing();
        self.cam.print(&ctx.gpu, target, d);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(Box::new(Sound::new(self.ears.clone())))
    }

    fn save(&self) -> Option<String> {
        serde_json::to_string(&Saved { on: self.beach.on }).ok()
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        if let Ok(s) = serde_json::from_str::<Saved>(saved) {
            self.beach.on = s.on;
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let mut a: Vec<(String, [f64; 2])> = (0..self.seats.len())
            .map(|s| {
                let p = self.seat_point(s);
                (format!("seat {s}"), [p[0] as f64, p[1] as f64])
            })
            .collect();
        a.push((
            "middle".into(),
            [self.size_pt[0] as f64 * 0.5, self.size_pt[1] as f64 * 0.5],
        ));
        a
    }

    fn demo(&self, _ctx: &Ctx) -> Option<Demo> {
        let p = self.seat_point(0);
        let p = [p[0] as f64, p[1] as f64];
        Some(Demo::new(
            "Fiddler crabs at low tide. Tap to wave your crab's claw.",
            vec![Stroke::tap(0.4, p), Stroke::tap(2.2, p)],
        ))
    }

    fn rules(&self) -> Option<toy_kit::info::Rules> {
        Some(toy_kit::info::Rules::lines(&[
            "Fiddler crabs on the mud at East Point, Darwin, at low tide. Why do they wave together?",
            "Each wants to be first. A female walks to the male who waves first after a quiet moment, and his neighbours join in. The rules are above.",
            "The crab in front of you is yours. Tap to wave. Her visits are marked at your edge; most when the tide comes back wins.",
        ]))
    }

    fn style(&self) -> Option<Style> {
        Some(Style {
            name: "the three-colour separation films",
            maker: "Arthur and Corinne Cantrill",
            place: "Melbourne",
            year: 1976,
        })
    }

    fn museum(&self) -> Vec<Exhibit> {
        vec![
            Exhibit::look(
                "Three-colour separation",
                "Arthur and Corinne Cantrill, Melbourne, from 1976",
                "One scene shot three times on black-and-white film, through red, green and blue, and printed together. What moved comes out in colour.",
            )
            .see("Read about it", "https://s8cinema.com/en/2022/06/02/carte-blanche-arsenal-berlin-the-cantrills-and-three-colour-separation/"),
            Exhibit::sound(
                "Arthur Cantrill's soundtracks",
                "Chromatic Mysteries: soundtracks 1963 to 2009",
                "Environmental sound, bird calls and bowed glass, made to fit the finished pictures.",
            )
            .see("Read a review", "https://www.cyclicdefrost.com/2010/10/arthur-cantrill-%e2%80%93-chromatic-mysteries-soundtracks-1963-2009-shame-file-music/"),
            Exhibit::real(
                "Experiments with robots explain synchronized courtship in fiddler crabs",
                "Reaney, Sims, Sims, Jennions and Backwell, Current Biology, 2008",
                "Females did not choose the males waving together. They chose the one who waved first.",
            )
            .see("Read the paper's record", "https://openresearch-repository.anu.edu.au/items/adc91790-2bfc-42cf-9b4d-93f8f6567c41"),
            Exhibit::place(
                "East Point Reserve, Darwin",
                "On the mudflat at low tide, best at the neap tides",
                "The studies were done here at low tide, during the neap tides.",
            )
            .see("Read a study from the reserve", "https://pmc.ncbi.nlm.nih.gov/articles/PMC4909207"),
        ]
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&beach::RULES, &self.beach.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        self.beach.set(i, on);
    }

    fn paused(&mut self) {
        self.seats.lift_all();
    }
}

toy_kit::ios_shell!(Fiddlers);
