//! Kerguelen (a working title): the sea downstream of the Kerguelen Islands in summer. The Southern Ocean has
//! nitrate to spare and almost no iron, so it stays blue; round Kerguelen, iron comes off the islands with
//! their meltwater and up from the shallow plateau, and the water blooms. The Antarctic Circumpolar Current
//! carries the bloom east, and eddies shed along its fronts wind it into ribbons (`sea.rs`). A tap puts iron
//! in (a bloom follows it downstream); a stroke stirs a pair of eddies that carry themselves along it.
//!
//! Drawn as the first season of Les Shadoks was made on Jean Dejoux's Animographe at the ORTF's Service de la
//! Recherche (Paris, 1968): line drawings, coloured on the gelatine of 70 mm strips and lit from behind, only
//! a few a second, each dissolving into the next through a turning polariser (`drawing.rs`); and heard as
//! the studio's musique concrète on tape (`sound.rs`).

pub mod drawing;
pub mod museum;
pub mod sea;
pub mod sound;

use drawing::{Drawing, View};
use sea::{Sea, DAYS_PER_S, PARTS, STEPS_HZ};
use sound::Sound;
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// The Kerguelen Islands (lon, lat).
pub const PLACE: (f64, f64) = (69.5, -49.35);

/// Drawings a second (the Animographe made one to eight), and with Reduce Motion.
const DRAWINGS_HZ: f64 = 6.0;
const STILL_HZ: f64 = 1.0;
/// Days the sea is run before it opens, so the bloom is already out.
const WARM_DAYS: f32 = 110.0;
const WARM_STEP: f32 = 0.5;
/// A finger that moves less than this (points) is a tap; a stroke stirs a pair of eddies every so far.
const STILL_PT: f64 = 10.0;
const STIR_PT: f64 = 46.0;
/// A held finger's drops come so often (seconds).
const DRIP_S: f64 = 0.25;

struct Finger {
    id: u64,
    start: [f64; 2],
    at: [f64; 2],
    last_stir: [f64; 2],
    t: f64,
    speed: f64,
    moved: bool,
    /// seconds held still, toward the next drop
    drip: f64,
}

pub struct Kerguelen {
    sea: Sea,
    drawing: Drawing,
    sound: Sound,
    fingers: Vec<Finger>,
    t: f64,
    owed: f64,
    /// the next part of the step to do
    part: u32,
    warmed: f32,
    /// the drawing on the strip now (None: none yet)
    drawn: Option<i64>,
    /// the drawing `snap` last took
    snapped: Option<i64>,
    due: i64,
    motion: bool,
    /// pixels a point, for the anchors
    ppp: f64,
}

impl Kerguelen {
    fn km(&self, p: [f64; 2], ppp: f64) -> [f32; 2] {
        self.drawing
            .view
            .km([(p[0] * ppp) as f32, (p[1] * ppp) as f32])
    }

    fn hz(&self) -> f64 {
        if self.motion {
            DRAWINGS_HZ
        } else {
            STILL_HZ
        }
    }

    fn tap(&mut self, ctx: &mut Ctx, p: [f64; 2]) {
        let km = self.km(p, ctx.ppp);
        if self.sea.land(km) {
            return;
        }
        self.sea.seed(km, 1.0);
        self.drawing.mark(km);
        let e = &self.sound.0;
        let pts = ctx.points();
        e.tap_x.set((p[0] / pts[0].max(1.0)) as f32);
        e.tap_y.set((p[1] / pts[1].max(1.0)) as f32);
        e.taps.add(1.0);
        ctx.haptic();
    }

    fn stroke(&mut self, ctx: &mut Ctx, i: usize, p: [f64; 2], t: f64) {
        let f = &mut self.fingers[i];
        let step = [p[0] - f.at[0], p[1] - f.at[1]];
        let dt = (t - f.t).max(1e-3);
        let v = step[0].hypot(step[1]) / dt;
        if v.is_finite() {
            f.speed = f.speed * 0.7 + v * 0.3;
        }
        f.at = p;
        f.t = t;
        if (p[0] - f.start[0]).hypot(p[1] - f.start[1]) > STILL_PT {
            f.moved = true;
        }
        let run = [p[0] - f.last_stir[0], p[1] - f.last_stir[1]];
        let len = run[0].hypot(run[1]);
        if !f.moved || len < STIR_PT || !len.is_finite() {
            return;
        }
        f.last_stir = p;
        let dir = [(run[0] / len) as f32, (run[1] / len) as f32];
        // a point a second of the finger is so many km a day of the water's
        let speed = (f.speed * ctx.ppp) as f32 / self.drawing.view.scale.max(1e-3) / DAYS_PER_S;
        let at = self.km(p, ctx.ppp);
        self.sea.stir(at, dir, speed * 0.5);
    }

    fn listen(&self) {
        let e = &self.sound.0;
        let n = self.sea.eddies.len() as f32;
        e.flow.set(if self.sea.on[sea::CURRENT] {
            0.75
        } else {
            0.12
        });
        e.growth.set((self.sea.growth * 6.0).min(1.0));
        e.swirl
            .set((self.sea.swirl / 9000.0).min(1.0) * (n / 6.0).min(1.0));
        let stroke = self
            .fingers
            .iter()
            .filter(|f| f.moved)
            .map(|f| f.speed)
            .fold(0.0, f64::max);
        e.stroke.set((stroke / 900.0).min(1.0) as f32);
    }
}

impl Kerguelen {
    /// The drawing due, on the GPU if it isn't yet (in `draw`): the first made twice, so the polariser has
    /// two to dissolve between.
    fn make_due(&mut self, ctx: &mut Ctx) {
        let ppp = ctx.ppp as f32;
        if self.snapped != Some(self.due) {
            // (before the first update, or just after a resize)
            self.drawing.snap(&self.sea, self.due, ppp);
            self.snapped = Some(self.due);
        }
        match self.drawn {
            None => self.drawing.make(&ctx.gpu, self.due, ppp),
            // a drawing whose frames weren't drawn still goes into the pair, so the pair is the same however
            // many frames are drawn
            Some(last) if last < self.due - 1 && self.drawing.has(self.due - 1) => {
                self.drawing.make(&ctx.gpu, self.due - 1, ppp)
            }
            _ => {}
        }
        if self.drawn != Some(self.due) {
            self.drawing.make(&ctx.gpu, self.due, ppp);
            self.drawn = Some(self.due);
        }
    }
}

impl Toy for Kerguelen {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let sea = Sea::new(include_bytes!("../data/sea.bin"));
        Ok(Kerguelen {
            sea,
            drawing: Drawing::new(&ctx.gpu, ctx.width, ctx.height),
            sound: Sound::default(),
            fingers: Vec::new(),
            t: 0.0,
            owed: 0.0,
            part: 0,
            warmed: 0.0,
            drawn: None,
            snapped: None,
            due: 0,
            motion: !ctx.reduce_motion,
            ppp: ctx.ppp,
        })
    }

    // the summer run ahead, a few steps a slice, so it opens in bloom; and the two pipelines
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        // a few steps a slice, or as many as fit in 5 ms where there is a clock to tell
        let start = toy_kit::work_clock();
        let mut n = 0;
        while self.warmed < WARM_DAYS
            && match (start, toy_kit::work_clock()) {
                (Some(a), Some(b)) => n == 0 || b - a < 0.005,
                _ => n < 3,
            }
        {
            self.sea.step(WARM_STEP);
            self.warmed += WARM_STEP;
            if self.warmed > WARM_DAYS - 12.0 {
                self.drawing.drift(&self.sea, WARM_STEP, 0.0);
            }
            n += 1;
        }
        self.drawing.ready() & (self.warmed >= WARM_DAYS)
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.drawing.resize(&ctx.gpu, ctx.width, ctx.height);
        self.ppp = ctx.ppp;
        self.fingers.clear();
        self.drawn = None;
        self.snapped = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.motion = !ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let p = [e.x, e.y];
        if !p.iter().all(|x| x.is_finite()) {
            return;
        }
        match e.phase {
            Phase::Down => {
                self.fingers.retain(|f| f.id != e.id);
                if self.fingers.len() >= 5 {
                    return;
                }
                self.fingers.push(Finger {
                    id: e.id,
                    start: p,
                    at: p,
                    last_stir: p,
                    t: e.t,
                    speed: 0.0,
                    moved: false,
                    drip: 0.0,
                });
                self.tap(ctx, p);
            }
            Phase::Move => {
                if let Some(i) = self.fingers.iter().position(|f| f.id == e.id) {
                    self.stroke(ctx, i, p, e.t);
                }
            }
            _ => self.fingers.retain(|f| f.id != e.id),
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        let dt = dt.clamp(0.0, 0.1);
        // a step's parts spread over the frames: one a frame, more only to catch up
        let parts = PARTS as f64;
        self.owed = (self.owed + dt * STEPS_HZ * parts).min(3.0 * parts);
        let day = DAYS_PER_S / STEPS_HZ as f32;
        let mut done = 0;
        while self.owed >= 1.0 && (done == 0 || self.owed >= parts) {
            self.owed -= 1.0;
            done += 1;
            self.sea.step_part(self.part, day);
            self.part = (self.part + 1) % PARTS;
            if self.part == 0 {
                self.drawing.drift(&self.sea, day, (1.0 / STEPS_HZ) as f32);
            }
        }
        // a finger held still drips iron in, a drop at a time, close and strong, so the current draws it
        // out downstream into a thread where a tap leaves a round patch
        let ppp = ctx.ppp;
        let mut drops = Vec::new();
        for f in self.fingers.iter_mut().filter(|f| !f.moved) {
            f.drip += dt;
            if f.drip >= DRIP_S {
                f.drip -= DRIP_S;
                drops.push(f.at);
            }
        }
        for p in drops {
            let k = self.km(p, ppp);
            if !self.sea.land(k) {
                self.sea.seed_r(k, 0.45, 15.0);
                self.drawing.drop(k);
                self.sound.0.drops.add(1.0);
            }
        }
        self.due = (t * self.hz()).floor() as i64;
        // each drawing is taken as its time comes, here and not in `draw`, so what it shows is the same however
        // many frames are drawn
        if self.snapped != Some(self.due) {
            self.drawing.snap(&self.sea, self.due, ctx.ppp as f32);
            self.snapped = Some(self.due);
        }
        // the next drawing's map, readied as the time to it passes
        let along = (t * self.hz() - self.due as f64) as f32;
        self.drawing
            .prepare(&self.sea, self.due + 1, (along * 1.25).min(1.0));
        self.listen();
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let ppp = ctx.ppp as f32;
        // (only before the first update, or just after a resize)
        self.make_due(ctx);
        let hz = self.hz();
        let turn = (self.t * hz - self.due as f64).clamp(0.0, 1.0) as f32;
        let frame = (self.t * 24.0).floor() as f32 % 1009.0;
        self.drawing
            .show(&ctx.gpu, target, turn, frame, ppp, self.motion);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let v: View = self.drawing.view;
        let k = 1.0 / self.ppp.max(0.1);
        let pt = |lon: f32, lat: f32| {
            let p = v.px(sea::km_of(lon, lat));
            [p[0] as f64 * k, p[1] as f64 * k]
        };
        vec![
            ("islands".into(), pt(69.6, -49.3)),
            ("plume".into(), pt(74.5, -48.2)),
            ("plateau".into(), pt(72.5, -51.2)),
            ("open".into(), pt(78.5, -50.6)),
            ("far".into(), pt(80.5, -49.6)),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let a = self.anchors();
        let at = |n: &str| {
            a.iter()
                .find(|x| x.0 == n)
                .map(|x| x.1)
                .unwrap_or([200.0, 400.0])
        };
        let open = at("open");
        let plume = at("plume");
        Some(info::Demo::new(
            "Where iron goes, the sea blooms. Tap, or drag.",
            vec![
                info::Stroke::tap(0.4, open),
                info::Stroke::drag(
                    2.2,
                    1.2,
                    [plume[0] - 70.0, plume[1] + 40.0],
                    [plume[0] + 50.0, plume[1] + 120.0],
                ),
            ],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Les Shadoks",
            maker: "Jacques Rouxel, on Jean Dejoux's Animographe",
            place: "ORTF Service de la Recherche, Paris",
            year: 1968,
        })
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Most of the Southern Ocean has nitrate to spare and almost no iron, so it stays blue.",
            "The islands' rivers and glaciers wash iron into the sea, and over the plateau the tides stir it up from the floor. Each summer the water blooms. Where does it go?",
            "Downstream, with the current, wound into ribbons by eddies.",
            "Tap to add iron, or hold to drip it in. Drag to stir. The rules are above.",
        ]))
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum::labels()
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&sea::RULES, &self.sea.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(r) = self.sea.on.get_mut(i) {
            *r = on;
        }
    }
}

toy_kit::ios_shell!(Kerguelen);
