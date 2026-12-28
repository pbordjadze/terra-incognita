//! Cairn (a working title): the summit cairn on Cairn Gorm, in the Cairngorms, passed from friend to friend
//! by a link. Each walker adds a stone; a stone stays where its weight finds support and friction holds it,
//! and rolls off where it doesn't (`physics.rs`, `heap.rs`). A finger lays one; the arrow passes the cairn
//! on, the whole of it in the link (`heap.rs`'s bytes), and the friend who opens it finds it as the real days
//! since have left it: the summit's snow in its season, rime on the stones' west faces, a storm's gust and a
//! night's frost worked on them (`weather.rs`, from the Met Office's averages for the summit, and
//! `passage.rs`). Alone, the hill's own walkers' cairn stands, and you add yours.
//!
//! It is photographed as David Octavius Hill and Robert Adamson made their calotypes at Rock House in
//! Edinburgh (1843–47): the scene's light as silver iodide takes it, exposed over seconds so that what
//! moves leaves a ghost, on a paper negative whose sky is inked out, printed out in the sun on salted
//! paper brushed with silver nitrate (`scene.wgsl`, `expose.wgsl`, `print.wgsl`). The wind plays an Aeolian
//! harp; the stones clack (`sound.rs`).

pub mod gfx;
pub mod heap;
pub mod passage;
pub mod physics;
pub mod sound;
pub mod stones;
pub mod view;
pub mod weather;
pub mod words;

use heap::Heap;
use passage::Passage;
use stones::{Meta, Rng, Who};
use toy_kit::{gift, info, Ctx, Phase, PointerEvent, Synth, Toy};
use view::Layout;
use weather::{Day, Lying};

/// The exposure (s): a stone moved while the lens is open leaves its ghost.
const EXPOSURE: f64 = 0.45;
/// How far above the finger a lifted stone hangs (points), so the finger doesn't hide it.
const LIFT: f64 = 46.0;

/// A stone in the hand.
struct Hand {
    id: u64,
    seed: u16,
    at: physics::V2,
    a: f64,
    v: physics::V2,
    last: (f64, physics::V2),
    /// a second finger turning it: its id and the angle of the line between the fingers
    twist: Option<(u64, f64, [f64; 2])>,
    finger: [f64; 2],
}

pub struct Cairn {
    heap: Heap,
    gfx: gfx::Gfx,
    sound: sound::Sound,
    /// the hill's walkers dropped so far, and the steps the last one has had to settle
    built: usize,
    settling: usize,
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
}

fn hit_of(k: &physics::Knock) -> sound::Hit {
    let mass = 17_000.0 * k.size.powi(3);
    sound::Hit {
        vel: (k.impulse / mass.max(0.1) / 1.6).clamp(0.0, 1.0) as f32,
        size: k.size as f32,
        pan: (k.at[0] / 2.0).clamp(-1.0, 1.0) as f32,
        grate: false,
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

    /// The hill's walkers' stones, dropped one by one, each given its moment to settle. True when all are.
    fn build(&mut self, budget: std::time::Duration) -> bool {
        let start = toy_kit::wall_clock();
        while self.built < stones::walkers().len() || self.settling > 0 {
            if self.settling == 0 {
                self.heap.walker(self.built);
                self.built += 1;
                self.settling = 260;
            }
            self.heap.step();
            self.settling -= 1;
            if self.built == stones::walkers().len()
                && self.settling == 0
                && !self.heap.world.settled()
            {
                self.settling = 60;
            }
            if toy_kit::wall_clock() - start > budget.as_secs_f64() {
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

    fn mine_rests(&self) -> bool {
        self.heap
            .loose()
            .any(|i| self.heap.metas[i].who == Who::Mine && self.heap.world.bodies[i].asleep)
    }

    fn release(&mut self, ctx: &mut Ctx) {
        let Some(h) = self.hand.take() else {
            return;
        };
        let m = Meta {
            seed: h.seed,
            day: self.day_now().clamp(0.0, u16::MAX as f64) as u16,
            who: Who::Mine,
        };
        let i = self.heap.put(m, h.at, h.a);
        // a stone is set down, not thrown: most of the hand's speed stays with the hand
        let v = [
            (h.v[0] * 0.3).clamp(-0.5, 0.5),
            (h.v[1] * 0.3).clamp(-0.5, 0.2),
        ];
        self.heap.world.bodies[i].v = v;
        self.next = (self.rng.next() & 0xffff) as u16;
        self.left_for_you = None;
        ctx.haptic();
    }

    fn down(&mut self, e: &PointerEvent) {
        let a = self.arrow_at();
        if self.hand.is_none() && self.arrow > 0.5 && (e.x - a[0]).hypot(e.y - a[1]) < 34.0 {
            self.arrow_down = Some(e.id);
        } else if let Some(h) = self.hand.as_mut() {
            if h.twist.is_none() && h.id != e.id {
                let d = [e.x - h.finger[0], e.y - h.finger[1]];
                h.twist = Some((e.id, d[1].atan2(d[0]), [e.x, e.y]));
            }
        } else {
            self.grab(e);
        }
    }

    fn moved(&mut self, e: &PointerEvent) {
        let w = self.layout.world([e.x, e.y - LIFT]);
        let Some(h) = self.hand.as_mut() else {
            return;
        };
        if h.id == e.id {
            let dt = (e.t - h.last.0).max(1e-3);
            let v = [(w[0] - h.last.1[0]) / dt, (w[1] - h.last.1[1]) / dt];
            h.v = [h.v[0] * 0.6 + v[0] * 0.4, h.v[1] * 0.6 + v[1] * 0.4];
            h.last = (e.t, w);
            h.at = [
                w[0].clamp(-stones::REACH, stones::REACH),
                w[1].clamp(-1.0, 3.4),
            ];
            h.finger = [e.x, e.y];
        } else if let Some((id, a0, _)) = h.twist.filter(|t| t.0 == e.id) {
            let d = [e.x - h.finger[0], e.y - h.finger[1]];
            let a1 = d[1].atan2(d[0]);
            // (screen y runs down: a turn on the glass is the other way in the world)
            h.a -= a1 - a0;
            h.twist = Some((id, a1, [e.x, e.y]));
        }
    }

    fn up(&mut self, ctx: &mut Ctx, e: &PointerEvent) {
        if self.arrow_down == Some(e.id) {
            self.arrow_down = None;
            if e.phase == Phase::Up {
                self.ask = true;
                ctx.haptic();
            }
            return;
        }
        let Some(h) = self.hand.as_mut() else {
            return;
        };
        if h.twist.is_some_and(|t| t.0 == e.id) {
            h.twist = None;
        } else if h.id == e.id {
            if e.phase == Phase::Up {
                self.release(ctx);
            } else {
                self.hand = None;
            }
        }
    }

    fn grab(&mut self, e: &PointerEvent) {
        let w = self.layout.world([e.x, e.y - LIFT]);
        let a = self.rng.range(0.0, std::f64::consts::TAU);
        self.hand = Some(Hand {
            id: e.id,
            seed: self.next,
            at: w,
            a,
            v: [0.0; 2],
            last: (e.t, w),
            twist: None,
            finger: [e.x, e.y],
        });
        self.sound.hit(sound::Hit {
            vel: 0.5,
            size: 0.12,
            pan: (w[0] / 2.0).clamp(-1.0, 1.0) as f32,
            grate: true,
        });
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

    /// The wind on the summit now (m/s): the day's, gusting.
    fn wind_now(&self) -> f64 {
        let base = self.today.1.gust * 0.55;
        let g = 0.5 + 0.5 * (self.t * 0.37).sin() * (self.t * 0.13 + 1.0).cos();
        base * (0.7 + 0.45 * g)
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
        let share = if self.on[words::LENS] && !self.still {
            1.0 - (-dt / EXPOSURE).exp()
        } else {
            1.0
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
                    (lying.rime / 100.0 * 0.3).min(0.03) as f32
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
            still: if self.still { 1.0 } else { 0.0 },
            lean: (0.15 + wind / 40.0) as f32,
            warm: 0.5,
            arrow: [
                (self.arrow_at()[0] * self.layout.ppp) as f32,
                (self.arrow_at()[1] * self.layout.ppp) as f32,
                self.arrow as f32,
                (self.layout.ppp * 15.0) as f32,
            ],
        }
    }

    /// The stones as the shader takes them: the core and boulders, then the loose ones from the lowest up,
    /// then the one in the hand.
    fn stones(&mut self) {
        let today = self.day_now();
        let glint = self.passage.as_ref().map_or(0.0, |p| {
            (1.0 - (p.clock - passage::DEVELOP - 1.0).abs() / 1.5).max(0.0)
        });
        self.order.clear();
        self.order
            .extend((0..self.heap.metas.len()).filter(|&i| self.heap.metas[i].who == Who::Hill));
        let mut loose: Vec<usize> = self.heap.loose().collect();
        loose.sort_by(|&a, &b| {
            self.heap.world.bodies[a].p[1].total_cmp(&self.heap.world.bodies[b].p[1])
        });
        self.order.extend(loose);
        self.drawn.clear();
        for &i in &self.order {
            let (b, m) = (&self.heap.world.bodies[i], &self.heap.metas[i]);
            self.drawn.push(drawn(
                b,
                m.seed,
                (today - m.day as f64) / 365.25,
                if m.who == Who::Sender { glint } else { 0.0 },
            ));
        }
        if let Some(h) = &self.hand {
            let b = stones::body(h.seed, h.at, h.a);
            self.drawn.push(drawn(&b, h.seed, 0.0, 0.0));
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
            heap: Heap::bare(),
            gfx: gfx::Gfx::new(&ctx.gpu),
            sound: sound::Sound::default(),
            built: 0,
            settling: 0,
            clock: 0.0,
            t: 0.0,
            layout: Layout::new(size, ctx.ppp),
            still: ctx.reduce_motion,
            hand: None,
            next: 1843,
            rng: Rng::new(0xCA12),
            ask: false,
            arrow: 0.0,
            arrow_down: None,
            passage: None,
            develop: 0.0,
            now: gift::now(),
            today: (i64::MIN, Day::default(), Lying::default()),
            left_for_you: None,
            on: [true; 4],
            drawn: Vec::with_capacity(gfx::MOST),
            order: Vec::with_capacity(gfx::MOST),
            drawn_t: 0.0,
        };
        c.sound.on.set(1.0);
        c.weather_now();
        Ok(c)
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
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
        if self.built < stones::walkers().len() || self.settling > 0 {
            self.build(std::time::Duration::from_millis(4));
        }
        self.develop += dt;
        if let Some(p) = self.passage.as_mut() {
            p.run(dt, &mut self.heap);
            if p.done() {
                self.passage = None;
            }
        }
        self.physics(dt);
        if std::env::var("CAIRN_DBG").is_ok() && (t * 4.0).fract() < dt * 4.0 {
            for i in self.heap.loose() {
                if self.heap.metas[i].who == Who::Mine {
                    let b = &self.heap.world.bodies[i];
                    eprintln!(
                        "t {t:.2} mine at {:?} asleep {} n {} v {:?} w {:.4} wind {:.1}",
                        b.p,
                        b.asleep,
                        self.heap.count(),
                        b.v,
                        b.w,
                        self.wind_now()
                    );
                }
            }
        }
        let want = if self.hand.is_none() && self.passage.is_none() && self.mine_rests() {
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
        self.sound
            .wind
            .set((gale.unwrap_or(wind) / 45.0).clamp(0.0, 1.0) as f32);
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
        if s.len() % 2 != 0 || s.len() > 4 * gift::MOST {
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
        self.develop = 0.0;
        self.gfx.restart(1.0);
        true
    }

    fn title(&self) -> Option<String> {
        self.left_for_you.clone()
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let l = &self.layout;
        let top = self
            .heap
            .loose()
            .map(|i| self.heap.world.bodies[i].top())
            .fold(stones::CORE_TALL, f64::max);
        vec![
            ("top".into(), l.point([0.02, top + 0.1])),
            (
                "shoulder".into(),
                l.point([-0.42, stones::core_top(-0.42) + 0.4]),
            ),
            ("edge".into(), l.point([0.8, stones::core_top(0.8) + 0.3])),
            (
                "ground".into(),
                l.point([-0.7, stones::ground(-0.7) - 0.35]),
            ),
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
        let from = l.point([-0.7, stones::ground(-0.7) - 0.35]);
        let top = l.point([0.05, stones::CORE_TALL + 0.2]);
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
