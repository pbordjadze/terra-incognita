//! Hail (a working title): a thunderstorm over the tea estates of Kericho, Kenya, where hail falls on more
//! days a year than almost anywhere, and a hailstone in it (`storm.rs`). Tilt the phone (or drag) to keep
//! the stone in the storm's updraft: it grows ring by ring, clear where the cloud is wet, white where it
//! is cold, until the updraft can't hold it and it falls on the tea. Then it is cut open and kept, in its
//! player's colour, and the phone goes to the next: up to four players' stones lie side by side on the
//! tea. Left alone, the storm's wind carries the stone out of the updraft and it falls small, and the next
//! pellet rises, waiting. Drawn as cut-outs on a batik (`cloth.rs`, `cuts.rs`),
//! heard on a Kipsigis lyre (`sound.rs`).

pub mod air;
pub mod cloth;
pub mod cuts;
#[cfg(test)]
mod maker;
pub mod paper;
pub mod show;
mod sound;
pub mod storm;
pub mod things;
mod words;

use std::sync::Arc;
use storm::{Phase, Storm, RULES};
use toy_kit::chrome::Haptic;
use toy_kit::paint::Painter;
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Phase as Touch, PointerEvent, Toy};

/// Where it is: Kericho, Kenya (lon, lat).
pub const PLACE: (f64, f64) = (35.28, -0.37);
pub const SEED: u64 = 0x4A11_0B5E;
/// The cut-outs' drawings a second (shot on twos).
const DRAWINGS_HZ: f64 = 12.0;
/// The lean (the sine of the phone's tilt, from how it was held as the round began) that steers fully.
const FULL_LEAN: f64 = 0.16;
/// A lean smaller than this is a hand's tremble, not a player.
const TREMBLE: f64 = 0.045;
/// How slowly the held-as-neutral follows the phone (s): a player shifting on the sofa.
const NEUTRAL_EASE: f64 = 25.0;
/// The storm run before the first frame (s), so it opens with the stone already rising in the core.
pub(crate) const OPENING: f64 = 2.5;

pub struct Hail {
    storm: Storm,
    cloth: cloth::Cloth,
    painter: Painter,
    view: cuts::View,
    /// The phone's lean taken as level, and the lean now (sideways).
    neutral: Option<f64>,
    lean: f64,
    /// A finger down, and where across the storm the stone was last sent (km).
    finger: Option<(u64, f64)>,
    target: Option<f64>,
    round: u32,
    landed: u32,
    /// The stone's place as last drawn (points), the drawing's number and its hand's error.
    shown: [f64; 2],
    drawing: i64,
    jitter: f64,
    t: f64,
    origin: Option<f64>,
    ears: Arc<sound::Ears>,
    /// The strips of paper the storm's air carries, stepped on twos.
    air: air::Air,
    /// How far the cloud's billows have risen (km), and when the stone's last ring began (toy s).
    churn: f64,
    ring_at: f64,
    rings_seen: u32,
    /// Rings shown so far on a landed stone's cut face.
    revealed: usize,
    /// The last touch (points) and when (toy s), answered at once with a mark under the finger.
    touch: Option<([f64; 2], f64)>,
    /// When this round began (toy s), whether its stone is falling out of the updraft, and the size chart's
    /// step it has reached and when.
    begun_at: f64,
    falling: bool,
    step: usize,
    step_at: f64,
}

impl Hail {
    fn steer(&mut self, ctx: &Ctx, dt: f64) -> f64 {
        let s = &mut self.storm;
        if let Some(g) = ctx.sensors.downhill() {
            let now = g[0];
            let n = *self.neutral.get_or_insert(now);
            self.neutral = Some(n + (now - n) * (1.0 - (-dt / NEUTRAL_EASE).exp()));
            self.lean = now - n;
            // a finger down always wins over the lean; a lean takes over once it lifts
            if self.lean.abs() > TREMBLE && self.finger.is_none() {
                s.claim();
                self.target = None;
            }
        }
        if let Some(target) = self.target {
            return ((target - s.x) * 2.2).clamp(-1.0, 1.0);
        }
        if s.player.is_none() {
            // no one's: the storm's own wind carries it
            return 0.0;
        }
        let l = self.lean;
        let l = l.signum() * (l.abs() - TREMBLE * 0.5).max(0.0);
        (l / FULL_LEAN).clamp(-1.0, 1.0)
    }

    /// What a new round, a ring or a landing is felt and heard as.
    fn events(&mut self, ctx: &mut Ctx) {
        let s = &self.storm;
        if s.round != self.round {
            self.round = s.round;
            self.begun_at = self.t;
            self.falling = false;
            self.step = 0;
            self.neutral = ctx.sensors.downhill().map(|g| g[0]);
            self.lean = 0.0;
            if self.finger.is_none() {
                self.target = None;
            }
        }
        if s.landed != self.landed {
            self.landed = s.landed;
            // a lean held from the round just played is not a new player's: what moves from here is
            self.neutral = ctx.sensors.downhill().map(|g| g[0]);
            self.lean = 0.0;
            self.revealed = 0;
            ctx.feel(Haptic::Thud);
        }
        self.flight(ctx);
        let s = &self.storm;
        if s.rings_begun != self.rings_seen {
            self.rings_seen = s.rings_begun;
            self.ring_at = self.t;
        }
        if let Phase::Landed(at) = s.phase {
            let k = s.t - at;
            let n = show::shown_rings(k, s.rings.n);
            if n > self.revealed {
                // each ring shown on the cut face is plucked
                self.revealed = n;
                if n == 1 {
                    ctx.feel(Haptic::Soft);
                }
                self.strum();
            }
        }
    }

    /// The stone in the storm: leaving the updraft, or reaching the next size on the chart.
    fn flight(&mut self, ctx: &mut Ctx) {
        let s = &self.storm;
        if s.phase != Phase::Flying {
            return;
        }
        // the stone leaving the updraft: it shakes, a trail streams off it, the lyre runs down
        let net = s.net();
        let falling = if self.falling { net < 1.0 } else { net < -1.5 };
        if falling && !self.falling && s.z > storm::BASE {
            self.ears.fall.set((self.ears.fall.get() + 1.0) % 100_000.0);
            if s.player.is_some() {
                ctx.feel(Haptic::Soft);
            }
        }
        self.falling = falling;
        let step = show::step(s.d);
        if step > self.step {
            // as big as the next thing on the chart: it is swapped in beside the stone
            self.step = step;
            self.step_at = self.t;
            self.ears.step.set((self.ears.step.get() + 1.0) % 100_000.0);
            if s.player.is_some() {
                ctx.feel(Haptic::Tick);
            }
        }
    }

    fn hear(&self) {
        let s = &self.storm;
        let e = &self.ears;
        let w = s.updraft(s.x, s.z) / 26.0;
        e.wind.set(w.clamp(0.0, 1.0) as f32);
        e.strength.set((s.strength() / 26.0) as f32);
        let growth = match (s.phase, s.growing, s.clear) {
            (Phase::Flying, true, true) => 2.0,
            (Phase::Flying, true, false) => 1.0,
            _ => 0.0,
        };
        e.growth.set(growth);
        e.height
            .set(((s.z - storm::GROUND) / (storm::TOP - storm::GROUND)) as f32);
        e.rings.set((s.rings_begun % 100_000) as f32);
        e.landed.set((s.landed % 100_000) as f32);
    }

    fn strum(&self) {
        self.ears
            .strum
            .set((self.ears.strum.get() + 1.0) % 100_000.0);
    }
}

impl Toy for Hail {
    fn senses(&self) -> toy_kit::Senses {
        // the phone's sideways lean steers the stone (`Sensors::downhill`)
        toy_kit::Senses {
            shake: false,
            gravity: true,
            field: false,
            heading: false,
        }
    }

    // (the cloth's pipelines are made on threads of their own: toy_kit::film, backdrop)
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.cloth.ready()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let mut storm = Storm::new(SEED);
        let steps = (OPENING * 30.0) as usize;
        for _ in 0..steps {
            storm.step(1.0 / 30.0, 0.0);
        }
        let view = cuts::View {
            size: ctx.points(),
            ppp: ctx.ppp,
        };
        let shown = view.at(storm.x, storm.z);
        let air = air::Air::new(SEED ^ 0xA1, &storm);
        Ok(Hail {
            air,
            churn: 0.0,
            ring_at: -9.0,
            rings_seen: storm.rings_begun,
            revealed: 0,
            touch: None,
            begun_at: -9.0,
            falling: false,
            step: show::step(storm.d),
            step_at: -9.0,
            round: storm.round,
            landed: storm.landed,
            storm,
            cloth: cloth::Cloth::new(&ctx.gpu, [ctx.width, ctx.height]),
            painter: Painter::new(&ctx.gpu),
            view,
            neutral: None,
            lean: 0.0,
            finger: None,
            target: None,
            shown,
            drawing: -1,
            jitter: 0.0,
            t: 0.0,
            origin: None,
            ears: Default::default(),
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.view = cuts::View {
            size: ctx.points(),
            ppp: ctx.ppp,
        };
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let x = self.view.across(e.x);
        match e.phase {
            Touch::Down => {
                self.finger = Some((e.id, x));
                self.touch = Some(([e.x, e.y], self.t));
                // the stone is drawn again at once, not at the next drawing
                self.drawing = i64::MIN;
                // a touch on a landed stone cuts it open at once; once it is open, starts the next round
                if let Phase::Landed(at) = self.storm.phase {
                    if self.storm.t - at > show::CUT {
                        self.storm.begin();
                    } else {
                        self.storm.hurry(show::CUT);
                    }
                }
                self.storm.claim();
                self.target = Some(x);
                self.strum();
                ctx.feel(Haptic::Tick);
            }
            Touch::Move => {
                if let Some(f) = self.finger.as_mut().filter(|f| f.0 == e.id) {
                    f.1 = x;
                    self.target = Some(x);
                    self.touch = Some(([e.x, e.y], self.t));
                    self.storm.claim();
                }
            }
            _ => {
                if self.finger.is_some_and(|f| f.0 == e.id) {
                    // let go, the stone is the storm's wind's again: it must be held to be kept up
                    self.finger = None;
                    self.target = None;
                }
            }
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
        let was_free = self.storm.player.is_none();
        let steer = self.steer(ctx, dt);
        if was_free && self.storm.player.is_some() {
            self.strum();
        }
        // a lean once the stone on the tea has been shown cut open starts the next round at once
        if let Phase::Landed(at) = self.storm.phase {
            if self.storm.t - at > show::HELD && self.lean.abs() > TREMBLE * 1.5 {
                self.storm.begin();
                self.storm.claim();
            }
        }
        self.storm.step(dt, steer);
        // the air's strips are pulled through on ones, so the eye sees which way they go
        self.air.step(&self.storm, dt);
        // the billows rise with the updraft (km, a third of its speed)
        self.churn =
            (self.churn + dt * storm::PRESS * self.storm.strength() * 0.33 / 1000.0) % 1000.0;
        self.events(ctx);
        self.hear();
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let s = &self.storm;
        let d = (self.t * DRAWINGS_HZ).floor() as i64;
        if d != self.drawing {
            self.drawing = d;
            self.jitter = (d as f64 * 0.731).fract() * 10.0;
            let j = ((d as f64 * 1.37).sin() * 0.6, (d as f64 * 2.11).cos() * 0.6);
            let at = self.view.at(s.x, s.z);
            self.shown = [at[0] + j.0, at[1] + j.1];
        }
        let size = [ctx.width, ctx.height];
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        let grown = (s.strength() / 26.0).clamp(0.0, 1.0) as f32;
        let top = 12.2 + 0.8 * grown;
        self.cloth.draw(
            &ctx.gpu,
            &mut enc,
            target,
            size,
            self.t,
            [
                s.core as f32,
                grown,
                top,
                storm::HALF as f32,
                self.churn as f32,
            ],
        );
        self.air.draw(&mut self.painter, &self.view, self.jitter);
        let frame = cuts::Frame {
            at: self.shown,
            jitter: self.jitter,
            since_ring: self.t - self.ring_at,
            since_begin: self.t - self.begun_at,
            since_step: self.t - self.step_at,
            falling: self.falling,
            touch: self.touch.map(|(at, when)| (at, self.t - when)),
            t: self.t,
        };
        cuts::draw(&mut self.painter, &self.view, s, &frame);
        self.painter.render(&ctx.gpu, &mut enc, target, size, None);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let v = &self.view;
        let at = v.at(self.storm.x, self.storm.z);
        let core = v.at(self.storm.core, self.storm.z);
        let to = [core[0], at[1]];
        let from = [at[0] - (to[0] - at[0]).signum() * v.size[0] * 0.15, at[1]];
        Some(info::Demo::new(
            words::DEMO,
            vec![info::Stroke::drag(0.4, 2.2, from, to)],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(words::style())
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        words::museum()
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::new(&words::RULES_TEXT, ""))
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&RULES, &self.storm.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.storm.on.get_mut(i) {
            *o = on;
        }
    }

    fn save(&self) -> Option<String> {
        Some(words::save(&self.storm))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        words::restore(&mut self.storm, saved);
    }
}

toy_kit::ios_shell!(Hail);
