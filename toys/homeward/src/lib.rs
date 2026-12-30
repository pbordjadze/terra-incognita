//! Homeward (a working title): the salt pan near Maharès, Tunisia, where Rüdiger Wehner's teams have
//! studied the desert ant *Cataglyphis fortis*. A forager wanders out in loops over the featureless crust
//! until it finds a dead insect, then runs straight home: it has kept count of its steps and its bearing by
//! the sky the whole way (path integration). Before it runs, the reader points the way home with a pencil,
//! by turning the phone (its compass) or by dragging; the pencil draws its line the length of the true way
//! home while the ant runs its own, and where the line ends is the reader's mark, beside the nest. Pass the
//! phone: the guesses stay round the nest, each with its player's sign, ringed when as good as the ant's. Left alone, a ghost hand guesses.
//!
//! Shot a frame at a time as objects on a table (`camera.rs`, `stage.rs`), as Mongi Sancho made Tunisia's
//! first animated film, *La rentrée des classes* (1965), with objects moved between frames.

mod board;
mod camera;
pub mod round;
mod sound;
mod stage;
mod table;
pub mod walk;

use std::sync::Arc;

use camera::{Camera, FRAMES_HZ, ON_TWOS, SHEET};
use round::{wrap, Hands, Happened, Round, Stage, RULES};
use stage::View;
use toy_kit::backdrop::BackdropParams;
use toy_kit::chrome::Haptic;
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, PointerEvent, Toy};

/// Where it is: the salt flats by Maharès, south of Sfax (lon, lat), as the field studies give it.
pub const PLACE: (f64, f64) = (10.54, 34.53);
pub const SEED: u64 = 0xCA7A_6119;

/// The screen's width close in, metres of salt.
const SPAN: f64 = 5.0;
/// Toward the lamp, on the table: the sun low in the south-west of the screen's upper left.
const SUN: [f32; 2] = [-0.6, -0.8];

struct Finger {
    id: u64,
    at: [f64; 2],
    /// It came down to call the next ant: it points nothing in that ant's round.
    called: bool,
}

/// Whether the reader can point the pencil now: from the ant's coming out to its setting off home.
fn pointing(s: Stage) -> bool {
    matches!(s, Stage::Emerge | Stage::Out | Stage::Find | Stage::Aim)
}

pub struct Homeward {
    round: Round,
    camera: Option<Camera>,
    ears: Arc<sound::Ears>,
    center: [f64; 2],
    span: f64,
    t: f64,
    origin: Option<f64>,
    size_pt: [f64; 2],
    finger: Option<Finger>,
    /// Where the last touch came down, until the round has taken it (a tap that is up again before the
    /// frame still points).
    tap_at: Option<[f64; 2]>,
    /// The table knocked by a tap while the ant runs or searches: seconds since.
    knocked: f64,
    /// The ant as last set on the table (it is moved on fours, the rest on twos), and that setup's number.
    ant_set: Option<(i64, stage::AntSet)>,
    /// Released this frame during the aim.
    let_go: bool,
    /// A touch, shake or turn asking for the next round.
    next: bool,
    /// The tilt the round began with (the reader's own way of holding the phone), eased.
    level: Option<[f64; 3]>,
    /// The heading the aim began with, the pencil's angle then, whether the heading has moved it, and the
    /// last heading and how long it has held still.
    aim_from: Option<(f64, f64)>,
    aim_engaged: bool,
    heading_last: Option<f64>,
    held: f64,
    rest_heading: Option<f64>,
    still: bool,
    acc: f64,
}

/// The round's step, seconds.
const STEP: f64 = 1.0 / 120.0;

impl Homeward {
    fn px_a_metre(&self) -> f64 {
        self.size_pt[0] / self.span
    }

    /// A world point in screen points.
    fn pt(&self, w: [f64; 2]) -> [f64; 2] {
        let k = self.px_a_metre();
        [
            (w[0] - self.center[0]) * k + self.size_pt[0] * 0.5,
            (w[1] - self.center[1]) * k + self.size_pt[1] * 0.5,
        ]
    }

    /// A point 120 points from the ant, the true way home turned by `off` radians.
    fn toward_home(&self, off: f64) -> [f64; 2] {
        let a = self.pt(self.round.ant.p);
        let p = self.round.ant.p;
        let h = (-p[1]).atan2(-p[0]) + off;
        [a[0] + h.cos() * 120.0, a[1] + h.sin() * 120.0]
    }

    /// The lean the outward walk follows: the phone's tilt from how it was held when the round began.
    fn steer(&mut self, ctx: &Ctx, dt: f64) -> [f64; 2] {
        let Some(g) = ctx
            .sensors
            .gravity
            .filter(|g| g.iter().all(|v| v.is_finite()))
        else {
            return [0.0, 0.0];
        };
        let lv = self.level.get_or_insert(g);
        // the neutral follows the hand slowly (a sofa is not a table)
        let k = (dt * 0.05).min(1.0);
        for i in 0..3 {
            lv[i] += (g[i] - lv[i]) * k;
        }
        let d = [(g[0] - lv[0]) * 3.5, -(g[1] - lv[1]) * 3.5];
        let m = (d[0] * d[0] + d[1] * d[1]).sqrt();
        if m > 1.0 {
            [d[0] / m, d[1] / m]
        } else {
            d
        }
    }

    /// Where the reader points the pencil, if they do: from the ant toward a finger on the screen (or the
    /// touch just made), else the phone's heading turned from where it was when the ant came out (turn
    /// right, the pencil turns right). The second is whether it has been held still a moment in the aim.
    fn aim(&mut self, ctx: &Ctx, dt: f64) -> (Option<f64>, bool) {
        let held = self.finger.as_ref().filter(|f| !f.called).map(|f| f.at);
        if let Some(at) = held.or(self.tap_at.take()) {
            // the heading takes up again from wherever the finger left the pencil
            self.aim_from = None;
            self.aim_engaged = self.round.touched;
            let a = self.pt(self.round.ant.p);
            let d = [at[0] - a[0], at[1] - a[1]];
            if d[0].abs() + d[1].abs() > 4.0 {
                return (Some(d[1].atan2(d[0])), false);
            }
            // a touch on the ant itself: the pencil is set down the way it was
            return (Some(self.round.aim), false);
        }
        let Some(h) = ctx.sensors.heading.filter(|h| h.is_finite()) else {
            return (None, false);
        };
        let (h0, a0) = *self.aim_from.get_or_insert((h, self.round.aim));
        let turned = wrap((h - h0).to_radians());
        if !self.aim_engaged && !self.round.touched {
            if turned.abs() <= 0.07 {
                return (None, false);
            }
            // the stillness counts only from here: a slow, careful turn is not a choice made
            self.aim_engaged = true;
            self.heading_last = None;
        }
        // still: within 2.5° of where it came to rest (a compass's own jitter is not a turn); counted only
        // once the ant waits for the way
        let anchor = *self.heading_last.get_or_insert(h);
        if wrap((h - anchor).to_radians()).abs() > 0.044 || self.round.stage != Stage::Aim {
            self.heading_last = Some(h);
            self.held = 0.0;
        } else {
            self.held += dt;
        }
        // held still a moment, once turned: that is the way chosen
        (Some(a0 + turned), self.held > 1.2)
    }

    fn hands(&mut self, ctx: &Ctx, dt: f64) -> Hands {
        let mut hands = Hands::default();
        match self.round.stage {
            Stage::Out | Stage::Emerge | Stage::Find => {
                hands.steer = self.steer(ctx, dt);
                hands.aim = self.aim(ctx, dt).0;
            }
            Stage::Aim => {
                let (a, steady) = self.aim(ctx, dt);
                hands.aim = a;
                hands.commit = self.let_go || steady;
            }
            Stage::Rest => {
                // a turn of the phone, a touch or a shake: the next ant
                if let Some(h) = ctx.sensors.heading.filter(|h| h.is_finite()) {
                    let h0 = *self.rest_heading.get_or_insert(h);
                    if wrap((h - h0).to_radians()).abs() > 0.45 {
                        self.next = true;
                    }
                }
                hands.next = self.next;
            }
            _ => {}
        }
        hands
    }

    fn react(&mut self, ctx: &mut Ctx, h: &Happened) {
        let e = &self.ears;
        e.strides.add(h.strides as f32);
        e.turned.add(h.turned as f32);
        e.aim.set(self.round.aim as f32);
        e.drawing.set(if h.drawing { 1.0 } else { 0.0 });
        e.running.set(if self.round.stage == Stage::Run {
            1.0
        } else {
            0.0
        });
        if h.found {
            e.found.add(1.0);
            ctx.feel(Haptic::Tick);
        }
        if h.committed {
            e.committed.add(1.0);
            ctx.feel(Haptic::Soft);
        }
        if h.marked {
            e.marked.add(1.0);
            ctx.feel(Haptic::Firm);
        }
        if h.home {
            e.home.add(1.0);
            ctx.feel(Haptic::Soft);
        }
        if let Some((ring, good)) = h.verdict {
            e.verdict.set(ring as f32 + 1.0);
            e.good.set(if good { 1.0 } else { 0.0 });
            e.flag.set(if self.round.beat_flag { 1.0 } else { 0.0 });
            if self.round.beat_flag {
                ctx.feel(Haptic::Firm);
            }
            e.judged.add(1.0);
            if good {
                ctx.feel(Haptic::Firm);
            }
        }
        if h.began {
            e.began.add(1.0);
            self.next = false;
            self.level = ctx.sensors.gravity;
            self.rest_heading = None;
        }
        if !pointing(self.round.stage) || h.began {
            self.tap_at = None;
            self.aim_from = None;
            self.aim_engaged = false;
            self.heading_last = None;
            self.held = 0.0;
        }
    }

    /// Where the camera looks and how much of the salt it takes in.
    fn frame(&self) -> ([f64; 2], f64) {
        let r = &self.round;
        match r.stage {
            Stage::Emerge => ([0.0, 0.0], SPAN),
            Stage::Out | Stage::Find | Stage::Aim => {
                let (s, c) = r.ant.dir.sin_cos();
                ([r.ant.p[0] + c * 0.5, r.ant.p[1] + s * 0.5], SPAN)
            }
            Stage::Run => self.fit(),
            _ => self.board(),
        }
    }

    /// The board round the nest once the run is over: the hole in the middle, this round's guess, the ant
    /// and the guesses kept (those within the rings), with a margin.
    fn board(&self) -> ([f64; 2], f64) {
        let r = &self.round;
        let mut far = round::len(r.line_end()).max(round::len(r.ant.p)).max(2.5);
        for (_, m) in r.kept() {
            let d = round::len(m.at);
            if d <= round::RINGS[round::RINGS.len() - 1] {
                far = far.max(d);
            }
        }
        let aspect = self.size_pt[0] / self.size_pt[1].max(1.0);
        let span = (far * 2.5 * aspect.max(1.0) + 1.0).clamp(SPAN, 80.0);
        ([0.0, 0.0], span)
    }

    /// The whole round in view: the nest, the way out, the ant, the pencil's line and the marks.
    fn fit(&self) -> ([f64; 2], f64) {
        let r = &self.round;
        let mut lo = [0.0f64, 0.0];
        let mut hi = [0.0f64, 0.0];
        let mut take = |p: [f64; 2]| {
            for i in 0..2 {
                lo[i] = lo[i].min(p[i]);
                hi[i] = hi[i].max(p[i]);
            }
        };
        for p in r.trace.iter().step_by(6) {
            take(*p);
        }
        let (s, c) = r.aim.sin_cos();
        take([r.pickup[0] + c * r.home_len, r.pickup[1] + s * r.home_len]);
        take(r.ant.p);
        take(r.est);
        for (_, m) in r.kept() {
            take(m.at);
        }
        let aspect = self.size_pt[0] / self.size_pt[1].max(1.0);
        let w = (hi[0] - lo[0]).max((hi[1] - lo[1]) * aspect);
        let span = (w * 1.3 + 1.5).clamp(SPAN, 80.0);
        ([(lo[0] + hi[0]) * 0.5, (lo[1] + hi[1]) * 0.5], span)
    }

    fn follow(&mut self, dt: f64) {
        let (c, s) = self.frame();
        let k = 1.0 - (-dt * 3.0).exp();
        let ks = 1.0 - (-dt * 1.4).exp();
        self.center = [
            self.center[0] + (c[0] - self.center[0]) * k,
            self.center[1] + (c[1] - self.center[1]) * k,
        ];
        self.span += (s - self.span) * ks;
        if !(self.center[0].is_finite() && self.center[1].is_finite() && self.span.is_finite()) {
            self.center = [0.0, 0.0];
            self.span = SPAN;
        }
    }

    /// Sets the table for setup `n` and photographs it.
    fn shoot(&mut self, ctx: &Ctx, n: i64) {
        let ppp = ctx.ppp as f32;
        let Some(size) = self
            .camera
            .as_ref()
            .map(|c| [c.size[0] as f32, c.size[1] as f32])
        else {
            return;
        };
        let frame_n = if self.still {
            None
        } else {
            Some(n.rem_euclid(1 << 30) as u32)
        };
        // a knock on the table jolts the whole set for the next setup or two
        let jolt = if self.knocked < 0.25 && frame_n.is_some() {
            let a = hash01(n.rem_euclid(1 << 30) as u32, 77) as f64 * std::f64::consts::TAU;
            let d = 5.0 * ppp as f64 * SHEET / (size[0] as f64 / self.span);
            [a.cos() * d, a.sin() * d]
        } else {
            [0.0, 0.0]
        };
        // the ant is moved on fours, every other setup: the hand's slowest work
        let r = &self.round;
        let stale = self
            .ant_set
            .as_ref()
            .is_none_or(|(at, _)| n - at >= 2 || n < *at || frame_n.is_none());
        if stale {
            self.ant_set = Some((
                n,
                stage::AntSet {
                    p: r.ant.p,
                    dir: r.ant.dir,
                    stride: r.ant.stride,
                    up: r.ant.up,
                    carrying: r.ant.carrying && r.stage != Stage::Home,
                },
            ));
        }
        let ant = self.ant_set.as_ref().map(|(_, a)| *a);
        let Some(cam) = self.camera.as_mut() else {
            return;
        };
        let v = View {
            center: [self.center[0] + jolt[0], self.center[1] + jolt[1]],
            scale: size[0] as f64 / self.span,
            size,
            pt: ppp * SHEET as f32,
            sun: SUN,
            n: frame_n,
        };
        let Some(ant) = ant else {
            return;
        };
        table::set_table(&mut cam.painter, &v, &self.round, &ant);
        // the table itself is knocked a little between setups, not quite where it lay
        let r = |k: u32| frame_n.map_or(0.5, |n| hash01(n, k + 10));
        let knock = [
            (r(1) - 0.5) as f64 * 1.6 * v.pt as f64 / v.scale,
            (r(2) - 0.5) as f64 * 1.6 * v.pt as f64 / v.scale,
        ];
        let salt = BackdropParams {
            time: 0.0,
            scale: v.scale as f32,
            center: [
                (v.center[0] + knock[0]) as f32,
                (v.center[1] + knock[1]) as f32,
            ],
            p: [SUN[0], SUN[1], v.pt, 0.0, 0.0, 0.0, 0.0, 0.0],
        };
        cam.shoot(&ctx.gpu, &salt);
    }

    /// Projector frame `n`'s exposure, grain and weave (each setup is shown for two of them).
    fn expose(&mut self, ppp: f32, n: i64) {
        let still = self.still;
        let Some(cam) = self.camera.as_mut() else {
            return;
        };
        let frame_n = (!still).then_some(n.rem_euclid(1 << 30) as u32);
        let r = |k: u32| frame_n.map_or(0.5, |n| hash01(n, k));
        cam.exposure = camera::Exposure {
            exposure: 1.0 + (r(1) - 0.5) * 0.09,
            weave: [(r(2) - 0.5) * 0.8 * ppp, (r(3) - 0.5) * 1.4 * ppp],
            seed: (n.rem_euclid(997)) as f32,
            dust: if frame_n.is_none() {
                0.0
            } else {
                0.02 + if r(4) < 0.08 { 0.1 } else { 0.0 }
            },
        };
    }
}

fn hash01(n: u32, k: u32) -> f32 {
    let mut x = n.wrapping_mul(0x27D4_EB2D) ^ k.wrapping_mul(0x1656_67B1);
    x ^= x >> 15;
    x = x.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 13;
    (x & 0xFF_FFFF) as f32 / 16_777_216.0
}

impl Toy for Homeward {
    fn senses(&self) -> toy_kit::Senses {
        // the compass points the pencil, the tilt leans the ant's walk out
        toy_kit::Senses {
            shake: true,
            gravity: true,
            field: false,
            heading: true,
        }
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        Ok(Homeward {
            round: Round::new(SEED),
            camera: Some(Camera::new(&ctx.gpu, [ctx.width.max(1), ctx.height.max(1)])),
            ears: Default::default(),
            center: [0.0, 0.0],
            span: SPAN,
            t: 0.0,
            origin: None,
            size_pt: ctx.points(),
            finger: None,
            tap_at: None,
            knocked: 9.0,
            ant_set: None,
            let_go: false,
            next: false,
            level: None,
            aim_from: None,
            aim_engaged: false,
            heading_last: None,
            held: 0.0,
            rest_heading: None,
            still: ctx.reduce_motion,
            acc: 0.0,
        })
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.camera.as_mut().is_none_or(|c| c.ready())
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size_pt = ctx.points();
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        if !(e.x.is_finite() && e.y.is_finite()) {
            return;
        }
        let p = [e.x, e.y];
        match e.phase {
            toy_kit::Phase::Down => {
                self.finger = Some(Finger {
                    id: e.id,
                    at: p,
                    called: self.round.stage == Stage::Rest,
                });
                // every touch answers at once: the pencil set down pointing at it and plucked, the next
                // ant at the end, a knock on the table while this one runs or searches
                let stage = self.round.stage;
                if pointing(stage) {
                    self.tap_at = Some(p);
                    self.ears.tapped.add(1.0);
                } else if stage == Stage::Rest {
                    self.next = true;
                } else {
                    self.knocked = 0.0;
                    self.ears.knocked.add(1.0);
                }
                ctx.feel(Haptic::Tick);
            }
            toy_kit::Phase::Move => {
                if let Some(f) = self.finger.as_mut().filter(|f| f.id == e.id) {
                    f.at = p;
                }
            }
            _ => {
                if let Some(f) = self.finger.take() {
                    if f.id != e.id {
                        self.finger = Some(f);
                    } else if self.round.stage == Stage::Aim && !f.called {
                        // let go in the aim: that is the way
                        self.tap_at = self.tap_at.or(Some(f.at));
                        self.let_go = true;
                    }
                }
            }
        }
    }

    fn shaken(&mut self, _ctx: &mut Ctx) {
        if self.round.stage == Stage::Rest {
            self.next = true;
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t - *self.origin.get_or_insert(t);
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        let hands = self.hands(ctx, dt);
        // the round runs in fixed steps, so it plays the same at any frame rate
        self.acc = (self.acc + dt).min(0.2);
        let mut h = Happened::default();
        let mut first = true;
        while self.acc >= STEP {
            self.acc -= STEP;
            let mut hs = hands;
            if !first {
                hs.commit = false;
                hs.next = false;
            }
            first = false;
            h.merge(&self.round.step(STEP, &hs));
            self.let_go = false;
        }
        if !self.round.sane() {
            let (marks, marked, player) = (self.round.marks, self.round.marked, self.round.player);
            self.round = Round::new(SEED ^ self.round.rounds);
            (self.round.marks, self.round.marked, self.round.player) = (marks, marked, player);
        }
        self.react(ctx, &h);
        self.follow(dt);
        self.knocked += dt;
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let screen = [ctx.width.max(1), ctx.height.max(1)];
        if self.camera.as_ref().is_none_or(|c| c.screen != screen) {
            self.camera = Some(Camera::new(&ctx.gpu, screen));
        }
        // animated on twos: each setup is photographed twice, the projector's frames each their own
        let n = (self.t * FRAMES_HZ).floor() as i64;
        let setup = n.div_euclid(ON_TWOS);
        if self.camera.as_ref().is_some_and(|c| c.shot != Some(setup)) {
            self.shoot(ctx, setup);
            if let Some(c) = self.camera.as_mut() {
                c.shot = Some(setup);
            }
        }
        if self.camera.as_ref().is_some_and(|c| c.exposed != Some(n)) {
            self.expose(ctx.ppp as f32, n);
            if let Some(c) = self.camera.as_mut() {
                c.exposed = Some(n);
            }
        }
        if let Some(c) = self.camera.as_mut() {
            c.project(&ctx.gpu, target, ctx.ppp as f32, self.still);
        }
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn synth(&mut self) -> Option<Box<dyn toy_kit::Synth>> {
        Some(Box::new(sound::Sound::new(self.ears.clone())))
    }

    fn save(&self) -> Option<String> {
        Some(self.round.save())
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        self.round.restore(saved);
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        vec![
            ("ant".into(), self.pt(self.round.ant.p)),
            ("nest".into(), self.pt([0.0, 0.0])),
            // a little way from the ant toward the nest, and a guess a little off it (for plans)
            ("homeward".into(), self.toward_home(0.0)),
            ("homeward-off".into(), self.toward_home(0.3)),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let a = self.pt(self.round.ant.p);
        let r = self.size_pt[0].min(self.size_pt[1]) * 0.3;
        Some(info::Demo::new(
            "A desert ant far from home. Turn to point the way. Or drag.",
            vec![info::Stroke::drag(
                0.4,
                2.4,
                [a[0] + r, a[1]],
                [a[0], a[1] - r],
            )],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "La rentrée des classes, objects moved a frame at a time",
            maker: "Mongi Sancho",
            place: "Tunis",
            year: 1965,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        words::museum()
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(words::rules())
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&RULES, &self.round.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.round.on.get_mut(i) {
            *o = on;
        }
    }
}

mod words;

toy_kit::ios_shell!(Homeward);
