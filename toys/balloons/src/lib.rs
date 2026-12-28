//! The Albuquerque Box (a working title): Balloon Fiesta Park, Albuquerque, on an October dawn, seen from
//! the side looking east to the Sandias. The cold air low in the valley drains south while the wind above
//! it blows north, so a balloon steers by height alone (`flight.rs`). A round is one morning's approach to
//! the key on top of a pole: the phone tilted forward burns, tilted back vents, and the envelope answers
//! late, as hot air does. Passed between people, each round's flight stays in its colour: a crayon track
//! across the sky, a cross where it came nearest the key, a pennant on the pole for whoever took it.
//! Drawn as the Hubleys drew Moonbird (`paper.rs`); its sound a taped jazz group and the burner
//! (`sound.rs`).

pub mod draw;
pub mod flight;
mod marks;
pub mod paper;
mod sound;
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

/// How far the phone tilts from where it was held for the burner or the vent to be full (degrees), and
/// how much is a hand's tremble.
const TILT_FULL: f64 = 10.0;
const TILT_DEAD: f64 = 2.5;
/// How slowly the held angle follows the phone (seconds).
const NEUTRAL_EASE: f64 = 40.0;
/// A tilt this far is someone flying; this far from where it ended starts the next morning.
const TILT_PLAYS: f64 = 5.0;
const TILT_STARTS: f64 = 8.0;
/// A finger dragged this far down pulls the vent instead of the burner (points).
const VENT_DRAG: f64 = 36.0;
/// After a round: how long it shows before a touch or a tilt starts the next, and before the next
/// starts by itself.
const SHOWN: f64 = 1.8;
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
    neutral: Option<f64>,
    pitch: Option<f64>,
    end_pitch: Option<f64>,
    poked: bool,
    mornings: u32,
    events: Vec<Event>,
    dawn: f64,
    sway: f64,
    t: f64,
    origin: Option<f64>,
    size_pt: [f64; 2],
    ears: Arc<sound::Ears>,
}

/// The phone's tilt toward or away from the reader (degrees): 0 flat on its back, 90 upright.
fn pitch(g: [f64; 3]) -> Option<f64> {
    let p = (-g[1]).atan2(-g[2]).to_degrees();
    p.is_finite().then_some(p)
}

impl Balloons {
    fn new_round(&mut self, human: bool) {
        self.mornings = self.mornings.wrapping_add(1);
        let aim = (draw::hash(self.mornings, 7) as f64 - 0.4) * 9.0;
        self.round = Round::new(aim);
        if human {
            self.round.owner = Some(self.next);
        }
        self.neutral = self.pitch;
        self.end_pitch = None;
        self.ears.start.add(1.0);
    }

    /// The burner and the vent from the phone's tilt and the fingers, whether anyone is flying, and
    /// whether the demo's ghost finger is.
    fn controls(&mut self, dt: f64) -> (f64, f64, bool, bool) {
        let (mut burn, mut vent, mut human, mut ghost) = (0.0, 0.0, false, false);
        if let Some(p) = self.pitch {
            let n = *self.neutral.get_or_insert(p);
            // tilting forward lays the phone flatter
            let d = n - p;
            let u = ((d.abs() - TILT_DEAD).max(0.0) / TILT_FULL).min(1.0) * d.signum();
            if u > 0.0 {
                burn = u;
            } else {
                vent = -u;
            }
            human |= d.abs() > TILT_PLAYS;
            self.neutral = Some(n + (p - n) * (dt / NEUTRAL_EASE).min(1.0));
        }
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
        let (burn, vent, human, ghost) = self.controls(dt);
        if self.round.flying() {
            if self.round.owner.is_none() && human {
                self.round.owner = Some(self.next);
            }
            let (b, v) = if self.round.owner.is_some() || ghost {
                (burn, vent)
            } else {
                self.round.autopilot(&self.on)
            };
            self.events.clear();
            self.round.step(dt, b, v, &self.on, &mut self.events);
            if !self.round.flying() {
                self.ended();
            }
        } else {
            self.events.clear();
            self.round.step(dt, 0.0, 0.0, &self.on, &mut self.events);
            let since = self.round.t - self.round.end.map_or(0.0, |e| e.0);
            let tilted = match (self.pitch, self.end_pitch) {
                (Some(p), Some(e)) => (p - e).abs() > TILT_STARTS,
                _ => false,
            };
            let finger = self.fingers.iter().any(|f| f.0 < GHOST);
            if since > SHOWN && (self.poked || tilted || finger) {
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
        self.end_pitch = self.pitch;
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
                Event::Down => {
                    if ours {
                        ctx.feel(Haptic::Soft);
                    }
                }
            }
        }
        let b = &self.round.b;
        self.ears.burn.set(b.burn as f32);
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

    /// The near cel: the field, the marks, this morning's track and the balloon.
    fn paint_near(&mut self, v: &View, boil: u32) {
        let (look, p) = self.player_look();
        let (wash, wax, light) = self.paper.painters();
        let k = 1.0 / paper::SHEET as f32;
        let mut wash = Brush { p: wash, k };
        let mut wax = Brush { p: wax, k };
        let pennants: Vec<[f32; 3]> = self
            .marks
            .iter()
            .flatten()
            .filter(|m| m.grabbed)
            .map(|m| PLAYERS[m.player])
            .collect();
        let taken = self.round.end.is_some_and(|e| e.1 == flight::End::Grabbed);
        let sway = (0.5 * self.sway * (self.t * 9.0).sin()) as f32;
        valley::field(&mut wash, &mut wax, v, &pennants, !taken, boil, sway);
        for m in self.marks.iter().flatten() {
            m.draw(&mut wax, v, 0.8, boil);
        }
        let press = if self.round.owner.is_some() {
            0.9
        } else {
            0.35
        };
        marks::track(&mut wax, v, &self.round.trail, PLAYERS[p], press, boil);
        let b = &self.round.b;
        let f = v.at(b.x, b.h, 1.0);
        let parts = Parts::new(f, valley::ENVELOPE as f32 * v.s);
        draw::balloon(&mut wash, &mut wax, &parts, &look, 0.0, [1.0; 3], 7, boil);
        let flick = draw::hash(boil, 99);
        draw::flame(&mut wax, light, &parts, b.burn as f32, flick, 1.0);
        if taken {
            // the key in the basket, and for a moment crayon rays round the top of the pole
            wax.disc(
                [f[0] + 0.1 * v.s, parts.rim - 0.4 * v.s],
                0.5 * v.s,
                [0.9, 0.7, 0.2, 1.0],
            );
            let since = (self.round.t - self.round.end.map_or(0.0, |e| e.0)) as f32;
            if since < 2.5 {
                let top = v.at(flight::POLE_X, flight::POLE_TOP, 1.0);
                let grow = 1.0 - (1.0 - since / 2.5).powi(3);
                for i in 0..12 {
                    let a = i as f32 * std::f32::consts::FRAC_PI_6 + 0.2;
                    let (s, c) = a.sin_cos();
                    let r0 = (1.5 + 3.0 * grow) * v.s;
                    let r1 = r0 + (1.0 + 2.0 * grow) * v.s;
                    let col = if i % 2 == 0 {
                        [1.0, 0.84, 0.3]
                    } else {
                        PLAYERS[p]
                    };
                    let pts = [
                        [top[0] + c * r0, top[1] + s * r0],
                        [top[0] + c * r1, top[1] + s * r1],
                    ];
                    wax.crayon(
                        &pts,
                        0.2 * v.s,
                        col,
                        0.95 * (1.0 - since / 2.5),
                        900 + i,
                        boil,
                    );
                }
                light.glow(
                    top,
                    top,
                    v.s,
                    6.0 * v.s,
                    [1.0, 0.8, 0.4, 0.4 * (1.0 - since / 2.5)],
                );
            }
        }
    }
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
            neutral: None,
            pitch: None,
            end_pitch: None,
            poked: false,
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
        self.pitch = ctx.sensors.gravity.and_then(pitch);
        self.fly(ctx, dt);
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
        let sun = [v.w * 0.3, v.horizon - v.h * (0.09 + 0.105 * dawn)];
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
