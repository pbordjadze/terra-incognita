//! Seine (a working title): the Anlo beach seine, the yevudor ("European net"), hauled in at Keta on the
//! sand spit between the Keta Lagoon and the sea, in Ghana's Volta Region. A canoe sets the net in an arc
//! off the beach; two lines of fishers haul its two long wings up the sand to the haul song, pulling on its
//! answer and resting on the call; the wings close and drive the fish into the bag, which comes up through
//! the surf. Out of time the rope goes slack, the float line sags and fish slip out over it; a wing left
//! behind lets them out round its end (`game.rs`).
//!
//! You keep one line's front place; the crew pull the rest. Friends play from their own phones
//! (`toy_kit::together`): each takes a place on a rope, in their own colour, seen and heard on every phone
//! (`play.rs`, `net.rs`, `crew.rs`). A friend who goes waves and walks off, and the crew take the rope.
//!
//! It is painted as Ghana's mobile-cinema posters were, from the mid-1980s: oil by brush on flour sacks
//! sewn together, in the detail-driven style of the coast's sign painters (`brush.rs`, `figures.rs`,
//! `scene.rs`, `shore.rs`, `ground.wgsl`), the cloth's weave, its seam and the cracks of its folds over
//! everything (`sack.wgsl`), twelve drawings a second.

pub mod brush;
pub mod catch;
pub mod crew;
pub mod figures;
pub mod game;
pub mod lay;
pub mod net;
pub mod play;
pub mod scene;
pub mod shore;
pub mod sound;
pub mod words;

use crew::Crew;
use game::{Phase, Pull, Rules};
use lay::Lay;
use play::{Ev, Play};
use sound::Hit;
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::{info, Ctx, Phase as Touch, PointerEvent, Synth, Toy};

/// Where it is: the beach at Keta, Volta Region, Ghana (lon, lat).
pub const PLACE: (f64, f64) = (0.99, 5.92);

const DRAWINGS: f64 = 12.0;
const GROUND: &str = include_str!("ground.wgsl");
const SACK: &str = include_str!("sack.wgsl");

/// The rules, as the sheet's switches.
pub const RULES: [&str; 2] = ["Pull together on the song", "Keep the two wings even"];

pub struct Seine {
    play: Play,
    crew: Crew,
    sound: sound::Sound,
    brush: brush::Brush,
    ground: Layer,
    paint: Layer,
    ground_bd: Backdrop,
    sack: Backdrop,
    painted: bool,
    drawn: Option<i64>,
    drawing: i64,
    /// the song's last cue sounded: the net, the beat, and 0 call / 1 pull
    cued: (u32, i32, u8),
    filled: u8,
    rng: u32,
    t: f64,
    size: [u32; 2],
    ppp: f64,
    still: bool,
}

impl Seine {
    fn lay(&self) -> Lay {
        Lay {
            w: self.size[0] as f32,
            h: self.size[1] as f32,
            ppp: self.ppp as f32,
        }
    }

    fn rand(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        self.rng as f32 / u32::MAX as f32
    }

    /// The song's cues, from the haul's clock: the caller's call, then the answer, the stick and the
    /// whistle on the pull. Every phone sings it from the same clock.
    fn sing(&mut self) {
        let g = &self.play.game;
        if g.ph != Phase::Haul {
            return;
        }
        let into = g.c - game::SET;
        if into < 0.0 {
            return;
        }
        let k = (into / game::BEAT).floor() as i32;
        let at = into - f64::from(k) * game::BEAT;
        let n = g.n;
        if self.cued.0 != n {
            self.cued = (n, -2, 1);
        }
        let spread = if g.rt { 0.04 } else { 0.7 };
        if self.cued < (n, k, 0) && at >= 0.02 && at < game::PULL {
            self.sound.hit(Hit::Call {
                phrase: (k.rem_euclid(4)) as u8,
            });
            self.cued = (n, k, 0);
        }
        if self.cued < (n, k, 1) && at >= game::PULL {
            self.sound.hit(Hit::Answer { spread });
            self.sound.hit(Hit::Knock);
            if k % 2 == 0 {
                self.sound.hit(Hit::Whistle);
            }
            self.cued = (n, k, 1);
        }
    }

    fn hear(&mut self, ctx: &mut Ctx, e: Ev) {
        match e {
            Ev::Pull { seat, pull, mine } => {
                let worth = pull.map_or(3, Pull::code);
                self.sound.hit(Hit::Pull { seat, worth, mine });
                if mine {
                    ctx.haptic();
                }
            }
            Ev::Came(s) if s != self.play.me => self.sound.hit(Hit::Greet {
                pan: if s % 2 == 0 { -0.7 } else { 0.7 },
            }),
            Ev::Went(s) => self.sound.hit(Hit::Farewell {
                pan: if s % 2 == 0 { -0.7 } else { 0.7 },
            }),
            Ev::Phase(Phase::Beach) => self.sound.hit(Hit::Cheer),
            _ => {}
        }
    }

    /// What the catch, the leaps and the breakers bring to the ear.
    fn beach_sounds(&mut self, dt: f64) {
        let g = self.play.game.clone();
        if g.ph == Phase::Catch {
            let k = (((g.c - 0.6) / 0.32).floor().max(0.0) as u8).min(g.last);
            while self.filled < k {
                self.sound.hit(Hit::Basin { k: self.filled });
                self.filled += 1;
            }
        } else {
            self.filled = 0;
        }
        if g.ph == Phase::Haul {
            let look = self.play.look;
            let skew = ((look.p[0] - look.p[1]).abs() - 0.025).max(0.0);
            let rate = (look.g[0] + look.g[1]) * 1.6 + skew * 18.0 + 0.04;
            if self.rand() < (rate as f64 * dt * 1.4) as f32 {
                let side = if look.g[0] > look.g[1] { -0.6 } else { 0.6 };
                self.sound.hit(Hit::Splash { pan: side });
            }
        }
        // the breakers: loudest as a crest comes down on the sand (scene.rs's surf)
        let st = f64::from(g.n % 64) * 97.0 + g.c;
        let mut level: f32 = 0.0;
        for k in 0..3 {
            let age = (st + f64::from(k) * 6.2 / 3.0).rem_euclid(6.2) as f32;
            let d = (age - 3.4) / 0.7;
            level = level.max((-d * d).exp());
        }
        self.sound.0.surf.set(0.25 + 0.75 * level);
    }

    fn paint_ground(&mut self, ctx: &mut Ctx) {
        let params = BackdropParams {
            time: 0.0,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                self.ppp as f32,
                lay::HORIZON,
                lay::SHORE,
                0.0,
                0.0,
                0.0,
                0.0,
                0.0,
            ],
        };
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.ground_bd
            .render(&ctx.gpu, &mut enc, &self.ground.view, self.size, &params);
        ctx.gpu.queue.submit([enc.finish()]);
        // (each brush render in its own submission: its strokes are written to the one buffer it keeps)
        let lay = self.lay();
        shore::paint(&mut self.brush, &lay);
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.brush
            .render(&ctx.gpu, &mut enc, &self.ground.view, self.size, None, 0.0);
        ctx.gpu.queue.submit([enc.finish()]);
        self.painted = true;
    }

    fn paint_drawing(&mut self, ctx: &mut Ctx) {
        let frame = scene::Frame {
            lay: self.lay(),
            g: &self.play.game,
            look: self.play.look,
            crew: &self.crew,
            t: self.drawing as f64 / DRAWINGS,
            skew: if self.play.rules.even { 0.4 } else { 1.0 },
        };
        frame.paint(&mut self.brush);
        let boil = if self.still {
            0.0
        } else {
            (self.drawing % 3) as f32
        };
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.ground.composite(&mut enc, &self.paint.view);
        self.brush
            .render(&ctx.gpu, &mut enc, &self.paint.view, self.size, None, boil);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn make_layers(&mut self, ctx: &mut Ctx) {
        self.ground = Layer::new(&ctx.gpu, self.size);
        self.paint = Layer::new(&ctx.gpu, self.size);
        self.sack = Backdrop::textured(&ctx.gpu, "seine sack", SACK, &self.paint.view);
        self.painted = false;
        self.drawn = None;
    }

    /// Points, for the plans and the demo.
    fn pt(&self, q: [f32; 2]) -> [f64; 2] {
        [f64::from(q[0]) / self.ppp, f64::from(q[1]) / self.ppp]
    }
}

impl Toy for Seine {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let paint = Layer::new(&ctx.gpu, size);
        let sack = Backdrop::textured(&ctx.gpu, "seine sack", SACK, &paint.view);
        Ok(Seine {
            play: Play::new(),
            crew: Crew::default(),
            sound: sound::Sound::default(),
            brush: brush::Brush::new(&ctx.gpu, ctx.gpu.format),
            ground: Layer::new(&ctx.gpu, size),
            paint,
            ground_bd: Backdrop::new(&ctx.gpu, "seine ground", GROUND),
            sack,
            painted: false,
            drawn: None,
            drawing: 0,
            cued: (0, 8, 1),
            filled: 0,
            rng: 0x5E1E_0001,
            t: 0.0,
            size,
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
        })
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.sack.ready() && self.ground_bd.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.make_layers(ctx);
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        if e.phase == Touch::Down {
            self.play.pull(&mut ctx.together);
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        self.play.update(&mut ctx.together, t, dt);
        let evs: [Option<Ev>; 16] = {
            let mut a = [None; 16];
            for (k, e) in self.play.take().take(16).enumerate() {
                a[k] = Some(e);
            }
            a
        };
        for e in evs.into_iter().flatten() {
            self.crew.event(&e, t);
            self.hear(ctx, e);
        }
        self.crew.follow(self.play.me, &self.play.here, t);
        self.sing();
        self.beach_sounds(dt);
        let rate = if self.still { DRAWINGS / 2.0 } else { DRAWINGS };
        self.drawing = (t * rate).floor() as i64;
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if !self.painted {
            self.paint_ground(ctx);
            self.drawn = None;
        }
        if self.drawn != Some(self.drawing) {
            self.paint_drawing(ctx);
            self.drawn = Some(self.drawing);
        }
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [self.ppp as f32, 0.64, 0.17, 0.0, 0.0, 0.0, 0.0, 0.0],
        };
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.sack
            .render(&ctx.gpu, &mut enc, target, [ctx.width, ctx.height], &params);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn together(&self) -> Option<toy_kit::together::Together> {
        Some(toy_kit::together::Together::new("seine", 4))
    }

    fn save(&self) -> Option<String> {
        Some(format!("{} {}", self.play.game.best, self.play.game.n))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let v: Vec<u32> = saved
            .split_whitespace()
            .take(2)
            .filter_map(|s| s.parse().ok())
            .collect();
        if let [best, n] = v[..] {
            let g = &mut self.play.game;
            g.best = best.min(u32::from(game::BASINS)) as u8;
            g.n = n % 1_000_000;
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let lay = self.lay();
        let mut out: Vec<(String, [f64; 2])> = (0..4u8)
            .map(|s| (format!("seat{s}"), self.pt(lay.seat_hands(s))))
            .collect();
        out.push(("mine".into(), self.pt(lay.seat_hands(self.play.me))));
        out.push(("sea".into(), self.pt([lay.w * 0.5, lay.h * 0.4])));
        out
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let p = self.pt(self.lay().seat_hands(self.play.me));
        let strokes = (0..3)
            .map(|k| info::Stroke {
                start: 0.4 + f64::from(k) * game::BEAT,
                seconds: 0.25,
                path: vec![p, [p[0], p[1] + 30.0]],
            })
            .collect();
        Some(info::Demo::new(
            "A seine hauled to a song. Tap as the crew lean back.",
            strokes,
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "At Keta, two lines of fishers haul a seine net up the beach to a song.",
            "The crew pull on the song's answer and rest on the call. Out of time, the net sags and fish slip out.",
            "The rules are above: what happens if you switch one off?",
            "Tap as the crew lean back.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Ghana's hand-painted film posters",
            maker: "the video clubs' sign painters",
            place: "Accra",
            year: 1985,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        crate::words::museum()
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        let r = self.play.rules;
        toy_kit::switches::Switch::all(&RULES, &[r.in_time, r.even])
    }

    fn set_switch(&mut self, ctx: &mut Ctx, i: usize, on: bool) {
        let mut r: Rules = self.play.rules;
        match i {
            0 => r.in_time = on,
            1 => r.even = on,
            _ => return,
        }
        self.play.set_rules(&mut ctx.together, r);
    }
}

toy_kit::ios_shell!(Seine);
