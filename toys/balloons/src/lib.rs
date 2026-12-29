//! The Albuquerque Box (a working title): Balloon Fiesta Park, Albuquerque, on an October dawn, seen from
//! the side looking east to the Sandias. The cold air low in the valley drains south while the wind above
//! it blows north, so a balloon steers by height alone (`flight.rs`). A round is one morning's approach to
//! the key on top of a pole: the phone tilted forward burns, tilted back vents, and the envelope answers
//! late, as hot air does (`tilt.rs` measures it from how the phone is held); a dotted line ahead of the
//! basket shows at once where the burner is taking it. Passed between people (`turns.rs`: the last
//! balloon drifts off, the next colour's is filled on its tether), each round's result stays in its
//! colour (`marks.rs`): its last approach in crayon, a cross where it came nearest the key, or a pennant
//! on the pole and a small sun as high as the sun was when it took it. Left untouched, a balloon cools
//! and sets down short of the pole, and scores nothing.
//! Drawn as the Hubleys drew Moonbird (`paper.rs`); its sound a taped jazz group and the burner
//! (`sound.rs`).

pub mod draw;
pub mod flight;
mod marks;
pub mod paper;
mod sound;
pub mod tilt;
mod turns;
pub mod valley;
mod words;

use draw::{Brush, Look, Parts, View, PLAYERS};
use flight::{Event, Round, RULES};
use marks::Mark;
use std::sync::Arc;
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Haptic, Phase, PointerEvent, Toy};

/// Where it is: Balloon Fiesta Park, Albuquerque, New Mexico (lon, lat).
pub const PLACE: (f64, f64) = (-106.594, 35.196);

/// A tilt this far from where the last morning ended starts the next.
const TILT_STARTS: f64 = 8.0;
/// A finger dragged this far down pulls the vent instead of the burner (points).
const VENT_DRAG: f64 = 36.0;
/// After a round: how long it shows before a touch or a tilt starts the next, and before the next
/// starts by itself.
const SHOWN: f64 = 1.2;
const ALONE: f64 = 7.0;
/// The demo's ghost finger's ids (toy-kit info.rs): it burns as a finger does, but flies no one's turn.
const GHOST: u64 = 1 << 48;

pub struct Balloons {
    paper: paper::Paper,
    valley: valley::Valley,
    round: Round,
    marks: [Option<Mark>; 4],
    /// Whose turn is next (a colour).
    next: usize,
    on: [bool; 2],
    fingers: Vec<(u64, [f64; 2], [f64; 2])>,
    tilt: tilt::Tilt,
    end_pitch: Option<f64>,
    poked: bool,
    /// A touch or a tilt asked for the next morning before it could start: it starts as soon as it can.
    asked: bool,
    /// The burner and the vent asked for this frame, and the pilot's reading of where they lead.
    ask: (f64, f64),
    ahead: [[f32; 2]; flight::FORECAST],
    /// The morning just flown, drifting off, and how full the flying balloon is (it may have been let go
    /// before its crew had quite filled it).
    leaving: Option<turns::Leaving>,
    full: f32,
    mornings: u32,
    events: Vec<Event>,
    dawn: f64,
    sway: f64,
    t: f64,
    origin: Option<f64>,
    size_pt: [f64; 2],
    ears: Arc<sound::Ears>,
}

impl Balloons {
    fn new_round(&mut self, human: bool) {
        self.mornings = self.mornings.wrapping_add(1);
        if !self.round.flying() {
            let (look, _) = self.player_look();
            self.full = turns::filled(self.since_end());
            self.leaving = Some(turns::Leaving {
                b: self.round.b,
                look,
                age: 0.0,
                landed: self.landed().then(|| self.since_end()),
            });
        }
        let aim = (draw::hash(self.mornings, 7) as f64 - 0.5) * 16.0;
        self.round = Round::new(aim);
        if human {
            self.round.owner = Some(self.next);
        }
        self.tilt.start();
        self.end_pitch = None;
        self.asked = false;
        self.ears.start.add(1.0);
    }

    /// Whether this morning ended with the balloon set down in the grass.
    fn landed(&self) -> bool {
        self.round.end.is_some_and(|e| e.1 == flight::End::Landed)
    }

    /// Seconds since the morning ended (0 while it is flown).
    fn since_end(&self) -> f64 {
        self.round.end.map_or(0.0, |e| self.round.t - e.0)
    }

    /// The burner and the vent from the phone's tilt and the fingers, whether anyone is flying, and
    /// whether the demo's ghost finger is.
    fn controls(&mut self, gravity: Option<[f64; 3]>, dt: f64) -> (f64, f64, bool, bool) {
        let mut ghost = false;
        let ask = self.tilt.step(gravity, dt, self.round.owner.is_none());
        let (mut burn, mut vent, mut human) = (ask.burn, ask.vent, ask.flying);
        for f in &self.fingers {
            if f.0 >= GHOST {
                ghost = true;
            } else {
                human = true;
            }
            if f.2[1] - f.1[1] > VENT_DRAG {
                vent = 1.0;
                burn = 0.0;
            } else {
                burn = 1.0;
            }
        }
        (burn, vent, human, ghost)
    }

    fn fly(&mut self, ctx: &mut Ctx, dt: f64) {
        let (burn, vent, human, ghost) = self.controls(ctx.sensors.gravity, dt);
        if self.round.flying() {
            if self.round.owner.is_none() && human {
                self.round.owner = Some(self.next);
            }
            let (b, v) = if self.round.owner.is_some() || ghost {
                (burn, vent)
            } else {
                self.round.autopilot(&self.on)
            };
            self.ask = (b, v);
            self.round.forecast(b, v, &self.on, &mut self.ahead);
            self.events.clear();
            self.round.step(dt, b, v, &self.on, &mut self.events);
            if !self.round.flying() {
                self.ended();
            }
        } else {
            self.events.clear();
            self.round.step(dt, 0.0, 0.0, &self.on, &mut self.events);
            let since = self.since_end();
            // the next balloon's crew blasts its burner while a finger is down, at once
            self.ask = (if self.fingers.is_empty() { 0.0 } else { 1.0 }, 0.0);
            let tilted = match (self.tilt.pitch, self.end_pitch) {
                (Some(p), Some(e)) => tilt::turn(p - e).abs() > TILT_STARTS,
                _ => false,
            };
            let finger = self.fingers.iter().any(|f| f.0 < GHOST);
            self.asked |= self.poked || tilted || finger;
            if since > SHOWN && self.asked {
                self.new_round(true);
            } else if since > ALONE {
                self.new_round(false);
            }
        }
        self.poked = false;
        self.hear(ctx);
    }

    /// A round over: its flight kept as its colour's mark, the turn passed on.
    fn ended(&mut self) {
        self.end_pitch = self.tilt.pitch;
        if let Some(p) = self.round.owner {
            self.marks[p] = Some(Mark::of(p, &self.round));
            self.next = (p + 1) % PLAYERS.len();
        }
    }

    fn hear(&mut self, ctx: &mut Ctx) {
        let ours = self.round.owner.is_some();
        for e in &self.events {
            match e {
                Event::Grab => {
                    self.ears.grab.add(1.0);
                    self.ears.cheer.add(1.0);
                    if ours {
                        ctx.feel(Haptic::Firm);
                    }
                }
                Event::Brush => {
                    self.ears.brush.add(1.0);
                    self.sway = 1.0;
                    if ours {
                        ctx.feel(Haptic::Thud);
                    }
                }
                Event::Pass(m) => {
                    self.ears.miss.set(*m as f32);
                    self.ears.pass.add(1.0);
                }
                Event::Layer(up) => {
                    self.ears.layer.set(if *up { 1.0 } else { -1.0 });
                    self.ears.turn.add(1.0);
                }
                Event::Down => {
                    if ours {
                        ctx.feel(Haptic::Soft);
                    }
                }
            }
        }
        let b = &self.round.b;
        let burn = if self.round.flying() {
            b.burn
        } else {
            b.burn.max(self.ask.0)
        };
        self.ears.burn.set(burn as f32);
        self.ears.vent.set(b.vent as f32);
        self.ears.climb.set(b.vh as f32);
        self.ears.side.set((b.x / 60.0).clamp(-1.0, 1.0) as f32);
        let lit = self.valley.others.iter().filter(|o| o.burn > 0.5).count();
        self.ears
            .others
            .set(lit as f32 / self.valley.others.len().max(1) as f32);
        let flying = if !self.round.flying() {
            0.4
        } else if ours {
            1.0
        } else {
            0.7
        };
        self.ears.flying.set(flying);
    }

    fn view(&self, ctx: &Ctx) -> View {
        View::new(ctx.width as f32, ctx.height as f32, ctx.ppp as f32)
    }

    fn player_look(&self) -> (Look, usize) {
        let p = self.round.owner.unwrap_or(self.next);
        let c = PLAYERS[p];
        (
            Look {
                c: [c, [0.97, 0.92, 0.80], c],
                pattern: 0,
            },
            p,
        )
    }

    /// The near cel: the field, the marks, the sun's path, and the flight.
    fn paint_near(&mut self, v: &View, boil: u32) {
        let (look, p) = self.player_look();
        let next = Look {
            c: [PLAYERS[self.next], [0.97, 0.92, 0.80], PLAYERS[self.next]],
            pattern: 0,
        };
        let since = self.since_end() as f32;
        let (wash, wax, light) = self.paper.painters();
        let k = 1.0 / paper::SHEET as f32;
        let mut wash = Brush { p: wash, k };
        let mut wax = Brush { p: wax, k };
        // the pennants of those who took the key, the soonest at the top
        let mut taken_by: Vec<&Mark> = self.marks.iter().flatten().filter(|m| m.grabbed).collect();
        taken_by.sort_by(|a, b| a.t.total_cmp(&b.t));
        let pennants: Vec<[f32; 3]> = taken_by.iter().map(|m| PLAYERS[m.player]).collect();
        let taken = self.round.end.is_some_and(|e| e.1 == flight::End::Grabbed);
        let t = self.t as f32;
        let field = valley::Field {
            pennants: &pennants,
            key: !taken,
            sway: (0.5 * self.sway * (self.t * 9.0).sin()) as f32,
            // a key on a cord moves in the air: a slow swing, wider when the pole is brushed
            swing: (0.16 + 0.5 * self.sway as f32) * (t * 1.9).sin(),
            cheer: if taken {
                (1.0 - since / CHEER).max(0.0)
            } else {
                0.0
            },
            t,
        };
        valley::field(&mut wash, &mut wax, light, v, &field, boil);
        marks::sun_path(&mut wax, v, boil);
        for m in self.marks.iter().flatten() {
            m.draw(&mut wax, v, 0.8, boil);
        }
        if let Some(l) = &self.leaving {
            l.draw(&mut wash, &mut wax, v, valley::air(self.dawn as f32), boil);
        }
        let flight = Flight {
            round: &self.round,
            ahead: &self.ahead,
            look,
            p,
            next,
            burn: self.ask.0 as f32,
            touched: !self.fingers.is_empty(),
            taken,
            since,
            t,
            full: self.full,
        };
        paint_flight(&mut wash, &mut wax, light, v, &flight, boil);
    }
}

/// The flight: the waiting balloon, this morning's track, the pilot's reading ahead, the balloon, and
/// the key held up if it was taken.
fn paint_flight(
    wash: &mut Brush,
    wax: &mut Brush,
    light: &mut toy_kit::paint::Painter,
    v: &View,
    fl: &Flight,
    boil: u32,
) {
    let (look, p, r) = (&fl.look, fl.p, fl.round);
    if !r.flying() {
        let full = turns::filled(fl.since as f64);
        turns::waiting(wash, wax, light, v, &fl.next, full, fl.burn, boil);
    }
    let ours = r.owner.is_some();
    let press = if ours { 0.9 } else { 0.35 };
    marks::track(wax, v, &r.trail, PLAYERS[p], press, boil);
    if ours && !fl.taken && r.best < flight::NEAR {
        // this morning's nearest pass so far, at once
        marks::cross(wax, v, p, r.best_at[1], boil);
    }
    let b = &r.b;
    if r.flying() && (ours || fl.touched) {
        turns::forecast(wax, v, fl.ahead, PLAYERS[p]);
    }
    let f = v.at(b.x, b.h, 1.0);
    turns::tether(wax, v, f, r.t, boil);
    let landed = r.end.is_some_and(|e| e.1 == flight::End::Landed);
    let sag = if landed {
        turns::deflated(fl.since as f64)
    } else {
        1.0
    };
    let parts = Parts::new(
        f,
        valley::ENVELOPE as f32 * v.s * (0.3 + 0.7 * fl.full) * sag,
    );
    draw::balloon(wash, wax, &parts, look, 0.0, [1.0; 3], 7, boil);
    let flick = draw::hash(boil, 99);
    draw::flame(wax, light, &parts, b.burn as f32, flick, 1.0);
    if fl.taken {
        // the key held up out of the basket, and for a moment crayon rays round it
        let hand = [f[0] - 0.2 * parts.r, parts.rim - 0.15 * parts.r];
        let wave = 0.5 + 0.35 * (fl.t * 6.0).sin();
        draw::key(wash, wax, light, hand, 4.4 * v.s, 2.6 + wave, boil);
        if fl.since < CHEER {
            let c = [hand[0], hand[1] - 1.6 * v.s];
            rays(wax, light, v, c, fl.since, PLAYERS[p], boil);
        }
    }
}

/// What the flight is showing this frame.
struct Flight<'a> {
    round: &'a Round,
    ahead: &'a [[f32; 2]; flight::FORECAST],
    look: Look,
    p: usize,
    next: Look,
    burn: f32,
    touched: bool,
    taken: bool,
    since: f32,
    t: f32,
    full: f32,
}

/// How long the crowd cheers a key taken (seconds).
const CHEER: f32 = 3.5;

/// Crayon rays round the key just taken, in gold and the player's colour, growing as they fade.
fn rays(
    wax: &mut Brush,
    light: &mut toy_kit::paint::Painter,
    v: &View,
    c: [f32; 2],
    since: f32,
    col: [f32; 3],
    boil: u32,
) {
    let life = since / CHEER;
    let grow = 1.0 - (1.0 - life).powi(3);
    for i in 0..16u32 {
        let a = i as f32 * std::f32::consts::TAU / 16.0 + 0.2;
        let (s, cs) = a.sin_cos();
        let r0 = (2.0 + 5.0 * grow) * v.s;
        let r1 = r0 + (2.0 + 3.0 * grow) * v.s * if i % 2 == 0 { 1.0 } else { 0.6 };
        let col = if i % 2 == 0 { [1.0, 0.84, 0.3] } else { col };
        let pts = [
            [c[0] + cs * r0, c[1] + s * r0],
            [c[0] + cs * r1, c[1] + s * r1],
        ];
        wax.crayon(&pts, 0.45 * v.s, col, 1.0 - 0.6 * life, 900 + i, boil);
    }
    light.glow(c, c, v.s, 10.0 * v.s, [1.0, 0.8, 0.4, 0.5 * (1.0 - life)]);
}

impl Toy for Balloons {
    fn senses(&self) -> toy_kit::Senses {
        // the phone's tilt toward and away from the reader is the burner and the vent
        toy_kit::Senses {
            shake: false,
            gravity: true,
            field: false,
            heading: false,
        }
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let mut b = Balloons {
            paper: paper::Paper::new(&ctx.gpu, [ctx.width, ctx.height]),
            valley: valley::Valley::new(0x0A1B_00C0),
            round: Round::new(3.0),
            marks: Default::default(),
            next: 0,
            on: [true, true],
            fingers: Vec::new(),
            tilt: Default::default(),
            end_pitch: None,
            poked: false,
            asked: false,
            ask: (0.0, 0.0),
            ahead: [[0.0; 2]; flight::FORECAST],
            leaving: None,
            full: 1.0,
            mornings: 0,
            events: Vec::with_capacity(8),
            dawn: 0.0,
            sway: 0.0,
            t: 0.0,
            origin: None,
            size_pt: ctx.points(),
            ears: Default::default(),
        };
        // it opens already flying, the burner alight, a few seconds into the morning
        b.round.b.heat = 0.05;
        b.round.b.burn = 1.0;
        b.tilt.start();
        Ok(b)
    }

    // (its painters' and its paper pass's pipelines are made on threads of their own: paper.rs)
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.paper.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size_pt = ctx.points();
    }

    fn pointer(&mut self, _ctx: &mut Ctx, e: PointerEvent) {
        let p = [e.x, e.y];
        match e.phase {
            Phase::Down => {
                if self.fingers.len() < 10 {
                    self.fingers.push((e.id, p, p));
                }
                self.poked |= e.id < GHOST;
            }
            Phase::Move => {
                if let Some(f) = self.fingers.iter_mut().find(|f| f.0 == e.id) {
                    f.2 = p;
                }
            }
            _ => self.fingers.retain(|f| f.0 != e.id),
        }
    }

    fn synth(&mut self) -> Option<Box<dyn toy_kit::Synth>> {
        Some(Box::new(sound::Sound::new(self.ears.clone())))
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t - *self.origin.get_or_insert(t);
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        self.fly(ctx, dt);
        if self.round.flying() {
            self.full = (self.full + dt as f32 / 0.8).min(1.0);
        }
        if let Some(l) = self.leaving.as_mut() {
            l.step(dt, &self.on);
            if l.gone() {
                self.leaving = None;
            }
        }
        let v = self.view(ctx);
        self.valley.step(dt, &v, self.on[0], self.round.broken());
        // the next morning starts in the dark again; the sun comes up through it
        let want = self.round.sun();
        let k = if want < self.dawn { 1.6 } else { 0.4 };
        self.dawn += (want - self.dawn) * (1.0 - (-dt * k * 3.0).exp());
        self.sway *= (-dt * 1.5).exp();
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        self.paper.resize(&ctx.gpu, [ctx.width, ctx.height]);
        let v = self.view(ctx);
        let boil = if ctx.reduce_motion {
            0
        } else {
            (self.t * 12.0) as u32
        };
        let dawn = self.dawn as f32;
        let sun = valley::sun(&v, dawn);
        let k = 1.0 / paper::SHEET as f32;
        {
            let (wash, wax, light) = self.paper.painters();
            let mut wash = Brush { p: wash, k };
            let mut wax = Brush { p: wax, k };
            valley::plate(
                &mut wash,
                &mut wax,
                light,
                &v,
                &self.valley,
                dawn,
                sun,
                self.on[0],
                boil,
            );
        }
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.paper.paint_sheet(&ctx.gpu, &mut enc, false);
        self.paint_near(&v, boil);
        self.paper.paint_sheet(&ctx.gpu, &mut enc, true);
        let inv = v.at(0.0, flight::INVERSION, 1.0)[1];
        let light = paper::Light {
            dawn,
            sun,
            ground: v.horizon,
            inversion: inv,
            ink: (1.0 - dawn * 1.3).max(0.0),
            boil: (boil % 64) as f32,
        };
        self.paper.expose(&ctx.gpu, &mut enc, target, &light, v.ppp);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let s = self.size_pt;
        Some(info::Demo::new(
            words::DEMO,
            vec![info::Stroke::hold(0.4, 3.0, [s[0] * 0.5, s[1] * 0.45])],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(words::rules())
    }

    fn style(&self) -> Option<info::Style> {
        Some(words::style())
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        words::museum()
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&RULES, &self.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.on.get_mut(i) {
            *o = on;
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let v = View::new(self.size_pt[0] as f32, self.size_pt[1] as f32, 1.0);
        let b = &self.round.b;
        let at = |x: f64, h: f64| {
            let p = v.at(x, h, 1.0);
            [p[0] as f64, p[1] as f64]
        };
        vec![
            ("balloon".into(), at(b.x, b.h + 15.0)),
            ("pole".into(), at(flight::POLE_X, flight::POLE_TOP)),
            ("sky".into(), [self.size_pt[0] * 0.5, self.size_pt[1] * 0.3]),
        ]
    }

    fn save(&self) -> Option<String> {
        Some(marks::save(&self.marks, self.next))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        if let Some((m, n)) = marks::restore(saved) {
            self.marks = m;
            self.next = n;
        }
    }
}

toy_kit::ios_shell!(Balloons);
