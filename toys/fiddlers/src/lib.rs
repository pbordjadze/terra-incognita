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
#[cfg(test)]
mod round_tests;
pub mod separation;
pub mod sound;

use beach::{Beach, Said};
use game::{Event, Match, Outcome, Seats, Stage, Tide, ROUND_S, WON_PAUSE};
use picture::{Tally, View};
use separation::Camera;
use sound::{Ears, Sound};
use std::sync::Arc;
use toy_kit::chrome::Haptic;
use toy_kit::info::{Demo, Exhibit, Stroke, Style};
use toy_kit::switches::Switch;
use toy_kit::{Ctx, Phase as Touch, PointerEvent, Synth, Toy};

/// East Point Reserve, Darwin (lon, lat; the study site as the papers give it, 12°24′32″ S, 130°49′50″ E).
pub const PLACE: (f64, f64) = (130.8306, -12.4089);
/// After a round, the winner's moment lasts this long before the tide goes out and the beach plays itself.
pub const AFTER_S: f64 = 13.0;
/// How close the camera comes in on the winner.
const ZOOM: f32 = 2.8;
const SEED: u32 = 0x00DA_4817;
/// A tap waves the claw when it lifts: down and up within this long (seconds), and moved less than
/// `TAP_U` carapace widths. A finger held down, or stroked across the mud, only touches the crab: holding or
/// swiping is not waving at the right moment.
const TAP_S: f64 = 0.35;
const TAP_U: f32 = 0.7;

#[derive(serde::Serialize, serde::Deserialize)]
struct Saved {
    on: [bool; 3],
}

pub struct Fiddlers {
    beach: Beach,
    seats: Seats,
    game: Match,
    score: Tide,
    cam: Camera,
    ears: Arc<Ears>,
    size_pt: [f32; 2],
    ppp: f32,
    t: f64,
    tide: f32,
    /// When the last round ended (the toy's clock) and its winner, until the tide goes out again.
    ended: Option<(f64, Option<usize>)>,
    shown: f32,
    /// The fingers down that may yet be taps: id, seat, when and where they came down.
    taps: Vec<(u64, usize, f64, [f64; 2])>,
}

/// The beach for a screen of `size` points and its seats, as the toy lays it out (pub for `examples/party.rs`).
pub fn beach_for(size: [f32; 2], seats: &Seats, on: [bool; 3]) -> Beach {
    let homes: Vec<_> = seats.iter().map(|s| game::home(s, 0.0)).collect();
    let females = if size[0].min(size[1]) >= 600.0 { 5 } else { 4 };
    let mut b = Beach::new(size, &homes, females, SEED);
    b.on = on;
    // three seconds of the beach already waving before the first frame, so it opens in step
    for _ in 0..180 {
        b.step(1.0 / 60.0);
    }
    b.said.clear();
    b
}

fn ease(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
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
        let n = game::seat_count(size);
        self.seats = Seats::facing(n, [size[0] as f64, size[1] as f64]);
        let fresh = beach_for(size, &self.seats, self.beach.on);
        let old = std::mem::replace(&mut self.beach, fresh);
        if self.game.players() == n {
            // the same seats and score: the beach's own count and its hush go on too, so the margin a seat
            // must clear stays the beach's (a male past the new beach's count has none to carry)
            for (v, o) in self.beach.visits.iter_mut().zip(&old.visits) {
                *v = *o;
            }
            self.beach.last_wave = self.beach.t - old.hush();
        } else {
            // a screen with other seats: a new match, the beach playing itself
            self.game = Match::new(game::rules(n));
            self.score = Tide::new(n);
            self.ended = None;
        }
        self.beach.set_humans(&self.score.human);
        if let Some((_, w)) = self.ended {
            let c = w.and_then(|w| self.beach.seat_male(w));
            self.beach.flood(c);
        }
        for s in 0..n.min(sound::SEATS) {
            let p = self.seat_point(s);
            self.ears.pans[s].set(((p[0] / size[0]) * 2.0 - 1.0) * 0.8);
        }
    }

    fn seat_point(&self, s: usize) -> [f32; 2] {
        self.beach.seat_male(s).map_or_else(
            || game::home(self.seats.seat(s), 0.0).0,
            |m| self.beach.males[m].pos,
        )
    }

    fn hear(&mut self, ctx: &mut Ctx) {
        let said = std::mem::take(&mut self.beach.said);
        for s in &said {
            match *s {
                Said::Wave { male, lead, fidget } => match self.beach.males[male].seat {
                    Some(seat) if seat < sound::SEATS => {
                        self.ears.waves[seat].add(1.0);
                        if fidget {
                            self.ears.fidgets[seat].add(1.0);
                        }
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
                    match seat {
                        Some(s) if s < sound::SEATS => {
                            if self.game.playing() {
                                self.score.visit(s, self.t);
                            }
                            self.ears.visits[s].add(1.0);
                            if self.score.human.get(s).copied().unwrap_or(false) {
                                ctx.feel(Haptic::Firm);
                            }
                        }
                        _ => self.ears.beach_visits.add(1.0),
                    }
                }
                Said::OutOfStep { male } => {
                    // a crab waved out of step: she turns away, one of his marks is smoothed over, and his
                    // glass is only tapped
                    if let Some(seat) = self.beach.males[male].seat.filter(|&s| s < sound::SEATS) {
                        if self.game.playing() {
                            self.score.unvisit(seat);
                        }
                        self.ears.early[seat].add(1.0);
                        ctx.feel(Haptic::Thud);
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

    /// Seconds since the round ended, while its moment lasts.
    fn since_end(&self) -> Option<f32> {
        self.ended.map(|(t, _)| (self.t - t).max(0.0) as f32)
    }

    /// The water: out in a round until its last seconds, rising over them, in once it is over.
    fn tide_goal(&self) -> f32 {
        if let Some(e) = self.since_end() {
            return 0.32 + 0.68 * ease(e / 7.0);
        }
        if self.game.playing() {
            let e = self.game.round_time() as f32;
            return 0.32 * ease((e - (ROUND_S as f32 - 14.0)) / 14.0);
        }
        0.0
    }

    /// The camera: closing in on the winner as the water comes, and back out before the ebb.
    fn view(&self) -> View {
        let mid = [self.size_pt[0] * 0.5, self.size_pt[1] * 0.5];
        let whole = View { c: mid, z: 1.0 };
        let (Some(e), Some((_, Some(w)))) = (self.since_end(), self.ended) else {
            return whole;
        };
        let Some(m) = self.beach.seat_male(w) else {
            return whole;
        };
        let k = ease((e - 1.2) / 2.2) * (1.0 - ease((e - 10.8) / 1.8));
        let p = self.beach.males[m].at(self.beach.u);
        View {
            c: [mid[0] + (p[0] - mid[0]) * k, mid[1] + (p[1] - mid[1]) * k],
            z: 1.0 + (ZOOM - 1.0) * k,
        }
    }

    /// The round's clock: its end when the tide's time is up (the most visited seat wins), the ebb when the
    /// winner's moment is over.
    fn run_round(&mut self) {
        if self.game.playing() && self.game.round_time() >= ROUND_S {
            let (beach_best, beach_male) = self.beach.beach_best();
            let w = self.score.winner(beach_best);
            match w {
                Some(w) => {
                    self.game.point(Outcome::Seat(w));
                    self.ears.won_seat.set(w as f32);
                    self.ears.won.add(self.score.visits[w] as f32);
                }
                // the beach's own crab had as many: she stays with him, the match goes back to waiting
                None => {
                    self.game.point(Outcome::Draw);
                    self.game.restart();
                }
            }
            self.ended = Some((self.t, w));
            let chosen = w.and_then(|s| self.beach.seat_male(s)).or(beach_male);
            self.beach.flood(chosen);
        }
        if self.since_end().is_some_and(|e| e as f64 >= AFTER_S) {
            self.ended = None;
            self.game.restart();
            self.beach.ebb();
            self.score.human.iter_mut().for_each(|h| *h = false);
            self.beach.set_humans(&self.score.human);
        }
        for ev in self.game.take_events() {
            if ev == Event::Go {
                // the next low tide: the water goes out, everyone comes up
                if self.ended.take().is_some() {
                    self.beach.ebb();
                }
                self.score.clear(self.t);
                self.beach.clear_visits();
                self.beach.set_humans(&self.score.human);
            }
        }
    }

    /// A finger down in `seat`: the round started if it was waiting, the seat claimed, a ring of its colour
    /// in the mud; the claw waves when it lifts, if it was a tap.
    fn touch_down(&mut self, ctx: &mut Ctx, seat: usize, e: &PointerEvent) {
        if self.since_end().is_some_and(|e| (e as f64) < WON_PAUSE) {
            // the round's result stands a moment whoever won, the beach's crab too: a finger still down
            // as the water comes doesn't start the next one
            return;
        }
        let was = self.game.stage();
        self.game.touch(self.t);
        // a touch that started the round (or the next) runs its Go at once, so it claims its seat in it
        self.run_round();
        if !self.game.playing() {
            // the winner stands: fingers still tapping as the round ends don't cut it short
            return;
        }
        if matches!(was, Stage::Ready | Stage::Won { .. }) {
            ctx.feel(Haptic::Soft);
        }
        self.score.claim(seat);
        self.beach.set_humans(&self.score.human);
        self.beach.poke_seat(seat);
        self.taps.retain(|f| f.0 != e.id);
        if self.taps.len() < 32 {
            self.taps.push((e.id, seat, self.t, [e.x, e.y]));
        }
    }

    /// The scene's picture for the camera's next drawing, when one is due.
    fn take(&mut self) {
        let Some(d) = self.cam.due(self.t) else {
            return;
        };
        let reach: Vec<f32> = (0..self.seats.len())
            .map(|s| {
                let seat = self.seats.seat(s);
                let m = self.beach.seat_male(s).map(|m| &self.beach.males[m]);
                m.map_or(f32::INFINITY, |m| {
                    let q = seat.to_local([m.pos[0] as f64, m.pos[1] as f64]);
                    (q[1] as f32 - 0.95 * self.beach.u * m.scale).max(self.beach.u)
                })
            })
            .collect();
        let tally = Tally {
            seats: &self.seats,
            visits: &self.score.visits,
            human: &self.score.human,
            reach: &reach,
            shown: self.shown,
            winner: self.ended.and_then(|e| e.1),
            since_end: self.since_end(),
        };
        let view = self.view();
        let (beach, ppp, tide) = (&self.beach, self.ppp, self.tide);
        self.cam.slot(d).take(beach, &tally, ppp, tide, view);
    }
}

impl Toy for Fiddlers {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let ears = Arc::new(Ears::default());
        let size = [1.0, 1.0];
        let mut toy = Fiddlers {
            beach: Beach::new(size, &[], 0, SEED),
            seats: Seats::facing(1, [1.0, 1.0]),
            game: Match::new(game::rules(1)),
            score: Tide::new(1),
            cam: Camera::new(&ctx.gpu, [ctx.width, ctx.height], ctx.ppp as f32),
            ears,
            size_pt: size,
            ppp: 1.0,
            t: 0.0,
            tide: 0.0,
            ended: None,
            shown: 0.0,
            taps: Vec::new(),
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
        let Some(seat) = self.seats.finger(&e) else {
            return;
        };
        if seat >= self.score.human.len() {
            return;
        }
        match e.phase {
            Touch::Down => self.touch_down(ctx, seat, &e),
            Touch::Move => {
                let far = (TAP_U * self.beach.u) as f64;
                self.taps
                    .retain(|&(id, _, _, p)| id != e.id || (e.x - p[0]).hypot(e.y - p[1]) <= far);
            }
            Touch::Up => {
                let Some(k) = self.taps.iter().position(|f| f.0 == e.id) else {
                    return;
                };
                let (_, seat, t0, _) = self.taps.swap_remove(k);
                if self.t - t0 <= TAP_S && self.game.playing() && self.beach.wave_seat(seat) {
                    ctx.feel(Haptic::Tick);
                }
            }
            Touch::Cancel => self.taps.retain(|f| f.0 != e.id),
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
        self.run_round();
        self.hear(ctx);
        let goal = self.tide_goal();
        let rate = if goal < self.tide { 1.2 } else { 4.0 };
        self.tide += (goal - self.tide) * (dt as f32 * rate).min(1.0);
        self.ears.tide.set(self.tide);
        let lead = self.score.leader().map_or(-1.0, |s| s as f32);
        self.ears.leader.set(lead);
        let show = if self.game.playing() || self.ended.is_some() {
            1.0
        } else {
            0.0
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
            "Fiddler crabs at low tide. Tap your crab as its ring closes.",
            vec![Stroke::tap(0.4, p), Stroke::tap(2.2, p)],
        ))
    }

    fn rules(&self) -> Option<toy_kit::info::Rules> {
        Some(toy_kit::info::Rules::lines(&[
            "Fiddler crabs on the mud at East Point, Darwin, at low tide. Why do they wave together?",
            "Each wants to be first. A female walks to the male who waves first after a quiet moment, and his neighbours join in. The rules are above.",
            "The painted crab in front of you is yours. When the ring closes on him, tap to wave first. Too soon, and she turns away. Most visits wins, if well ahead of the beach's own crabs.",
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
        crate::museum()
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&beach::RULES, &self.beach.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        self.beach.set(i, on);
    }

    fn paused(&mut self) {
        self.seats.lift_all();
        self.taps.clear();
    }
}

toy_kit::ios_shell!(Fiddlers);

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<Exhibit> {
    vec![
        Exhibit::look(
            "Three-colour separation",
            "Arthur and Corinne Cantrill, Melbourne, from 1976",
            "One scene shot three times on black-and-white film, through red, green and blue, and printed together. What moved comes out in colour.",
        )
        .at(144.96, -37.81)
        .see("Read about it", "https://s8cinema.com/en/2022/06/02/carte-blanche-arsenal-berlin-the-cantrills-and-three-colour-separation/"),
        Exhibit::sound(
            "Arthur Cantrill's soundtracks",
            "Chromatic Mysteries: soundtracks 1963 to 2009",
            "Environmental sound, bird calls and bowed glass, made to fit the finished pictures.",
        )
        .at(144.96, -37.81)
        .see("Read a review", "https://www.cyclicdefrost.com/2010/10/arthur-cantrill-%e2%80%93-chromatic-mysteries-soundtracks-1963-2009-shame-file-music/"),
        Exhibit::real(
            "Experiments with robots explain synchronized courtship in fiddler crabs",
            "Reaney, Sims, Sims, Jennions and Backwell, Current Biology, 2008",
            "Females did not choose the males waving together. They chose the one who waved first.",
        )
        .at(130.82, -12.41)
        .see("Read the paper's record", "https://openresearch-repository.anu.edu.au/items/adc91790-2bfc-42cf-9b4d-93f8f6567c41"),
        Exhibit::place(
            "East Point Reserve, Darwin",
            "On the mudflat at low tide, best at the neap tides",
            "The studies were done here at low tide, during the neap tides.",
        )
        .here()
        .see("Read a study from the reserve", "https://pmc.ncbi.nlm.nih.gov/articles/PMC4909207"),
    ]
}
