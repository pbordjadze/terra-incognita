//! Giraffes (a working title): two giraffe bulls necking on the Maasai Mara, a duel for two people on one
//! phone. Each player has an end of the board and a bull standing on it, its long neck reaching over the
//! middle where the two necks meet (`duel.rs`). A swipe toward the other bull swings the neck, away leans
//! it back to dodge and wind up; a blow lands when the ossicones hit the other's neck, as hard as the skull
//! is heavy and the arc fast. Three good blows and a bull walks away; first to three rounds (`toy_kit::rounds`).
//! Alone, the other bull fights for itself, and before the first touch both do.
//!
//! Painted as Tingatinga painted (Dar es Salaam, from 1968): gloss bicycle enamel on hardboard, flat unmixed
//! tins laid one over another, black outlines, dots last (`enamel.wgsl`); its sound a Dar es Salaam dance
//! band of those years on tape (`sound.rs`).

pub mod canvas;
pub mod duel;
mod pack;
pub mod sound;
mod words;

use canvas::Canvas;
use duel::{Duel, Heard};
use sound::{Cue, Sound};
use toy_kit::rounds::{Event, Match, Outcome, Rules, Stage};
use toy_kit::seats::Seats;
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Haptic, Phase, PointerEvent, Synth, Toy};

/// Where it is: the Maasai Mara National Reserve, Kenya (lon, lat).
pub const PLACE: (f64, f64) = (35.1, -1.5);
/// The longest a round goes before the less hurt bull takes it (seconds).
const ROUND_MOST_S: f64 = 40.0;
/// The match's rules: the kit's duel, with time for the round's loser to walk off.
fn rules() -> Rules {
    Rules {
        point_pause: 2.4,
        ..Rules::duel()
    }
}

/// The quickest a bull's guitar plays its run (seconds a note).
const STEP_S: f64 = 0.035;

pub struct Giraffes {
    duel: Duel,
    seats: Seats,
    m: Match,
    canvas: Canvas,
    sound: Sound,
    t: f64,
    /// the stage at the last update, to see it change; how long the winner has stood
    stage: Stage,
    stood: f64,
    /// each bull's last guitar note (its clock)
    noted: [f64; 2],
    /// the scores as last seen, and when each last rose (the toy's clock): the new mark fills with a beat
    scores: [u32; 2],
    pub scored_at: [f64; 2],
    motion: bool,
    size: [u32; 2],
    ppp: f64,
}

impl Giraffes {
    /// Places by name: each half's middle, and its away and toward sides (for plans and the demo).
    pub fn anchors_named(&self) -> Vec<(String, [f64; 2])> {
        let mut a = Vec::new();
        let g = &self.duel.geom;
        let y = g.py + 0.4 * (g.deep - g.py);
        for (i, name) in ["near", "far"].iter().enumerate() {
            let s = self.seats.seat(i);
            a.push((name.to_string(), s.to_screen([g.across * 0.5, y])));
            a.push((format!("{name}-away"), s.to_screen([g.across * 0.12, y])));
            a.push((format!("{name}-toward"), s.to_screen([g.across * 0.9, y])));
        }
        a
    }

    fn lay_out(&mut self, ctx: &Ctx) {
        let pts = ctx.points();
        self.seats.resize(pts);
        self.duel.geom = duel::Geom::new(self.seats.seat(0).size());
        self.size = [ctx.width, ctx.height];
        self.ppp = ctx.ppp;
    }

    /// The match's news, heard and felt.
    fn hear_match(&mut self, ctx: &mut Ctx) {
        for e in self.m.take_events() {
            match e {
                Event::Started(_) => self.duel.new_round(),
                Event::Beat(_) => {
                    self.sound.cue(Cue::Beat);
                    ctx.feel(Haptic::Tick);
                }
                Event::Go => {
                    self.sound.cue(Cue::Go);
                    ctx.feel(Haptic::Soft);
                }
                Event::Point(_) => self.sound.cue(Cue::Point),
                Event::Won(_) => {
                    self.sound.cue(Cue::Won);
                    ctx.feel(Haptic::Thud);
                }
                _ => {}
            }
        }
    }

    /// The fight's news, heard and felt.
    fn hear_fight(&mut self, ctx: &mut Ctx) {
        // the phone buzzes for a blow only while someone is playing, not for the bulls fighting alone
        let felt = self.duel.bulls.iter().any(|b| b.held(self.t));
        let mut heard = std::mem::take(&mut self.duel.heard);
        for h in heard.drain(..) {
            match h {
                Heard::Step { by, step } => {
                    let by = by.min(1);
                    if self.t - self.noted[by] >= STEP_S {
                        self.noted[by] = self.t;
                        self.sound.cue(Cue::Step(by, step));
                    }
                }
                Heard::Blow { power, .. } => {
                    self.sound.cue(Cue::Blow(power as f32));
                    if felt {
                        ctx.feel(if power >= 1.0 {
                            Haptic::Thud
                        } else {
                            Haptic::Firm
                        });
                    }
                }
                Heard::Clash { power } => {
                    self.sound.cue(Cue::Clash(power as f32));
                    if felt {
                        ctx.feel(Haptic::Tick);
                    }
                }
                Heard::Gives { .. } => {}
            }
        }
    }

    /// The round's rules: blows count only while it is played (or while the bulls fight alone before the
    /// first touch); three and a bull gives up.
    fn referee(&mut self) {
        let stage = self.m.stage();
        self.duel.fighting = matches!(stage, Stage::Playing { .. } | Stage::Ready);
        match stage {
            Stage::Playing { for_s } => {
                if let Some(l) = self.duel.beaten() {
                    self.duel.give_up(l);
                    self.duel.crown(Some(1 - l));
                    self.m.point(Outcome::Seat(1 - l));
                } else if for_s > ROUND_MOST_S {
                    // the low-intensity rule: the bull that stands straighter (less hurt) takes it
                    let [a, b] = [self.duel.bulls[0].hurt, self.duel.bulls[1].hurt];
                    if (a - b).abs() < 0.25 {
                        self.m.point(Outcome::Draw);
                    } else {
                        let l = if a > b { 0 } else { 1 };
                        self.duel.give_up(l);
                        self.duel.crown(Some(1 - l));
                        self.m.point(Outcome::Seat(1 - l));
                    }
                }
            }
            Stage::Ready => {
                // alone before the first touch: a bull that has had enough walks off, and the two start again
                if let Some(l) = self.duel.beaten() {
                    self.duel.give_up(l);
                    self.duel.crown(Some(1 - l));
                }
                if self.duel.bulls.iter().any(|b| b.walk < -2.9) {
                    self.duel.new_round();
                }
            }
            _ => {}
        }
        self.stood = match stage {
            Stage::Won { for_s, .. } => for_s,
            Stage::Point { left, .. } => (self.m.rules().point_pause - left).max(0.0),
            _ => 0.0,
        };
        self.stage = stage;
        // a mark newly won fills with a beat
        for i in 0..2 {
            let now = self.m.scores().get(i).copied().unwrap_or(0);
            if now > self.scores[i] {
                self.scored_at[i] = self.t;
            }
            self.scores[i] = now;
        }
    }
}

impl Toy for Giraffes {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let seats = Seats::facing(2, ctx.points());
        let duel = Duel::new(seats.seat(0).size());
        Ok(Giraffes {
            duel,
            seats,
            m: Match::new(rules()),
            canvas: Canvas::new(
                &ctx.gpu,
                "giraffes-enamel",
                concat!(include_str!("enamel.wgsl"), include_str!("board.wgsl")),
            ),
            sound: Sound::default(),
            t: 0.0,
            stage: Stage::Ready,
            stood: 0.0,
            noted: [0.0; 2],
            scores: [0; 2],
            scored_at: [f64::NEG_INFINITY; 2],
            motion: !ctx.reduce_motion,
            size: [ctx.width, ctx.height],
            ppp: ctx.ppp,
        })
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.canvas.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.lay_out(ctx);
        self.seats.lift_all();
        for b in &mut self.duel.bulls {
            b.finger = None;
        }
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.motion = !ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let Some(i) = self.seats.finger(&e) else {
            return;
        };
        let i = i.min(1);
        let seat = *self.seats.seat(i);
        let local = seat.to_local([e.x, e.y]);
        match e.phase {
            Phase::Down => {
                if self.m.touch(e.t) {
                    ctx.feel(Haptic::Tick);
                }
                self.duel.bulls[i].finger = Some(e.id);
                self.duel.steer(i, local, e.t);
            }
            Phase::Move => {
                if self.duel.bulls[i].finger == Some(e.id) {
                    self.duel.steer(i, local, e.t);
                }
            }
            Phase::Up | Phase::Cancel => {
                let b = &mut self.duel.bulls[i];
                if b.finger == Some(e.id) {
                    b.finger = None;
                    b.held_at = if e.t.is_finite() { e.t } else { self.t };
                }
            }
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        if t.is_finite() {
            self.t = t;
        }
        self.m.update(self.t);
        self.hear_match(ctx);
        self.referee();
        let seats = [*self.seats.seat(0), *self.seats.seat(1)];
        self.duel.step([&seats[0], &seats[1]], dt, self.t);
        self.hear_fight(ctx);
        let busy = self.duel.bulls.iter().map(|b| b.om.abs()).sum::<f64>() / 8.0;
        self.sound
            .set(busy as f32, matches!(self.stage, Stage::Playing { .. }));
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let data = pack::pack(self, ctx);
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.canvas.render(&ctx.gpu, &mut enc, target, &data);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        let on: String = self
            .duel
            .on
            .iter()
            .map(|&o| if o { '1' } else { '0' })
            .collect();
        Some(format!("g1|{on}|{}", self.m.save()))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let mut parts = saved.splitn(3, '|');
        if parts.next() != Some("g1") {
            return;
        }
        if let Some(on) = parts.next() {
            if on.len() == self.duel.on.len() && on.chars().all(|c| c == '0' || c == '1') {
                for (r, c) in self.duel.on.iter_mut().zip(on.chars()) {
                    *r = c == '1';
                }
            }
        }
        if let Some(m) = parts.next().and_then(Match::restored) {
            if m.players() == 2 {
                self.m = m;
                for (i, sc) in self.scores.iter_mut().enumerate() {
                    *sc = self.m.scores().get(i).copied().unwrap_or(0);
                }
            }
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        self.anchors_named()
    }

    fn buttons(&self, _ctx: &Ctx) -> Vec<(String, [f64; 2])> {
        let mid = self
            .seats
            .seat(0)
            .to_screen([self.duel.geom.across * 0.5, self.duel.geom.deep]);
        vec![(format!("Giraffes necking, {}", self.m.say()), mid)]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        words::demo(self)
    }

    fn style(&self) -> Option<info::Style> {
        Some(words::style())
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(words::rules())
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        words::museum()
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&duel::RULES, &self.duel.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(r) = self.duel.on.get_mut(i) {
            *r = on;
        }
    }
}

toy_kit::ios_shell!(Giraffes);
