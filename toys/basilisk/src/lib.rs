//! Basilisk (a working title): a young common basilisk running across a creek mouth at Corcovado, on the
//! Osa Peninsula of Costa Rica, on the water. Each foot slaps the surface, strokes down to open a pocket
//! of air and must come out before the pocket closes (`run.rs`, after Glasheen and McMahon, 1996, and
//! Hsieh and Lauder, 2004). A tap on the left of the screen is its left foot, on the right its right:
//! in turn, and in time, and it runs; too slow and the pocket closes on a foot, too fast and a foot only
//! slaps; out of support, it sinks and swims. The marks of the run stay on the water, and a red flag stands
//! at the furthest it has got. Left alone it runs by itself.
//!
//! It is animated as Fernando Laverde animated his puppets in Bogotá: a figure of his own making moved a
//! hair between exposures on a set of few things, colours on white paper (`Pepitas Rojas`, `Un planeta
//! llamado Tierra`, 1979). Every exposure is posed anew (`puppet.rs`), the set laid in card (`set.rs`),
//! and the camera photographs it under the lamps (`camera.wgsl`). The sound is a marimba the feet play
//! (`music.rs`, `sound.rs`).

pub mod deep;
pub mod hits;
pub mod music;
pub mod puppet;
pub mod run;
pub mod set;
pub mod sound;
pub mod strip;

use puppet::Pose;
use run::{closes, Event, Quality, Run, Stage};
use set::{Hand, Rng, View};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::{info, Ctx, Haptic, Phase, PointerEvent, Synth, Toy};

/// Where it is: the mouth of the Río Sirena, Corcovado National Park (lon, lat).
pub const PLACE: (f64, f64) = (-83.595, 8.479);

/// Exposures a second: the puppet moved on twos, every exposure held for two frames of film, as most
/// stop motion is shot; a step is shot at once, the frame it lands (the animator's key pose).
const EXPOSURES: f64 = 12.0;
/// How long a sweet step's exposure is held (s): three frames of film, the hit's beat; five on every
/// fifth sweet step in a row.
const HOLD: f64 = 3.0 / 24.0;
const HOLD_FIFTH: f64 = 5.0 / 24.0;
/// Seconds without a touch before it runs by itself again.
const IDLE: f64 = 9.0;

const CAMERA: &str = include_str!("camera.wgsl");

/// The lizard running by itself: a fair runner who keeps a rhythm, loses it now and then, and sinks
/// somewhere along the creek.
struct Auto {
    rng: Rng,
    next: f64,
    foot: usize,
    /// where this go loses its rhythm for good (m)
    tire: f64,
}

impl Auto {
    fn new(seed: u64) -> Auto {
        let mut a = Auto {
            rng: Rng::new(seed),
            next: 1.0,
            foot: 0,
            tire: 4.0,
        };
        a.plan(0.0);
        a
    }
    fn plan(&mut self, t: f64) {
        self.tire = 2.5 + 6.5 * self.rng.unit();
        self.next = t + 0.9;
        self.foot = 0;
    }
    /// Plays the run's next step if it is due.
    fn play(&mut self, run: &mut Run, t: f64) -> bool {
        if t < self.next || run.ended().is_some() {
            return false;
        }
        let close = closes(run.x);
        let mut gap = close * (0.58 + 0.16 * self.rng.unit());
        if run.x > self.tire {
            // lost the rhythm: a step too late now and then, until it goes under
            if self.rng.unit() < 0.35 {
                gap = close * 1.1;
            }
        } else if self.rng.unit() < 0.04 {
            gap = close * 1.08;
        }
        let stepped = run.step(self.foot, t);
        self.foot = 1 - self.foot;
        self.next = t + gap;
        stepped
    }
}

pub struct Basilisk {
    run: Run,
    auto: Option<Auto>,
    /// when a finger last touched (s)
    touched: f64,
    music: music::Music,
    sound: sound::Sound,
    painter: Painter,
    sheet: Layer,
    camera: Backdrop,
    pose: Pose,
    drawn: Option<i64>,
    exposure: i64,
    /// when the next exposure is taken (s)
    next_exposure: f64,
    /// a step happened since the last exposure: Some(how long to hold its exposure)
    cue: Option<f64>,
    t: f64,
    size: [u32; 2],
    ppp: f64,
    still: bool,
}

/// The lizard as the toy opens: already out on the water on a go of its own, its clock beginning at
/// nought with the shell's.
fn opening() -> (Run, Auto) {
    let mut run = Run::new();
    run.counts = false;
    let mut auto = Auto::new(0xC0C0);
    let mut t = 0.0;
    auto.tire = 6.0;
    while t < 2.0 {
        auto.play(&mut run, t);
        run.tick(t, 1.0 / 60.0);
        t += 1.0 / 60.0;
    }
    run.events.clear();
    run.shift(-t);
    auto.next -= t;
    run.t = 0.0;
    (run, auto)
}

impl Basilisk {
    /// Moves the clock to `t`: on a jump (the first frame on the host's clock, or back from the
    /// background) the run's times, the lizard's own next step, the last touch and the next exposure
    /// shift with it, so it takes up where it was.
    fn rebase(&mut self, t: f64) {
        let gap = self.run.rebase(t);
        if gap != 0.0 {
            if let Some(a) = self.auto.as_mut() {
                a.next += gap;
            }
            self.touched += gap;
            self.next_exposure += gap;
        }
        self.t = t;
    }

    fn view(&self) -> View {
        let size = [self.size[0] as f64, self.size[1] as f64];
        let (s, c) = puppet::camera(&self.pose, size);
        View {
            s,
            c,
            size,
            ppp: self.ppp,
        }
    }

    fn draw_sheet(&mut self, ctx: &mut Ctx, e: i64) {
        let v = self.view();
        let nudge = if self.still { 0.0 } else { 1.3 * self.ppp };
        let pose = self.pose;
        let k = pose.k();
        let best = self.run.best;
        let follow = v.c[0];
        {
            let mut h = Hand::new(&mut self.painter, v, e as u64, nudge);
            set::far(&mut h, follow);
            strip::strip(&mut h, &pose, &self.run.marks, best, self.run.best_t);
            set::creek(&mut h);
            deep::life(&mut h, &pose);
            set::along(&mut h, pose.t);
            set::flag(&mut h, best, 1.0);
            puppet::egret(&mut h, &pose);
            hits::marks(&mut h, &self.run.marks, pose.t, k);
            puppet::pockets(&mut h, &pose);
            puppet::bubbles(&mut h, &pose);
            puppet::lizard(&mut h, &pose);
        }
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.painter.render(
            &ctx.gpu,
            &mut enc,
            &self.sheet.view,
            self.sheet.size,
            Some([0.0, 0.0, 0.0, 0.0]),
        );
        ctx.gpu.queue.submit([enc.finish()]);
    }

    /// Answers what the run did: the marimba, the hand's feel.
    fn answer(&mut self, ctx: &mut Ctx) {
        self.music.play(&self.sound, &self.run.events);
        let mine = self.auto.is_none();
        for e in &self.run.events {
            let hold = match e {
                Event::Step {
                    q: Quality::Sweet,
                    streak,
                    ..
                } => {
                    let h = if streak.is_multiple_of(5) {
                        HOLD_FIFTH
                    } else {
                        HOLD
                    };
                    Some(h.min(0.5 * closes(self.run.x)))
                }
                Event::Step { .. } | Event::Stumble { .. } | Event::Caught { .. } => Some(0.0),
                _ => None,
            };
            if let Some(hold) = hold {
                self.cue = Some(self.cue.unwrap_or(0.0).max(hold));
            }
            if !mine {
                continue;
            }
            match e {
                Event::Step {
                    q: Quality::Sweet, ..
                } => ctx.feel(Haptic::Firm),
                Event::Step { .. } => ctx.feel(Haptic::Tick),
                Event::Stumble { .. } | Event::Caught { .. } => ctx.feel(Haptic::Soft),
                Event::Sink { .. } | Event::Home => ctx.feel(Haptic::Thud),
            }
        }
        self.run.events.clear();
    }

    /// A new go from the near bank.
    fn again(&mut self) {
        self.run.reset();
        self.music.reset();
    }

    fn foot_at(&self, x_pt: f64) -> usize {
        usize::from(x_pt * self.ppp >= self.size[0] as f64 * 0.5)
    }
}

impl Toy for Basilisk {
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.camera.ready()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let sheet = Layer::new(&ctx.gpu, size);
        let camera = Backdrop::textured(&ctx.gpu, "basilisk camera", CAMERA, &sheet.view);
        let (run, auto) = opening();
        let pose = Pose::of(&run);
        Ok(Basilisk {
            run,
            auto: Some(auto),
            touched: -100.0,
            music: music::Music::default(),
            sound: sound::Sound::default(),
            painter: Painter::new(&ctx.gpu),
            sheet,
            camera,
            pose,
            drawn: None,
            exposure: 0,
            next_exposure: 0.0,
            cue: None,
            t: 0.0,
            size,
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.sheet = Layer::new(&ctx.gpu, self.size);
        self.camera = Backdrop::textured(&ctx.gpu, "basilisk camera", CAMERA, &self.sheet.view);
        self.drawn = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        if e.phase != Phase::Down {
            return;
        }
        // a touch that beats the first frame back from the background takes up the new clock too
        if e.t > self.t + 1.0 {
            self.rebase(e.t);
        }
        let t = self.t.max(e.t.min(self.t + 0.1));
        self.touched = t;
        let foot = self.foot_at(e.x);
        if self.auto.take().is_some() {
            self.run.counts = true;
            self.again();
            self.sound.level(1.0);
        }
        if let Some(over) = self.run.ended() {
            if over < 1.0 {
                return;
            }
            self.again();
        }
        self.run.step(foot, t);
        self.answer(ctx);
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.rebase(t);
        if self.auto.is_none() && t - self.touched > IDLE {
            let quiet = match self.run.stage {
                Stage::Bank => true,
                _ => self.run.ended().is_some(),
            };
            if quiet {
                self.auto = Some(Auto::new(t.to_bits()));
                self.run.counts = false;
                self.sound.level(0.7);
            }
        }
        if let Some(a) = self.auto.as_mut() {
            if self.run.ended().is_some_and(|o| o > 4.0) {
                self.run.reset();
                self.music.reset();
                a.plan(t);
            }
            a.play(&mut self.run, t);
        }
        self.run.tick(t, dt);
        self.answer(ctx);
        let rate = if self.still { 6.0 } else { EXPOSURES };
        let cue = self.cue.take();
        let due = t >= self.next_exposure || self.next_exposure - t > 1.0;
        if cue.is_some() || due || self.drawn.is_none() {
            // a step is shot the frame it lands, and a sweet one held; otherwise on the beat of twos
            self.exposure = self.exposure.wrapping_add(1);
            self.pose = Pose::of(&self.run);
            let beat = 1.0 / rate;
            self.next_exposure = t + cue.unwrap_or(0.0).max(beat);
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if self.drawn != Some(self.exposure) {
            let e = self.exposure;
            self.draw_sheet(ctx, e);
            self.drawn = Some(e);
        }
        let mut r = Rng::new(self.exposure as u64 ^ 0xF11C);
        let k = if self.still { 0.0 } else { 1.0 };
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                (r.signed() * 0.8 * self.ppp * k) as f32,
                (r.signed() * 0.6 * self.ppp * k) as f32,
                0.0,
                (self.exposure.rem_euclid(100_000)) as f32,
                3.7,
                (1.0 + 0.03 * r.signed() * k) as f32,
                self.ppp as f32,
                if self.still { 1.0 } else { 0.0 },
            ],
        };
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.camera
            .render(&ctx.gpu, &mut enc, target, [ctx.width, ctx.height], &params);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        Some(format!("{} {}", self.run.best, self.run.best_streak))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let v: Vec<f64> = saved
            .split_whitespace()
            .filter_map(|s| s.parse().ok())
            .filter(|x: &f64| x.is_finite())
            .collect();
        if let [best, streak, ..] = v[..] {
            self.run.best = best.clamp(0.0, run::CREEK);
            self.run.best_streak = streak.clamp(0.0, 10_000.0) as u32;
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let w = self.size[0] as f64 / self.ppp;
        let h = self.size[1] as f64 / self.ppp;
        vec![
            ("left".into(), [w * 0.25, h * 0.72]),
            ("right".into(), [w * 0.75, h * 0.72]),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let w = self.size[0] as f64 / self.ppp;
        let h = self.size[1] as f64 / self.ppp;
        let taps = (0..10)
            .map(|i| {
                let x = if i % 2 == 0 { 0.25 } else { 0.75 };
                info::Stroke::tap(0.4 + i as f64 * 0.3, [w * x, h * 0.72])
            })
            .collect();
        Some(info::Demo::new(
            "A lizard running on water. Tap left, right, in time.",
            taps,
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "A young basilisk runs across a creek at Corcovado, in Costa Rica, on top of the water. How does it stay up?",
            "Each foot slaps the surface, strokes down to open a pocket of air, and comes out before the pocket closes on it.",
            "Tap left for the orange foot, right for the lime, in turn. Step when the pocket's rim shows gold, and the water stands up in a crown.",
            "The strip at the top is the creek bank to bank, a stake for every metre. The red flag marks your furthest run.",
            "The rules are above.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Pepitas Rojas",
            maker: "Fernando Laverde",
            place: "Bogotá",
            year: 1979,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum()
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&run::RULES, &self.run.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.run.on.get_mut(i) {
            *o = on;
        }
    }
}

/// The museum card (Terra's card reads it before the toy opens).
pub fn museum() -> Vec<info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Pepitas Rojas",
            "Fernando Laverde, Bogotá, 1979",
            "Puppets he made himself, moved a frame at a time at home, his son on the camera. Colours on white paper, few things on the set.",
        ).at(-74.07, 4.71)
        .see(
            "Read the Cinemateca issue on him",
            "https://idartesencasa.gov.co/sites/default/files/libros_pdf/No.%2015%20-%20Febrero%20-%201985%20-%20Fernado%20Laverde.pdf",
        ),
        Exhibit::sound(
            "The marimba",
            "Costa Rica's national instrument, by decree, 1996",
            "Wooden bars over resonators, each with a hole covered in pig's intestine that buzzes when the bar is struck.",
        ).at(-85.44, 10.63)
        .see("Read about the marimba", "https://en.wikipedia.org/wiki/Marimba"),
        Exhibit::real(
            "Running on water",
            "S. Tonia Hsieh and George Lauder, Harvard, 2004",
            "They filmed young basilisks running across water. Each step is a slap, a stroke and a recovery, the foot out before its air pocket collapses.",
        ).at(-71.12, 42.37)
        .see("Read the paper", "https://pmc.ncbi.nlm.nih.gov/articles/PMC534722"),
        Exhibit::place(
            "Corcovado National Park, Osa Peninsula, Costa Rica",
            "The Sirena ranger station, on the coastal track",
            "On this Pacific coast the common basilisk keeps near rivers and streams. When the run fails, it swims.",
        )
        .see(
            "Read about the park",
            "https://en.wikipedia.org/wiki/Corcovado_National_Park",
        ),
    ]
}

toy_kit::ios_shell!(Basilisk);

#[cfg(test)]
mod tests {
    use super::*;

    /// The toy opens with its first frame five minutes into the host's clock (Terra's): the lizard's own
    /// go goes on from where the opening left it, no foot found left in the water.
    #[test]
    fn opening_late_on_the_hosts_clock_runs_on_calmly() {
        let (mut run, mut auto) = opening();
        let x = run.x;
        let mut t = 300.0;
        let mut events = Vec::new();
        while t < 301.0 {
            auto.next += run.rebase(t);
            auto.play(&mut run, t);
            run.tick(t, 1.0 / 60.0);
            events.append(&mut run.events);
            t += 1.0 / 60.0;
        }
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, Event::Caught { .. } | Event::Sink { .. })),
            "{events:?}"
        );
        assert!(events.iter().any(|e| matches!(e, Event::Step { .. })));
        assert!(
            run.ended().is_none() && run.x > x,
            "{:?} {x} to {}",
            run.stage,
            run.x
        );
        // and its trail on the water is as fresh as it was: no mark aged five minutes in a frame
        assert!(run.marks.iter().all(|m| run.t - m.t < 4.0));
    }
}
