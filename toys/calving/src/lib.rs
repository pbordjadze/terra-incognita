//! Calving (a working title): the front of Sermeq Kujalleq, Greenland's fastest glacier, where it breaks
//! into Ilulissat Icefjord, seen in section as a Verne plate: above the line the cliff and the sky, below it
//! the nine tenths of the ice that are under water. The sea undercuts the front, crevasses run down through
//! it, seracs topple off the cliff, and a whole slab, full height, breaks away; narrower than about three
//! quarters of its height, it rolls over, and its roll throws a wave across the brash that rocks the other
//! bergs, the ones aground on the sill grinding (fjord.rs, body.rs, sea.rs). A finger hastens what is cracked
//! and nudges what floats.
//!
//! Drawn as Karel Zeman drew *Vynález zkázy* (Gottwaldov, 1958): sets lined with paint rollers in the manner
//! of Riou's and Benett's wood engravings for Verne, painted glass, stock footage printed through lined
//! filters, cut-outs, several exposures on one strip of film that weave against each other in the gate
//! (plate.wgsl, draw.rs, print.rs; SOURCES.md).

pub mod body;
pub mod draw;
pub mod fjord;
pub mod ink;
pub mod print;
pub mod sea;
pub mod sound;

use draw::{Spray, View};
use fjord::{Event, Fjord};
use ink::Ink;
use sound::{spinet_note, Cue, Ears};
use toy_kit::field::Field;
use toy_kit::layer::Layer;
use toy_kit::{Ctx, Phase, PointerEvent, Toy};

/// Where it is: the front of Sermeq Kujalleq at the head of Ilulissat Icefjord (lon, lat).
pub const PLACE: (f64, f64) = (-49.9, 69.17);
/// The film's frames a second; the cut-outs move on every other one.
const FPS: f64 = 24.0;
/// The fjord's seed: the same opening every time.
const SEED: u64 = 0x0ca1_f0e5;
/// The sim's step (s).
const STEP: f32 = 1.0 / 240.0;
/// How much higher the wave is drawn than it is (it is about 1% of a rolling berg's height).
const WAVE_DRAWN: f32 = 3.0;

/// A finger on a berg: which berg, where on it (body frame), where the finger is (world m).
struct Grab {
    finger: u64,
    id: u32,
    local: [f32; 2],
    at: [f32; 2],
}

pub struct Calving {
    fjord: Fjord,
    ink: Ink,
    plate: Field,
    film: Layer,
    print: Print,
    drawn: Option<i64>,
    /// The film frame the cut-outs were last placed at (on twos).
    cut_at: Option<i64>,
    /// The film frame the field was last sampled at.
    sampled: Option<i64>,
    /// The glacier front's x when it was (m), for the plate's far front.
    front_at: f32,
    ears: Ears,
    spray: Vec<Spray>,
    floes: Vec<[f32; 3]>,
    grab: Option<Grab>,
    t: f64,
    acc: f32,
    soft: bool,
    rng: u32,
    cells: Vec<[f32; 4]>,
    /// the plate's projection as last drawn (for the anchors, which have no screen of their own)
    view: View,
}

use print::Print;

impl Calving {
    fn view(ctx: &Ctx) -> View {
        View::of(ctx.width, ctx.height, ctx.ppp)
    }

    fn rand(&mut self) -> f32 {
        rnd(&mut self.rng)
    }

    fn world_of(&self, ctx: &Ctx, e: &PointerEvent) -> [f32; 2] {
        let k = ctx.ppp as f32;
        Calving::view(ctx).world([e.x as f32 * k, e.y as f32 * k])
    }

    /// What this step's events sound like, and the spray they throw.
    fn hear(&mut self) {
        let events = std::mem::take(&mut self.fjord.events);
        for e in events {
            match e {
                Event::Crack(_, k) => {
                    self.ears.cue(
                        0.0,
                        Cue::Glide(
                            2600.0,
                            2600.0 * (1.0 - 0.75 * k.min(1.0)),
                            0.18 + 0.4 * k,
                            0.6,
                        ),
                    );
                    self.ears
                        .cue(0.0, Cue::Pluck(spinet_note(9 + (k * 4.0) as i32), 0.5));
                }
                Event::Serac(x, size) => {
                    // a run down the spinet as it goes
                    for i in 0..6 {
                        let d = 12 - i * 2 - (size as i32 / 20);
                        self.ears
                            .cue(i as f32 * 0.07, Cue::Pluck(spinet_note(d), 0.45));
                    }
                    for _ in 0..6 {
                        let r = self.rand();
                        self.spray.push(Spray {
                            p: [x + 4.0 * r, fjord::FREEBOARD * (0.4 + 0.6 * r)],
                            v: [-20.0 * r - 5.0, 10.0 * r],
                            r: 3.0 + 3.0 * r,
                            life: 0.6,
                        });
                    }
                }
                Event::Calve(x, h, rolls) => {
                    self.ears.cue(0.0, Cue::Glide(1400.0, 70.0, 2.4, 0.8));
                    self.ears.cue(0.0, Cue::Blow(if rolls { 0.9 } else { 0.5 }));
                    for i in 0..4 {
                        self.ears
                            .cue(0.1 * i as f32, Cue::Pluck(spinet_note(-i * 3), 0.6));
                    }
                    for _ in 0..14 {
                        let r = self.rand();
                        let q = self.rand();
                        self.spray.push(Spray {
                            p: [x - 10.0 + 30.0 * q, fjord::FREEBOARD * r],
                            v: [-40.0 * q, 30.0 + 40.0 * r],
                            r: 4.0 + 6.0 * r,
                            life: 1.2,
                        });
                    }
                    let _ = h;
                }
                Event::Splash(x, k) => {
                    let k = k.min(3.0);
                    self.ears.cue(0.0, Cue::Splash(0.4 + 0.3 * k));
                    let n = (4.0 + 10.0 * k) as usize;
                    for _ in 0..n.min(30) {
                        let r = self.rand();
                        let q = self.rand() * 2.0 - 1.0;
                        self.spray.push(Spray {
                            p: [x + q * 20.0, self.fjord.sea.height(x)],
                            v: [q * 30.0, (25.0 + 50.0 * r) * (0.5 + 0.3 * k)],
                            r: 2.5 + 4.0 * r,
                            life: 1.0 + r,
                        });
                    }
                    self.fjord.sea.drop(x, 2.0 * k);
                }
                Event::Drop(q) => {
                    let d = ((q[1] + 600.0) / 60.0) as i32;
                    self.ears
                        .cue(0.0, Cue::Pluck(spinet_note(d.clamp(-3, 16)), 0.7));
                    self.ears.cue(0.0, Cue::Splash(0.25));
                }
            }
        }
        // the rolls' thunder, the grinding, the swell
        let roll = (self.fjord.roll * 2.0).min(1.5);
        let grind = (self.fjord.grind / 6.0).min(1.0);
        let swell = (self.fjord.sea.energy / 3.0).min(1.0);
        let knock = self.fjord.knock;
        if knock > 6.0 {
            self.ears.cue(0.0, Cue::Knock((knock / 20.0).min(1.0)));
        }
        self.ears.levels(roll, grind, swell);
        self.fjord.roll = 0.0;
        self.fjord.grind = 0.0;
        self.fjord.knock = 0.0;
    }

    fn step_spray(&mut self, dt: f32) {
        // white water where a rolling berg's sides cut the surface
        let mut born: Vec<Spray> = Vec::new();
        for b in &self.fjord.bodies {
            let Some((xa, xb)) = b.sub_at else { continue };
            let p = b.power.min(1.5);
            if p < 0.01 {
                continue;
            }
            for x in [xa, xb] {
                let y = self.fjord.sea.height(x);
                let vel = b.vel_at([x, y]);
                let n = (p * 60.0 * dt).min(4.0);
                let whole = n.floor() as usize + usize::from(rnd(&mut self.rng) < n.fract());
                for _ in 0..whole {
                    let r = rnd(&mut self.rng);
                    let q = rnd(&mut self.rng) * 2.0 - 1.0;
                    born.push(Spray {
                        p: [x + q * 8.0, y],
                        v: [
                            vel[0] * 0.6 + q * 25.0,
                            (vel[1].abs() * 0.5 + 30.0 + 60.0 * r) * (0.5 + p),
                        ],
                        r: 3.0 + 5.0 * r * (0.5 + p),
                        life: 1.0 + r,
                    });
                }
            }
        }
        self.spray.extend(born);
        let g = body::G * 0.25;
        for d in self.spray.iter_mut() {
            d.v[1] -= g * dt;
            d.p[0] += d.v[0] * dt;
            d.p[1] += d.v[1] * dt;
            d.life -= dt;
        }
        let sea = &self.fjord.sea;
        self.spray
            .retain(|d| d.life > 0.0 && (d.p[1] > sea.height(d.p[0]) - 2.0 || d.v[1] > 0.0));
        if self.spray.len() > 200 {
            let n = self.spray.len() - 200;
            self.spray.drain(0..n);
        }
        // the brash rides the surface and drifts down the fjord, away from where things go under
        let front = self.fjord.glacier.front;
        for f in self.floes.iter_mut() {
            let s = sea.slope(f[0]);
            f[0] += (-2.5 - s * 120.0) * dt;
            if f[0] < -60.0 || f[0] > front - 4.0 {
                f[0] = front - 6.0 - 60.0 * (f[2] * 31.0).fract();
            }
        }
    }

    /// Places the cut-outs (the glacier, the bergs, the brash, the spray) for this film frame. Called from
    /// `update` on every other film frame (on twos), so what is drawn depends on the sim alone, never on
    /// how often the host draws.
    fn cut(&mut self) {
        let v = self.view;
        self.ink.clear();
        let sea = &self.fjord.sea;
        let h = |x: f32| sea.height(x) * WAVE_DRAWN;
        draw::glacier(&mut self.ink, &v, &self.fjord);
        let mut order: Vec<usize> = (0..self.fjord.bodies.len()).collect();
        // the bigger the berg, the further back it stands; one stranded on the sill nearest the eye, in
        // front of those drifting past behind it
        let bodies = &self.fjord.bodies;
        order.sort_by(|a, b| {
            let (sa, sb) = (fjord::on_sill(&bodies[*a]), fjord::on_sill(&bodies[*b]));
            sa.cmp(&sb).then(
                bodies[*b]
                    .area
                    .partial_cmp(&bodies[*a].area)
                    .unwrap_or(std::cmp::Ordering::Equal),
            )
        });
        let (adrift, stranded): (Vec<usize>, Vec<usize>) =
            order.iter().partition(|i| !fjord::on_sill(&bodies[**i]));
        for &i in &adrift {
            draw::body(&mut self.ink, &v, &bodies[i], h);
        }
        for &i in &adrift {
            draw::edge(&mut self.ink, &v, &bodies[i]);
        }
        for &i in &stranded {
            draw::body(&mut self.ink, &v, &bodies[i], h);
        }
        // the brash where no berg is
        let spans: Vec<(f32, f32)> = self.fjord.bodies.iter().filter_map(|b| b.sub_at).collect();
        let free: Vec<[f32; 3]> = self
            .floes
            .iter()
            .filter(|f| !spans.iter().any(|(a, b)| f[0] > a - 6.0 && f[0] < b + 6.0))
            .copied()
            .collect();
        draw::brash(&mut self.ink, &v, &free, h);
        draw::spray(&mut self.ink, &v, &self.spray);
    }

    /// The field for this film frame: churn, plume, the surface's height and the bed, column by column.
    fn sample(&mut self) {
        self.front_at = self.fjord.glacier.front;
        let sill = self.fjord.on[3];
        for c in 0..sea::MW {
            let x = sea::MX0 + (c as f32 + 0.5) * sea::MCELL;
            let h = self.fjord.sea.height(x);
            let b = fjord::bed(x, sill) / 1000.0;
            for r in 0..sea::MH {
                let i = r * sea::MW + c;
                self.cells[i] = [self.fjord.sea.murk[i], self.fjord.sea.plume[i], h, b];
            }
        }
    }

    fn engrave(&mut self, ctx: &mut Ctx, d: i64) {
        let v = Calving::view(ctx);
        let size = [ctx.width, ctx.height];
        let pt = v.pt;
        self.plate.upload(&ctx.gpu, &self.cells);
        let soft = self.soft;
        let weave = |k: u32| -> [f32; 2] {
            if soft {
                return [0.0, 0.0];
            }
            let a = hash((d as u32).wrapping_mul(2_654_435_761) ^ k);
            let b = hash((d as u32).wrapping_mul(40_503) ^ (k * 7 + 1));
            [
                (a - 0.5) * 0.9 * pt / 3.0 * 2.0,
                (b - 0.5) * 1.2 * pt / 3.0 * 2.0,
            ]
        };
        let pw = weave(1);
        let p = toy_kit::backdrop::BackdropParams {
            time: d as f32 / FPS as f32,
            scale: v.s,
            center: [v.x0 + v.w * 0.5 / v.s, (v.h * 0.5 - v.wl) / v.s],
            p: [
                v.wl,
                d as f32,
                v.horizon(),
                pt,
                pw[0],
                pw[1],
                WAVE_DRAWN,
                self.front_at,
            ],
        };
        // the cut-outs were placed by `update` (on twos); a fresh film after a resize places them now
        if self.ink.verts.is_empty() {
            self.cut();
        }
        let iw = weave(2);
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.plate
            .render(&ctx.gpu, &mut enc, &self.film.view, size, &p, true);
        self.ink
            .render(&ctx.gpu, &mut enc, &self.film.view, size, iw);
        ctx.gpu.queue.submit([enc.finish()]);
    }
}

/// 0..1 from a xorshift state.
fn rnd(r: &mut u32) -> f32 {
    *r ^= *r << 13;
    *r ^= *r >> 17;
    *r ^= *r << 5;
    (*r >> 8) as f32 / 16_777_216.0
}

fn hash(x: u32) -> f32 {
    let mut v = x.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    v ^= v >> 15;
    v = v.wrapping_mul(0x2C1B_3C6D);
    v ^= v >> 12;
    (v & 0xFF_FFFF) as f32 / 16_777_216.0
}

impl Toy for Calving {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let seed = SEED;
        let plate = Field::new(
            &ctx.gpu,
            "calving plate",
            [sea::MW as u32, sea::MH as u32],
            include_str!("plate.wgsl"),
            None,
        );
        let film = Layer::new(&ctx.gpu, [ctx.width, ctx.height]);
        let mut print = Print::new(&ctx.gpu);
        print.bind(&ctx.gpu, &film.view);
        let mut floes = Vec::new();
        let mut r = 0x51u32;
        for _ in 0..34 {
            r ^= r << 13;
            r ^= r >> 17;
            r ^= r << 5;
            let a = (r >> 8) as f32 / 16_777_216.0;
            r ^= r << 13;
            r ^= r >> 17;
            r ^= r << 5;
            let b = (r >> 8) as f32 / 16_777_216.0;
            // thick by the front, thinning down the fjord
            floes.push([720.0 - 600.0 * a * a, 5.0 + 12.0 * b, a + b * 7.0]);
        }
        let mut toy = Calving {
            fjord: Fjord::new(seed),
            ink: Ink::new(&ctx.gpu),
            plate,
            film,
            print,
            drawn: None,
            cut_at: None,
            sampled: None,
            front_at: 700.0,
            ears: Ears::default(),
            spray: Vec::new(),
            floes,
            grab: None,
            t: 0.0,
            acc: 0.0,
            soft: ctx.reduce_motion,
            rng: 0x1234_5679,
            cells: vec![[0.0; 4]; sea::MW * sea::MH],
            view: Calving::view(ctx),
        };
        // the plume already rising
        for _ in 0..240 {
            toy.fjord
                .sea
                .murk_step(STEP * 4.0, true, fjord::bed(toy.fjord.glacier.front, true));
        }
        Ok(toy)
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.film = Layer::new(&ctx.gpu, [ctx.width, ctx.height]);
        self.print.bind(&ctx.gpu, &self.film.view);
        self.drawn = None;
        self.ink.clear();
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let q = self.world_of(ctx, &e);
        match e.phase {
            Phase::Down => {
                if self.grab.is_some() {
                    return;
                }
                if let Some(i) = self.fjord.body_at(q) {
                    let b = &mut self.fjord.bodies[i];
                    let (s, c) = b.ang.sin_cos();
                    let r = [q[0] - b.pos[0], q[1] - b.pos[1]];
                    let local = [r[0] * c + r[1] * s, -r[0] * s + r[1] * c];
                    // a nudge at once: pushed away from the finger's side, so it rocks (or rolls, if it
                    // is ready to)
                    let side = if r[0] < 0.0 { 1.0 } else { -1.0 };
                    let m = b.mass();
                    b.kick(q, [side * m * 2.5, -m * 1.0]);
                    let id = b.id;
                    let size = b.area.sqrt();
                    self.grab = Some(Grab {
                        finger: e.id,
                        id,
                        local,
                        at: q,
                    });
                    self.ears.cue(
                        0.0,
                        Cue::Pluck(spinet_note((12.0 - size / 40.0) as i32), 0.7),
                    );
                    self.ears.cue(0.0, Cue::Knock(0.5));
                    ctx.haptic();
                } else if self.fjord.in_glacier(q) {
                    self.fjord.hasten(q);
                    // the blow knocks chips off the ice where the finger struck, at once
                    for _ in 0..7 {
                        let r = self.rand();
                        let s = self.rand() * 2.0 - 1.0;
                        self.spray.push(Spray {
                            p: [q[0] + s * 8.0, q[1]],
                            v: [s * 22.0 - 10.0, 18.0 + 22.0 * r],
                            r: 2.5 + 2.5 * r,
                            life: 1.0,
                        });
                    }
                    ctx.haptic();
                } else if q[1] < self.fjord.sea.height(q[0]) + 30.0 {
                    self.fjord.sea.drop(q[0], 3.0);
                    self.fjord.sea.stir(q[0], (-q[1]).max(0.0), 0.5, 30.0);
                    self.fjord.events.push(Event::Drop(q));
                    for _ in 0..6 {
                        let r = self.rand();
                        let s = self.rand() * 2.0 - 1.0;
                        self.spray.push(Spray {
                            p: [q[0] + s * 6.0, self.fjord.sea.height(q[0])],
                            v: [s * 14.0, 20.0 + 25.0 * r],
                            r: 2.0 + 2.0 * r,
                            life: 0.8,
                        });
                    }
                } else {
                    // the sky: a pluck high on the spinet, and a breath of wind on the water
                    self.fjord.sea.drop(q[0], 0.8);
                    self.fjord.events.push(Event::Drop(q));
                }
            }
            Phase::Move => {
                if let Some(g) = self.grab.as_mut() {
                    if g.finger == e.id {
                        g.at = q;
                    }
                }
            }
            Phase::Up | Phase::Cancel => {
                if self.grab.as_ref().is_some_and(|g| g.finger == e.id) {
                    self.grab = None;
                }
            }
        }
    }

    fn update(&mut self, ctx: &mut Ctx, _t: f64, dt: f64) {
        self.view = Calving::view(ctx);
        let dt = dt.clamp(0.0, 0.1) as f32;
        self.t += dt as f64;
        self.acc += dt;
        while self.acc >= STEP {
            self.acc -= STEP;
            // a held berg is drawn toward the finger, as by a rope
            if let Some(g) = self.grab.as_ref() {
                if let Some(b) = self.fjord.bodies.iter_mut().find(|b| b.id == g.id) {
                    let (s, c) = b.ang.sin_cos();
                    let p = [
                        b.pos[0] + g.local[0] * c - g.local[1] * s,
                        b.pos[1] + g.local[0] * s + g.local[1] * c,
                    ];
                    let d = [g.at[0] - p[0], g.at[1] - p[1]];
                    let m = b.mass();
                    let v = b.vel_at(p);
                    let k = 2.0;
                    let j = [
                        (d[0] * k - v[0] * 1.6).clamp(-150.0, 150.0) * m * STEP,
                        (d[1] * k - v[1] * 1.6).clamp(-150.0, 150.0) * m * STEP,
                    ];
                    b.kick(p, j);
                }
            }
            self.fjord.step(STEP);
        }
        self.step_spray(dt);
        // the cut-outs move on twos: placed at each even film frame (each frame, under reduce motion)
        let d = (self.t * FPS).floor() as i64;
        if self.sampled != Some(d) {
            self.sampled = Some(d);
            self.sample();
        }
        let k = if self.soft { d } else { d - d.rem_euclid(2) };
        if self.cut_at != Some(k) {
            self.cut_at = Some(k);
            self.cut();
        }
        self.hear();
        if !self.fjord.sane() {
            // a fresh fjord, the reader's switches kept as they were
            let on = self.fjord.on;
            self.fjord = Fjord::new(SEED);
            self.fjord.on = on;
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, out: &wgpu::TextureView) {
        if self.film.size != [ctx.width, ctx.height] {
            self.resize(ctx);
        }
        let d = (self.t * FPS).floor() as i64;
        if self.drawn != Some(d) {
            self.engrave(ctx, d);
            self.drawn = Some(d);
        }
        let pt = ctx.ppp as f32;
        let (wx, wy, flick) = if self.soft {
            (0.0, 0.0, 1.0)
        } else {
            let a = hash(d as u32 ^ 0xabc);
            let b = hash(d as u32 ^ 0x123);
            let c = hash(d as u32 ^ 0x777);
            (
                (a - 0.5) * 0.8 * pt / 3.0,
                (b - 0.5) * 1.4 * pt / 3.0,
                0.975 + 0.04 * c,
            )
        };
        let u = [
            ctx.width as f32,
            ctx.height as f32,
            wx,
            wy,
            d as f32,
            flick,
            pt,
            1.0,
        ];
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.print.render(&ctx.gpu, &mut enc, out, u);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.soft = ctx.reduce_motion;
    }

    fn synth(&mut self) -> Option<Box<dyn toy_kit::Synth>> {
        Some(self.ears.synth())
    }

    fn shaken(&mut self, _ctx: &mut Ctx) {
        // a shake is a tremor in the ice: the front's next slab goes
        self.fjord.calve();
    }

    /// Places a plan can name: the glacier's face under water, its outermost serac, the biggest floating berg, open
    /// water.
    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let v = &self.view;
        let pt = |w: [f32; 2]| {
            let p = v.px(w);
            [(p[0] / v.pt) as f64, (p[1] / v.pt) as f64]
        };
        let g = &self.fjord.glacier;
        let mut out = vec![("front".to_string(), pt([g.front + 60.0, -260.0]))];
        if let Some(&s) = g.seracs.first() {
            out.push((
                "serac".to_string(),
                pt([(g.cliff + s) * 0.5, fjord::FREEBOARD * 0.6]),
            ));
        }
        if let Some(b) = self
            .fjord
            .bodies
            .iter()
            .filter(|b| b.aground <= 0.0 && b.pos[0] > v.x0 + 40.0 && b.pos[0] < g.front - 20.0)
            .max_by(|a, b| {
                a.area
                    .partial_cmp(&b.area)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
        {
            out.push(("berg".to_string(), pt([b.pos[0], b.pos[1].min(-40.0)])));
        }
        out.push(("water".to_string(), pt([fjord::VIEW_CX - 40.0, -60.0])));
        out
    }

    fn demo(&self, ctx: &Ctx) -> Option<toy_kit::info::Demo> {
        let v = Calving::view(ctx);
        let k = ctx.ppp as f32;
        let g = &self.fjord.glacier;
        let p = v.px([g.front + 60.0, -260.0]);
        let at = [(p[0] / k) as f64, (p[1] / k) as f64];
        Some(toy_kit::info::Demo::new(
            "A glacier calving in Greenland. Tap the front.",
            vec![
                toy_kit::info::Stroke::tap(0.6, at),
                toy_kit::info::Stroke::tap(2.0, at),
            ],
        ))
    }

    fn style(&self) -> Option<toy_kit::info::Style> {
        Some(toy_kit::info::Style {
            name: "Vynález zkázy",
            maker: "Karel Zeman",
            place: "Filmové studio Gottwaldov",
            year: 1958,
        })
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        crate::museum()
    }

    fn rules(&self) -> Option<toy_kit::info::Rules> {
        Some(toy_kit::info::Rules::lines(&[
            "Sermeq Kujalleq, Greenland's fastest glacier, pushes tens of metres a day into Ilulissat Icefjord. The sea eats its foot.",
            "Cracks run down until a slab breaks off, full height. Narrower than about three quarters of its height, it rolls over. The rules are above.",
            "Tap the front to hasten a crack. Push a berg to rock it.",
        ]))
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&fjord::RULES, &self.fjord.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.fjord.on.get_mut(i) {
            *o = on;
        }
    }
}

toy_kit::ios_shell!(Calving);

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look("Vynález zkázy (The Fabulous World of Jules Verne)", "Karel Zeman, Gottwaldov, 1958", "Actors, cut-outs and painted glass, every one lined like the wood engravings in Verne's first editions.").at(17.67, 49.22)
            .see("See it at the Karel Zeman Museum", "https://muzeumkarlazemana.cz/vynalez-zkazy/"),
        Exhibit::sound("Zdeněk Liška's film music", "Zdeněk Liška, Prague, 1950s–60s", "Zeman's composer built his scores in the studio from instruments, tape and made sounds.").at(14.42, 50.09)
            .see("Hear him on Czech Radio", "https://english.radio.cz/zdenek-liska-genius-czech-film-music-8746366"),
        Exhibit::real("Sermeq Kujalleq calving", "Ilulissat Icefjord, Greenland", "The fastest glacier on Earth breaks into the fjord. A slab taller than it is wide rolls over as it floats.").here()
            .see("Read about it at Kangia", "https://kangia.gl/en/fakta-om-isfjorden/sermeq-kujalleq-verdens-hurtigste-gletsjer"),
        Exhibit::place("Ilulissat Icefjord", "Western Greenland; bergs all year", "Walk out from the Icefjord Centre. At the fjord's mouth, bergs lie stranded on the sill.")
            .see("Visit the Icefjord Centre", "https://kangia.gl/en/besoeg-isfjorden/isfjordscenteret"),
    ]
}
