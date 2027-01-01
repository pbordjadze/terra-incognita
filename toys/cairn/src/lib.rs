//! Cairn (a working title): the summit cairn on Cairn Gorm, in the Cairngorms, passed from friend to friend
//! by a link. Each walker adds a stone; a stone stays where its weight finds support and friction holds it,
//! and rolls off where it doesn't (`physics.rs`, `heap.rs`). A finger lays one; the arrow passes the cairn
//! on, the whole of it in the link (`heap.rs`'s bytes), and the friend who opens it finds it as the real days
//! since have left it: the summit's snow in its season, rime on the stones' west faces, a storm's gust and a
//! night's frost worked on them (`weather.rs`, from the Met Office's averages for the summit, and
//! `passage.rs`). Alone, the hill's own walkers' cairn stands, and you add yours.
//!
//! It is photographed as David Octavius Hill and Robert Adamson made their calotypes at Rock House in
//! Edinburgh (1843–47): in full sun, broad masses of light and shadow, the scene's light as silver iodide
//! takes it on a paper negative whose fibres print through, printed out in the sun on salted paper brushed
//! with silver nitrate (`scene.wgsl`, `light.wgsl`, `expose.wgsl`, `print.wgsl`). The wind gusts, carrying
//! the clouds and the spindrift and playing an Aeolian harp; the stones knock (`sound.rs`).

pub mod gfx;
mod hand;
pub mod heap;
pub mod passage;
pub mod physics;
pub mod sound;
pub mod stones;
pub mod view;
pub mod weather;
pub mod words;
pub use words::museum;

/// Where the cairn stands: the summit of Cairn Gorm (lon, lat).
pub const PLACE: (f64, f64) = (-3.6423, 57.1171);

use hand::{flat_down, Hand, LIFT, WAIT};
use heap::Heap;
use passage::Passage;
use stones::{Rng, Who};
use toy_kit::{gift, info, Ctx, Phase, PointerEvent, Synth, Toy};
use view::Layout;
use weather::{Day, Lying};

/// The exposure (s): a stone moving fast while the lens is open leaves the blur of its motion. (Hill and
/// Adamson's took seconds to minutes; this is short enough that only what moves fast blurs.)
const EXPOSURE: f64 = 0.05;

pub struct Cairn {
    heap: Heap,
    /// the hill being made, a slice at a time, until it is
    making: Option<stones::Hill>,
    gfx: gfx::Gfx,
    sound: sound::Sound,
    /// the hill's walkers dropped so far, and the steps the last one has had to settle
    built: usize,
    settling: usize,
    /// the extra moments given at the end for the heap to come still (bounded: a stone may rock for ever)
    extra: u32,
    clock: f64,
    t: f64,
    layout: Layout,
    still: bool,
    hand: Option<Hand>,
    next: u16,
    rng: Rng,
    /// a touch on the arrow, to share at the next ask; the arrow's fade
    ask: bool,
    arrow: f64,
    arrow_down: Option<u64>,
    /// how long the reader's stone has been at rest (s)
    rested: f64,
    passage: Option<Passage>,
    /// seconds since the print started coming up
    develop: f64,
    now: f64,
    today: (i64, Day, Lying),
    left_for_you: Option<String>,
    on: [bool; 4],
    drawn: Vec<gfx::Drawn>,
    order: Vec<usize>,
    drawn_t: f64,
    /// the wind's gusting (`gusts`): its slow wander, a gust coming and the gust's peak, its own random stream
    lull: f64,
    gust: f64,
    peak: f64,
    air: Rng,
    air_clock: f64,
    /// how far the wind has carried the clouds and the spindrift (m of the picture)
    drift: f64,
    /// where to set the waiting stone, and what it was worked out for
    nest: std::cell::Cell<Option<(f64, physics::V2)>>,
}

fn hit_of(k: &physics::Knock) -> sound::Hit {
    let mass = 17_000.0 * k.size.powi(3);
    // how hard: the speed the knock took out of the stone, and the weight behind it (a big stone's knock
    // carries further)
    let speed = k.impulse / mass.max(0.1);
    let weight = (mass / 40.0).sqrt().clamp(0.3, 1.6);
    sound::Hit {
        vel: (speed / 1.6 * weight).clamp(0.0, 1.0) as f32,
        size: k.size as f32,
        pan: (k.at[0] / 2.0).clamp(-1.0, 1.0) as f32,
        grate: false,
        down: false,
    }
}

impl Cairn {
    fn day_now(&self) -> f64 {
        weather::day_of(self.now)
    }

    /// The day's weather and what lies, worked out again when the day changes.
    fn weather_now(&mut self) {
        let d = self.day_now().floor() as i64;
        if d != self.today.0 {
            self.today = (d, weather::day(d), weather::lying(d));
        }
    }

    /// The hill made a few stones at a time (a few milliseconds' worth); true once it is, and the cairn
    /// stands on it.
    fn make_hill(&mut self) -> bool {
        if let Some(h) = self.making.as_mut() {
            let start = toy_kit::work_clock();
            loop {
                if h.run(8) {
                    break;
                }
                let spent = start.zip(toy_kit::work_clock()).map(|(a, now)| now - a);
                // (in the check, with no clock, a fixed share a slice)
                if spent.is_none_or(|s| s > 0.006) {
                    return false;
                }
            }
            if let Some(h) = self.making.take() {
                stones::keep_hill(h);
            }
        }
        if self.heap.metas.is_empty() {
            self.heap = Heap::bare();
        }
        true
    }

    /// The hill's walkers' stones, dropped one by one, each given its moment to settle. True when all are.
    fn build(&mut self, budget: std::time::Duration) -> bool {
        let start = toy_kit::work_clock();
        while self.built < stones::walkers().len() || self.settling > 0 {
            if self.settling == 0 {
                self.heap.clear_foot();
                self.heap.walker(self.built);
                self.built += 1;
                self.settling = 260;
            }
            self.heap.step_on(false);
            self.settling -= 1;
            if self.settling == 0 && self.built == stones::walkers().len() {
                self.heap.clear_foot();
            }
            if self.built == stones::walkers().len()
                && self.settling == 0
                && self.extra < 20
                && !self.heap.world.settled()
            {
                self.extra += 1;
                self.settling = 60;
            }
            let spent = start.zip(toy_kit::work_clock()).map(|(a, now)| now - a);
            if spent.is_some_and(|s| s > budget.as_secs_f64()) {
                return false;
            }
        }
        self.heap.world.knocks.clear();
        true
    }

    fn arrow_at(&self) -> [f64; 2] {
        let p = self.layout.points();
        [40.0, p[1] - 52.0]
    }

    /// How fast the reader's stone moves (m/s; asleep is still), if there is one.
    fn mine_moves(&self) -> Option<f64> {
        self.heap
            .loose()
            .filter(|&i| self.heap.metas[i].who == Who::Mine)
            .map(|i| {
                let b = &self.heap.world.bodies[i];
                if b.asleep {
                    0.0
                } else {
                    b.v[0].hypot(b.v[1])
                }
            })
            .reduce(f64::max)
    }

    fn physics(&mut self, dt: f64) {
        self.clock += dt;
        let gale = self.passage.as_ref().and_then(|p| p.gale.map(|g| g.0));
        let mut steps = 0;
        while self.clock >= physics::STEP && steps < 6 {
            self.clock -= physics::STEP;
            steps += 1;
            if let Some(g) = gale {
                self.heap.gust(g, true);
            } else if self.on[words::WIND] {
                self.heap.gust(self.wind_now() * 0.8, false);
            }
            if self.heap.step() {
                // a stone went down the hill: a last knock as it goes
                self.sound.hit(sound::Hit {
                    vel: 0.3,
                    size: 0.1,
                    pan: 0.0,
                    grate: false,
                    down: false,
                });
            }
        }
        if self.clock > physics::STEP {
            self.clock = 0.0;
        }
        for k in std::mem::take(&mut self.heap.world.knocks) {
            self.sound.hit(hit_of(&k));
        }
    }

    /// The wind on the summit now (m/s): the day's mean, gusting.
    fn wind_now(&self) -> f64 {
        let base = self.today.1.gust * 0.5;
        base * (1.0 + self.lull + self.gust).clamp(0.3, 2.2)
    }

    /// The wind's gusting, moved on by `dt`: a slow wander about the day's mean (a few seconds long), and
    /// now and then a gust that rises in a second and dies away in a few. What the harp sings, the
    /// spindrift and the clouds all follow it.
    fn gusts(&mut self, dt: f64) {
        if dt <= 0.0 {
            return;
        }
        // (on a fixed step of its own, so the wind is the same at any frame rate)
        const AIR: f64 = 1.0 / 60.0;
        self.air_clock = (self.air_clock + dt).min(1.0);
        while self.air_clock >= AIR {
            self.air_clock -= AIR;
            self.gust_step(AIR);
        }
    }

    fn gust_step(&mut self, dt: f64) {
        let tau = 4.0;
        // (a uniform draw has a third of a normal's variance)
        let n = self.air.range(-1.0, 1.0) * 3f64.sqrt();
        self.lull += -self.lull * dt / tau + 0.3 * (2.0 * dt / tau).sqrt() * n;
        self.lull = self.lull.clamp(-0.6, 0.8);
        if self.air.f() < dt * 0.2 {
            self.peak = self.air.range(0.35, 0.9);
        }
        self.gust += (self.peak - self.gust) * (1.0 - (-dt / 0.7).exp());
        self.peak *= (-dt / 2.0).exp();
    }

    /// The print's frame: the light, the weather lying and falling, the exposure's share.
    fn frame(&mut self, dt: f64) -> gfx::Frame {
        let (shown, lying, day) = match self.passage.as_mut() {
            Some(p) => {
                let s = p.shown();
                (s, p.lying(), weather::day(s.floor() as i64))
            }
            None => (self.day_now(), self.today.2, self.today.1),
        };
        let secs = shown * 86_400.0 + weather::EPOCH_1950;
        let (sun, strength) = view::light(secs);
        let snow_on = self.on[words::SNOW];
        let wind = if self.on[words::WIND] {
            self.wind_now()
        } else {
            0.0
        };
        let fog = if day.fog { 0.55 } else { 0.08 };
        let falling = if snow_on && !self.still && self.passage.is_none() {
            (day.snow / 8.0).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let share = if self.still {
            1.0
        } else {
            1.0 - (-dt / EXPOSURE).exp()
        };
        let top = self
            .heap
            .loose()
            .filter(|&i| self.heap.world.bodies[i].p[0].abs() < stones::CORE_HALF)
            .map(|i| self.heap.world.bodies[i].top())
            .fold(stones::CORE_TALL, f64::max);
        let gale = self.passage.as_ref().and_then(|p| p.gale.map(|g| g.0));
        let blow = gale.unwrap_or(wind);
        // spindrift: lying snow lifted once the wind passes about 7 m/s
        let spin = if snow_on && !self.still {
            ((blow - 7.0) / 14.0).clamp(0.0, 1.0) * (lying.snow / 5.0).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let k = (self.develop / passage::DEVELOP).clamp(0.0, 1.0);
        gfx::Frame {
            center: [self.layout.center[0] as f32, self.layout.center[1] as f32],
            scale: self.layout.scale as f32,
            horizon: view::HORIZON as f32,
            sun: [
                sun[0] as f32,
                sun[1] as f32,
                sun[2] as f32,
                (strength * (1.0 - 0.35 * fog)) as f32,
            ],
            weather: [
                if snow_on {
                    (lying.snow / 100.0 * 0.15).min(0.04) as f32
                } else {
                    0.0
                },
                if snow_on {
                    (lying.rime / 100.0).min(0.12) as f32
                } else {
                    0.0
                },
                fog as f32,
                falling as f32,
            ],
            time: (self.t % 10_000.0) as f32,
            gust: (wind / 50.0).min(1.0) as f32,
            develop: (k * k * (3.0 - 2.0 * k)) as f32,
            share: share as f32,
            seed: 0.37,
            meter: view::meter(sun, strength * (1.0 - 0.35 * fog)) as f32,
            lean: (0.15 + wind / 40.0) as f32,
            warm: 0.5,
            arrow: [
                (self.arrow_at()[0] * self.layout.ppp) as f32,
                (self.arrow_at()[1] * self.layout.ppp) as f32,
                self.arrow as f32,
                (self.layout.ppp * 15.0) as f32,
            ],
            more: [
                top as f32,
                (self.drift % 1000.0) as f32,
                spin as f32,
                if self.on[words::LICHEN] { 1.0 } else { 0.0 },
            ],
            puff: self.puff(),
            hand: self.hand.as_ref().map_or([0.0; 4], |h| {
                // (held in front of the cairn, the sun behind the camera: its shadow falls on the stones
                // behind it a little to the left and below)
                let r = stones::stone(h.seed).0.r;
                [
                    (h.at[0] - 0.13) as f32,
                    (h.at[1] - 0.17) as f32,
                    (r * 0.95) as f32,
                    1.0,
                ]
            }),
        }
    }

    /// The stones as the shader takes them: the core and boulders, then the loose ones from the lowest up,
    /// then the one in the hand.
    fn stones(&mut self) {
        let today = self.day_now();
        self.order.clear();
        self.order
            .extend((0..self.heap.metas.len()).filter(|&i| self.heap.metas[i].who == Who::Hill));
        let mut loose: Vec<usize> = self.heap.loose().collect();
        loose.sort_by(|&a, &b| {
            self.heap.world.bodies[a].p[1].total_cmp(&self.heap.world.bodies[b].p[1])
        });
        self.order.extend(loose);
        self.drawn.clear();
        let arriving = self.arriving();
        for &i in &self.order {
            let (b, m) = (&self.heap.world.bodies[i], &self.heap.metas[i]);
            let mut b = *b;
            let mut glint = 0.0;
            if let Some((k, p)) = arriving.zip(self.passage.as_ref()) {
                if k == i {
                    // (the friend's stone, being set down on its bed: not there until it is)
                    let Some((up, turn)) = p.set(m.seed, b.shape.r) else {
                        continue;
                    };
                    b.p[1] += up;
                    b.a += turn;
                    // (and taken whole by the negative the moment it is there, solid, not faded in over the
                    // exposure: only where it was a moment before keeps a streak of its fall)
                    if p.landed().is_none_or(|s| s < 0.5) {
                        glint = gfx::WHOLE as f64;
                    }
                }
            }
            self.drawn
                .push(drawn(&b, m.seed, (today - m.day as f64) / 365.25, glint));
        }
        if let Some(h) = &self.hand {
            // (held up in the full light, out of the cairn's shade)
            let b = stones::body(h.seed, h.at, h.a);
            self.drawn.push(drawn(&b, h.seed, 0.0, 0.35));
        } else if self.passage.is_none() {
            let b = stones::body(self.next, WAIT, flat_down(self.next));
            self.drawn.push(drawn(&b, self.next, 0.0, 0.0));
        }
    }
}

impl Cairn {
    /// The friend's stone a link brought, while the link is opening (its index).
    fn arriving(&self) -> Option<usize> {
        self.passage.as_ref()?;
        self.heap
            .loose()
            .filter(|&i| self.heap.metas[i].who == Who::Sender)
            .last()
    }

    /// The puff of snow knocked off the friend's stone's bed as it comes down on it: where (m), seconds
    /// since, the stone's reach (m); seconds below 0 when there is none.
    fn puff(&self) -> [f32; 4] {
        let at = self
            .arriving()
            .zip(self.passage.as_ref().and_then(|p| p.landed()));
        at.map_or([0.0, 0.0, -1.0, 0.0], |(i, s)| {
            let b = &self.heap.world.bodies[i];
            [
                b.p[0] as f32,
                (b.p[1] - 0.45 * b.shape.r) as f32,
                s as f32,
                b.shape.r as f32,
            ]
        })
    }

    /// The knock of the friend's stone coming down on its bed, once, as it lands.
    fn set_knock(&mut self, before: Option<f64>) {
        let Some(i) = self.arriving() else {
            return;
        };
        let now = self.passage.as_ref().and_then(|p| p.landed());
        if before.is_none() && now.is_some() {
            let b = &self.heap.world.bodies[i];
            self.sound.hit(sound::Hit {
                vel: 1.0,
                size: b.shape.r as f32,
                pan: (b.p[0] / 2.0).clamp(-1.0, 1.0) as f32,
                grate: false,
                down: true,
            });
        }
    }
}

fn drawn(b: &physics::Body, seed: u16, age: f64, glint: f64) -> gfx::Drawn {
    let mut corners = [[0.0f32; 2]; 10];
    for (c, v) in corners.iter_mut().zip(&b.shape.v[..b.shape.n]) {
        *c = [v[0] as f32, v[1] as f32];
    }
    gfx::Drawn {
        p: [b.p[0] as f32, b.p[1] as f32],
        a: b.a.rem_euclid(std::f64::consts::TAU) as f32,
        r: b.shape.r as f32,
        corners,
        n: b.shape.n,
        seed: (seed as f32 / 65_535.0),
        age: age.clamp(0.0, 200.0) as f32,
        glint: glint as f32,
    }
}

impl Toy for Cairn {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let mut c = Cairn {
            heap: Heap::empty(),
            making: (!stones::hill_made()).then(stones::Hill::new),
            gfx: gfx::Gfx::new(&ctx.gpu),
            sound: sound::Sound::default(),
            built: 0,
            settling: 0,
            extra: 0,
            clock: 0.0,
            t: 0.0,
            layout: Layout::new(size, ctx.ppp),
            still: ctx.reduce_motion,
            hand: None,
            next: stones::handy(1843),
            rng: Rng::new(0xCA12),
            ask: false,
            arrow: 0.0,
            arrow_down: None,
            rested: 0.0,
            passage: None,
            develop: 0.0,
            now: gift::now(),
            today: (i64::MIN, Day::default(), Lying::default()),
            left_for_you: None,
            on: [true; 4],
            drawn: Vec::with_capacity(gfx::MOST),
            order: Vec::with_capacity(gfx::MOST),
            drawn_t: 0.0,
            lull: 0.0,
            gust: 0.0,
            peak: 0.0,
            air: Rng::new(0xA1E0),
            air_clock: 0.0,
            drift: 0.0,
            nest: std::cell::Cell::new(None),
        };
        c.sound.on.set(1.0);
        c.weather_now();
        Ok(c)
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        if !self.make_hill() {
            return false;
        }
        let built = self.build(std::time::Duration::from_millis(6));
        self.gfx.ready() && built
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.layout = Layout::new([ctx.width.max(1), ctx.height.max(1)], ctx.ppp);
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        if !(e.x.is_finite() && e.y.is_finite()) {
            return;
        }
        // a touch while the days pass hurries them on
        if let Some(p) = self.passage.as_mut() {
            if e.phase == Phase::Down {
                p.clock = p.clock.max(passage::DEVELOP + 60.0);
            }
            return;
        }
        match e.phase {
            Phase::Down => self.down(&e),
            Phase::Move => self.moved(&e),
            Phase::Up | Phase::Cancel => self.up(ctx, &e),
        }
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, dt: f64) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        self.t = t;
        self.now = gift::now();
        self.weather_now();
        if self.make_hill() && (self.built < stones::walkers().len() || self.settling > 0) {
            self.build(std::time::Duration::from_millis(4));
        }
        self.develop += dt;
        self.gusts(dt);
        let mut days = 0.0;
        if let Some(p) = self.passage.as_mut() {
            let before = p.shown();
            let landed = p.landed();
            p.run(dt, &mut self.heap);
            days = p.shown() - before;
            self.set_knock(landed);
            if self.passage.as_ref().is_some_and(Passage::done) {
                self.passage = None;
            }
        }
        // the clouds go with the wind, and race as the days run by
        let carried = if self.on[words::WIND] {
            self.wind_now()
        } else {
            0.0
        };
        self.drift += dt * carried * 0.0025 + days * 0.04;
        self.physics(dt);
        // (the reader's stone at rest for half a second: not a stone at the top of a bounce)
        // (rocking a hair in the gusts counts as at rest; only a real move starts it again)
        self.rested = match self.mine_moves() {
            Some(v) if v < 0.06 => self.rested + dt,
            Some(v) if v < 0.25 => self.rested,
            _ => 0.0,
        };
        let want = if self.hand.is_none() && self.passage.is_none() && self.rested > 0.5 {
            1.0
        } else {
            0.0
        };
        self.arrow += (want - self.arrow) * (1.0 - (-dt / 0.3).exp());
        let wind = if self.on[words::WIND] {
            self.wind_now()
        } else {
            0.0
        };
        let gale = self.passage.as_ref().and_then(|p| p.gale.map(|g| g.0));
        let hush = self.passage.as_ref().map_or(1.0, Passage::hush);
        self.sound
            .wind
            .set((gale.unwrap_or(wind) / 30.0 * hush).clamp(0.0, 1.0) as f32);
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        // the exposure's share is the time since the last frame drawn (a check draws only some)
        let dt = (self.t - self.drawn_t).clamp(0.0, 10.0);
        self.drawn_t = self.t;
        let f = self.frame(dt);
        self.stones();
        self.gfx
            .draw(&ctx.gpu, target, [ctx.width, ctx.height], &f, &self.drawn);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        let bytes = self.heap.encode(self.now);
        Some(bytes.iter().map(|b| format!("{b:02x}")).collect())
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let s = saved.trim();
        if !s.len().is_multiple_of(2) || s.len() > 4 * gift::MOST {
            return;
        }
        let bytes: Option<Vec<u8>> = (0..s.len() / 2)
            .map(|i| {
                s.get(2 * i..2 * i + 2)
                    .and_then(|h| u8::from_str_radix(h, 16).ok())
            })
            .collect();
        if let Some((heap, _)) = bytes.and_then(|b| Heap::decode(&b, self.now)) {
            self.heap = heap;
            self.built = stones::walkers().len();
            self.settling = 0;
            self.hand = None;
            self.passage = None;
        }
    }

    fn take_share(&mut self) -> Option<gift::Share> {
        if !std::mem::take(&mut self.ask) {
            return None;
        }
        Some(gift::Share {
            toy: "cairn".into(),
            bytes: self.heap.encode(self.now),
            words: words::SHARE.into(),
        })
    }

    fn received(&mut self, _ctx: &mut Ctx, g: gift::Gift) -> bool {
        if g.toy != "cairn" {
            return false;
        }
        let Some((heap, sent)) = Heap::decode(&g.bytes, self.now) else {
            return false;
        };
        let (from, to) = (weather::day_of(sent), self.day_now());
        self.heap = heap;
        self.built = stones::walkers().len();
        self.settling = 0;
        self.hand = None;
        self.ask = false;
        self.arrow = 0.0;
        self.passage = Some(Passage::new(from, to));
        self.left_for_you = Some(words::left_for_you(to - from));
        // (the print comes up from the bare paper only when the toy opens: a link opened in a toy already
        // showing its print takes the friend's cairn into it, never back to a blank sheet)
        self.gfx.restart(1.0);
        true
    }

    fn title(&self) -> Option<String> {
        self.left_for_you.clone()
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let l = &self.layout;
        // (where a finger goes to hold a stone just over that place: it hangs LIFT above the finger)
        let hold = |w: physics::V2| {
            let p = l.point(w);
            [p[0], p[1] + LIFT]
        };
        let nest = self.nest();
        vec![
            // (a hand's breadth over its nest: let go there it drops, knocks and settles)
            ("top".into(), hold([nest[0], nest[1] + hand::DROP])),
            (
                "shoulder".into(),
                hold([-0.42, stones::core_top(-0.42) + 0.3]),
            ),
            ("edge".into(), hold([0.8, stones::core_top(0.8) + 0.25])),
            ("ground".into(), l.point(WAIT)),
            ("arrow".into(), self.arrow_at()),
        ]
    }

    fn buttons(&self, _ctx: &Ctx) -> Vec<(String, [f64; 2])> {
        if self.arrow > 0.5 {
            vec![("Pass the cairn on".into(), self.arrow_at())]
        } else {
            Vec::new()
        }
    }

    fn press(&mut self, _ctx: &mut Ctx, i: usize, _t: f64) {
        if i == 0 && self.arrow > 0.5 {
            self.ask = true;
        }
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let l = &self.layout;
        let from = l.point(WAIT);
        let nest = self.nest();
        let top = l.point([nest[0], nest[1] + hand::DROP]);
        let to = [top[0], top[1] + LIFT];
        Some(info::Demo::new(
            words::DEMO,
            vec![info::Stroke::drag(0.4, 1.6, from, to)],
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

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&words::SWITCHES, &self.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        let Some(o) = self.on.get_mut(i) else {
            return;
        };
        *o = on;
        if i == words::FRICTION {
            self.heap.world.mu = if on { physics::MU } else { 0.08 };
            let loose: Vec<usize> = self.heap.loose().collect();
            for k in loose {
                self.heap.world.bodies[k].wake();
            }
        }
        if i == words::WIND {
            self.sound.on.set(if on { 1.0 } else { 0.0 });
        }
    }
}

toy_kit::ios_shell!(Cairn);
