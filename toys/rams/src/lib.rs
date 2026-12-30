//! Rams (a working title): two bighorn rams on a ledge of Ram Mountain, Alberta, in the November rut, for
//! two people on one phone. Each holds their half: held, your ram backs away up its end of the ledge and
//! rears; let go, it charges. They meet head on with a crack heard across the valley, and the one with the
//! more momentum (mass times speed: the longer run-up) shoves the other back toward its end (`ledge.rs`).
//! Over the brink loses the round; first to three. A side no one holds plays itself.
//!
//! It is painted as Amanda Forbis and Wendy Tilby made *Wild Life* (NFB, Calgary, 2011): every frame
//! animated on the computer, printed on paper, painted over by hand in gouache and scanned back in. Here
//! each frame's rams are posed (`ram.rs`), printed as a thin line and painted in strokes of gouache
//! (`brush.rs`, `brush.wgsl`: flat washes, as the film's large areas sit) twelve times a second, each sheet
//! a new painting, over two held paintings, the valley far below and the bench on clear paper (`ground.rs`),
//! with the clouds passing between them (`clouds.rs`, `layer.rs`); each player's score and thumb's ring are
//! in their ram's own colours (`marks.rs`); and the scanner reads it (`scan.wgsl`). The sound is a Foley
//! stage's and the valley's echo, through a limiter (`sound.rs`).

pub mod bots;
pub mod brush;
pub mod clouds;
pub mod duel;
pub mod eagle;
pub mod ewes;
pub mod fx;
pub mod ground;
pub mod layer;
pub mod ledge;
pub mod marks;
pub mod mind;
pub mod museum;
pub mod ram;
pub mod sound;
pub mod view;

use brush::{Brushes, Hand};
use duel::Duel;
use ledge::{Act, Ev};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::chrome::Haptic;
use toy_kit::rounds::{self, Event, Stage};
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};
use view::View;

/// Ram Mountain, Alberta (lon, lat).
pub const PLACE: (f64, f64) = (-115.73, 52.36);

/// Paintings a second (each shown for two frames of 24).
const DRAWINGS: f64 = 12.0;

const SCAN: &str = include_str!("scan.wgsl");

/// A texture of the screen's size the brushes paint into.
struct Sheet {
    tex: wgpu::Texture,
    view: wgpu::TextureView,
}

impl Sheet {
    fn new(ctx: &Ctx, label: &str, size: [u32; 2]) -> Sheet {
        let tex = ctx.gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width: size[0].max(1),
                height: size[1].max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: ctx.gpu.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_SRC
                | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let view = tex.create_view(&Default::default());
        Sheet { tex, view }
    }
}

pub struct Rams {
    duel: Duel,
    fx: fx::Fx,
    sound: sound::Sound,
    brushes: Brushes,
    hand: Hand,
    /// the held paintings: the valley far below (opaque) and the bench on clear paper
    valley: Sheet,
    bench: Sheet,
    lay: layer::Layer,
    sheet: Sheet,
    /// strokes painted under the bench (clouds, the eagle) before those over it
    below: usize,
    scan: Backdrop,
    ground_painted: bool,
    drawn: Option<i64>,
    drawing: i64,
    /// the poses the sheet shows, taken when its drawing came due
    poses: [ram::Pose; 2],
    size: [u32; 2],
    ppp: f64,
    still: bool,
    t: f64,
    /// how far each ram's head is turned to show its horns, and when it last clashed
    turn: [f64; 2],
    clashed: f64,
    /// each seat's score as last seen, and when it last went up (for the mark's painting in)
    scored: [u32; 2],
    scored_at: [f64; 2],
    /// the moment held still when a ram goes over (s left)
    freeze: f64,
    /// the last time a tumbling ram threw up dust, and each ram last breathed out
    dusted: f64,
    breathed: [f64; 2],
}

impl Rams {
    fn points(&self) -> [f64; 2] {
        [
            self.size[0] as f64 / self.ppp,
            self.size[1] as f64 / self.ppp,
        ]
    }

    /// Where the ledge lies on this screen.
    pub fn view(&self) -> View {
        let up = self.duel.seats.seat(0).edge.up();
        View::new([self.size[0] as f64, self.size[1] as f64], self.ppp, up)
    }

    fn pose(&self, i: usize) -> ram::Pose {
        let r = &self.duel.ledge.rams[i];
        ram::Pose {
            s: self.duel.ledge.s(i),
            facing: if i == 0 { 1.0 } else { -1.0 },
            rear: r.rear,
            duck: r.duck,
            stride: r.stride,
            down: r.down,
            turn: self.turn[i],
            coat: i as u8,
            speed: r.v.abs(),
            roll: r.roll,
            spin: 0.35 * (r.roll * 0.37).sin(),
        }
    }

    fn resized(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp.max(0.1);
        self.duel.resize(self.points());
        self.valley = Sheet::new(ctx, "rams valley", self.size);
        self.bench = Sheet::new(ctx, "rams bench", self.size);
        self.lay.set(&ctx.gpu, &self.bench.view);
        self.sheet = Sheet::new(ctx, "rams sheet", self.size);
        self.scan = Backdrop::textured(&ctx.gpu, "rams scan", SCAN, &self.sheet.view);
        self.ground_painted = false;
        self.drawn = None;
    }

    /// A ram's middle on the screen (points).
    fn ram_pt(&self, i: usize) -> [f64; 2] {
        let v = self.view();
        let s = self.duel.ledge.s(i) - if i == 0 { 0.7 } else { -0.7 };
        let p = v.px(s, ground::LANE);
        [p[0] / self.ppp, p[1] / self.ppp]
    }

    /// Paints the held ground, once for a screen: the valley, and the bench on clear paper.
    fn paint_ground(&mut self, ctx: &mut Ctx) {
        let v = self.view();
        self.hand.reseed(1979);
        self.hand.shift = [0.0, 0.0];
        self.hand.strokes.clear();
        ground::valley(&mut self.hand, &v);
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.brushes.render(
            &ctx.gpu,
            &mut enc,
            &self.valley.view,
            self.size,
            self.ppp,
            &self.hand.strokes,
            Some([0.36, 0.33, 0.2, 1.0]),
        );
        ctx.gpu.queue.submit([enc.finish()]);
        self.hand.strokes.clear();
        ground::bench(&mut self.hand, &v);
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.brushes.render(
            &ctx.gpu,
            &mut enc,
            &self.bench.view,
            self.size,
            self.ppp,
            &self.hand.strokes,
            Some([0.0, 0.0, 0.0, 0.0]),
        );
        ctx.gpu.queue.submit([enc.finish()]);
        self.hand.strokes.clear();
        self.hand.wash = 0.0;
        self.ground_painted = true;
    }

    /// Paints this drawing's sheet: what passes below the bench, the bench laid over it, then the marks,
    /// what flies and the rams.
    fn paint_sheet(&mut self, ctx: &mut Ctx, d: i64) {
        let v = self.view();
        let seed = if self.still { 7 } else { d as u64 };
        self.hand.reseed(seed.wrapping_mul(31) ^ 0x5EED);
        // each painted sheet goes onto the scanner a little differently from the last
        let k = if self.still { 0.0 } else { 0.5 * self.ppp };
        self.hand.shift = [self.hand.rng.signed() * k, self.hand.rng.signed() * k];
        self.hand.strokes.clear();
        let t = if self.still {
            (self.t / 4.0).floor() * 4.0
        } else {
            self.t
        };
        clouds::paint(&mut self.hand, &v, t);
        self.hand.wash = 0.0;
        eagle::paint(&mut self.hand, &v, self.t, |_, _| false);
        ewes::paint(&mut self.hand, &v, t, self.t - self.clashed);
        self.below = self.hand.strokes.len();
        let l = &self.duel.ledge.rams;
        ground::crumbled(&mut self.hand, &v, [l[0].lost, l[1].lost]);
        self.paint_thumbs(false);
        // what flies is painted first, so the rams stand in their dust
        self.fx.paint(&mut self.hand, &v);
        for i in 0..2 {
            ram::paint(&mut self.hand, &v, &self.poses[i]);
        }
        self.paint_tally();
        self.paint_thumbs(true);
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        enc.copy_texture_to_texture(
            self.valley.tex.as_image_copy(),
            self.sheet.tex.as_image_copy(),
            wgpu::Extent3d {
                width: self.size[0],
                height: self.size[1],
                depth_or_array_layers: 1,
            },
        );
        let n = self.hand.strokes.len() as u32;
        self.brushes
            .upload(&ctx.gpu, self.size, self.ppp, &self.hand.strokes);
        self.brushes
            .draw(&mut enc, &self.sheet.view, 0..self.below as u32, None);
        self.lay.lay(&mut enc, &self.sheet.view);
        self.brushes
            .draw(&mut enc, &self.sheet.view, self.below as u32..n, None);
        ctx.gpu.queue.submit([enc.finish()]);
        self.hand.strokes.clear();
    }

    /// Each player's score along their edge, in their ram's colours.
    fn paint_tally(&mut self) {
        let first = self.duel.m.rules().first_to;
        let winner = self.duel.winner();
        for i in 0..2 {
            let seat = *self.duel.seats.seat(i);
            let score = self.duel.m.scores().get(i).copied().unwrap_or(0);
            let beat = if winner == Some(i) {
                (0.5 + 0.5 * (self.t * 4.0).sin()).powi(2)
            } else {
                0.0
            };
            for (k, t) in rounds::tally(&seat, score, first, 40.0, 52.0)
                .iter()
                .enumerate()
            {
                let c = [t.at[0] * self.ppp, t.at[1] * self.ppp];
                // the newest won is the one being painted in
                let since = if k + 1 == score as usize {
                    self.t - self.scored_at[i]
                } else {
                    10.0
                };
                marks::score(
                    &mut self.hand,
                    c,
                    13.0 * self.ppp,
                    t.angle,
                    ram::TEAM[i],
                    t.won,
                    since,
                    beat,
                    self.ppp,
                );
            }
        }
    }

    /// The mark under each thumb (`held`: over the rams, where a finger is down), or waiting pale at its
    /// half's middle under the rams.
    fn paint_thumbs(&mut self, held: bool) {
        let l = &self.duel.ledge;
        for i in 0..2 {
            let r = &l.rams[i];
            // the ring curls round as the ram rears: full, it's up and goes when let go; it trembles as
            // the hold tires it
            let k = if r.act == Act::Back {
                (r.since / ledge::REAR_UP).min(1.0)
            } else {
                0.0
            };
            let strain = r.strain();
            match (held, self.duel.thumb(i)) {
                (true, Some(p)) => {
                    let c = [p[0] * self.ppp, p[1] * self.ppp];
                    marks::thumb(
                        &mut self.hand,
                        c,
                        46.0 * self.ppp,
                        ram::TEAM[i],
                        k,
                        strain,
                        1.0,
                        self.t,
                        self.ppp,
                    );
                }
                (false, None) => {
                    let m = self.duel.seats.seat(i).middle();
                    let c = [m[0] * self.ppp, m[1] * self.ppp];
                    marks::thumb(
                        &mut self.hand,
                        c,
                        46.0 * self.ppp,
                        ram::TEAM[i],
                        k,
                        strain,
                        0.55,
                        self.t,
                        self.ppp,
                    );
                }
                _ => {}
            }
        }
    }

    /// Notes when a seat's score goes up, so its mark is painted in from then.
    fn track_score(&mut self, t: f64) {
        for i in 0..2 {
            let now = self.duel.m.scores().get(i).copied().unwrap_or(0);
            if now > self.scored[i] {
                self.scored_at[i] = t;
            }
            self.scored[i] = now;
        }
    }

    /// What goes on round the rams: a tumbling one's dust, a winded one's breath, what flies, and each
    /// turning its head.
    fn life(&mut self, t: f64, dt: f64, sim: f64) {
        // a tumbling ram throws up dust as it goes
        for i in 0..2 {
            let r = &self.duel.ledge.rams[i];
            if r.act == Act::Fall && r.roll > 0.0 && t - self.dusted > 0.07 {
                self.dusted = t;
                let s = self.duel.ledge.s(i) - if i == 0 { 0.7 } else { -0.7 };
                self.fx.puff(s, ground::LANE, 1.0);
            }
        }
        // a winded ram's breath steams, quicker and heavier the more it's blown
        for i in 0..2 {
            let r = &self.duel.ledge.rams[i];
            let blown = 1.0 - r.wind;
            if blown > 0.25 && r.act != Act::Fall && t - self.breathed[i] > 0.9 - 0.6 * blown {
                self.breathed[i] = t;
                let ahead = if i == 0 { 1.0 } else { -1.0 };
                self.fx.breath(
                    self.duel.ledge.s(i) + ahead * 0.1,
                    ground::LANE,
                    ahead,
                    blown,
                );
            }
        }
        self.fx.step(sim, |s, x| {
            s.abs() < ledge::BRINK + 0.2 && x > ground::west(s) && x < ground::east(s)
        });
        // after a clash each turns its head side to side, showing its horns
        for i in 0..2 {
            let r = &self.duel.ledge.rams[i];
            let quit = self.duel.giving_up(i);
            let target = if quit > 0.0 {
                // giving up: it looks away down the valley
                quit
            } else if r.act == Act::Reel || (r.act == Act::Stand && t - self.clashed < 2.5) {
                ((t - self.clashed) * 2.2 + i as f64 * 1.3).sin()
            } else {
                0.0
            };
            self.turn[i] += (target - self.turn[i]) * (1.0 - (-dt / 0.3).exp());
        }
    }

    /// Sounds and feels the match: the count-in's stamps, the go, the win.
    fn tell_rounds(&mut self, ctx: &mut Ctx, rounds: &[Event]) {
        for e in rounds {
            match e {
                Event::Beat(_) => {
                    // both stamp on each beat of the count-in
                    for i in 0..2 {
                        let s = self.duel.ledge.s(i);
                        self.fx.puff(s, ground::LANE, 0.6);
                    }
                    self.sound.hit(sound::Hit::Stamp { go: false });
                    ctx.feel(Haptic::Tick);
                }
                Event::Go => {
                    self.sound.hit(sound::Hit::Stamp { go: true });
                    ctx.feel(Haptic::Soft);
                }
                Event::Won(_) => {
                    self.sound.hit(sound::Hit::Won);
                }
                _ => {}
            }
        }
    }

    /// Sounds and feels what happened.
    fn tell(&mut self, ctx: &mut Ctx, told: &duel::Told) {
        let v = self.view();
        let _ = v;
        for e in &told.ledge {
            match *e {
                Ev::Clash { closing, slide, at } => {
                    let k = (closing / (2.0 * ledge::TOP)).clamp(0.0, 1.0);
                    self.fx.clash(at, ground::LANE, k.sqrt());
                    self.sound.hit(sound::Hit::Clash {
                        hard: k as f32,
                        pan: pan_of(&self.view(), at),
                        echo: self.duel.ledge.on[ledge::ECHO],
                    });
                    let _ = slide;
                    // the phone buzzes only once someone plays, not for the two playing themselves
                    if !matches!(self.duel.m.stage(), Stage::Ready) {
                        ctx.feel(Haptic::Thud);
                    }
                    self.clashed = self.t;
                }
                Ev::Step { ram, hard } => {
                    let s = self.duel.ledge.s(ram);
                    if hard > 0.5 {
                        self.fx.puff(s, ground::LANE, hard * 0.5);
                    }
                    self.sound.hit(sound::Hit::Hoof {
                        hard: hard as f32,
                        pan: pan_of(&self.view(), s),
                    });
                }
                Ev::Scree { ram, amount } => {
                    if self.fx.bits.len() < 120 {
                        let edge = ledge::BRINK - self.duel.ledge.rams[ram].lost;
                        let s = if ram == 0 { -edge } else { edge };
                        self.fx.stones(s, ground::LANE, 1);
                    }
                    self.sound.hit(sound::Hit::Scree {
                        amount: amount as f32,
                        pan: if ram == 0 { -0.4 } else { 0.4 },
                    });
                }
                Ev::Fell { ram } => {
                    let s = if ram == 0 {
                        -ledge::BRINK
                    } else {
                        ledge::BRINK
                    };
                    self.fx.stones(s, ground::LANE, 14);
                    self.fx.clash(s, ground::LANE, 1.0);
                    self.freeze = 0.35;
                    self.sound.hit(sound::Hit::Fall {
                        pan: if ram == 0 { -0.4 } else { 0.4 },
                    });
                    if !matches!(self.duel.m.stage(), Stage::Ready) {
                        ctx.feel(Haptic::Firm);
                    }
                }
                Ev::Stamp { ram } => {
                    let s = self.duel.ledge.s(ram);
                    self.fx.puff(s, ground::LANE, 0.5);
                    self.sound.hit(sound::Hit::Hoof {
                        hard: 0.7,
                        pan: pan_of(&self.view(), s),
                    });
                }
                Ev::Quit { ram } => {
                    self.sound.hit(sound::Hit::Snort {
                        pan: pan_of(&self.view(), self.duel.ledge.s(ram)),
                    });
                }
                Ev::Rear { ram } => {
                    self.sound.hit(sound::Hit::Snort {
                        pan: pan_of(&self.view(), self.duel.ledge.s(ram)),
                    });
                }
            }
        }
        self.tell_rounds(ctx, &told.rounds);
    }
}

/// Where a point on the ledge sounds, left to right (the ledge runs up the phone, so its ends pan only a
/// little).
fn pan_of(v: &View, s: f64) -> f32 {
    let p = v.px(s, ground::LANE);
    ((p[0] / v.size[0].max(1.0)) * 2.0 - 1.0).clamp(-1.0, 1.0) as f32
}

impl Toy for Rams {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let ppp = ctx.ppp.max(0.1);
        let valley = Sheet::new(ctx, "rams valley", size);
        let bench = Sheet::new(ctx, "rams bench", size);
        let mut lay = layer::Layer::new(&ctx.gpu);
        lay.set(&ctx.gpu, &bench.view);
        let sheet = Sheet::new(ctx, "rams sheet", size);
        let scan = Backdrop::textured(&ctx.gpu, "rams scan", SCAN, &sheet.view);
        let duel = Duel::new([size[0] as f64 / ppp, size[1] as f64 / ppp]);
        let mut toy = Rams {
            duel,
            fx: fx::Fx::default(),
            sound: sound::Sound::default(),
            brushes: Brushes::new(&ctx.gpu, ctx.gpu.format),
            hand: Hand::new(1, ppp),
            valley,
            bench,
            lay,
            sheet,
            below: 0,
            scan,
            ground_painted: false,
            drawn: None,
            drawing: -1,
            poses: [ram::Pose::default(); 2],
            size,
            ppp,
            still: ctx.reduce_motion,
            t: 0.0,
            turn: [0.0; 2],
            clashed: -10.0,
            scored: [0; 2],
            scored_at: [-10.0; 2],
            freeze: 0.0,
            dusted: 0.0,
            breathed: [0.0; 2],
        };
        toy.poses = [toy.pose(0), toy.pose(1)];
        Ok(toy)
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.scan.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.resized(ctx);
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, _ctx: &mut Ctx, e: PointerEvent) {
        // a lift always goes through (its seat is the one it came down in), else the finger stays down
        let lift = matches!(e.phase, Phase::Up | Phase::Cancel);
        if !lift && !(e.x.is_finite() && e.y.is_finite() && e.t.is_finite()) {
            return;
        }
        self.duel.pointer(&e);
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        // the moment a ram goes over is held still a beat, then it tumbles
        let sim = if self.freeze > 0.0 {
            self.freeze -= dt;
            0.0
        } else {
            dt
        };
        // in small steps, so a hard charge can't pass through the other ram
        let n = ((sim / 0.01).ceil() as usize).clamp(1, 10);
        for k in 0..n {
            let told = self
                .duel
                .step(t - dt + dt * (k + 1) as f64 / n as f64, sim / n as f64);
            self.tell(ctx, &told);
        }
        self.track_score(t);
        self.life(t, dt, sim);
        let rate = if self.still { DRAWINGS / 2.0 } else { DRAWINGS };
        let d = (t * rate).floor() as i64;
        if d != self.drawing {
            self.drawing = d;
            self.poses = [self.pose(0), self.pose(1)];
        }
        let r = &self.duel.ledge.rams;
        self.sound.set(
            [r[0].held, r[1].held],
            [r[0].v as f32, r[1].v as f32],
            matches!(self.duel.m.stage(), Stage::Playing { .. }),
        );
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if !self.ground_painted {
            self.paint_ground(ctx);
            self.drawn = None;
        }
        if self.drawn != Some(self.drawing) {
            let d = self.drawing;
            self.paint_sheet(ctx, d);
            self.drawn = Some(d);
        }
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, self.ppp as f32, 0.0],
        };
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.scan
            .render(&ctx.gpu, &mut enc, target, [ctx.width, ctx.height], &params);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        Some(self.duel.save())
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        self.duel.restore(saved);
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let mut out = Vec::new();
        for (i, name) in ["near", "far"].iter().enumerate() {
            let m = self.duel.seats.seat(i).middle();
            out.push((format!("{name}-half"), m));
            out.push((format!("{name}-ram"), self.ram_pt(i)));
        }
        out
    }

    fn buttons(&self, _ctx: &Ctx) -> Vec<(String, [f64; 2])> {
        let say = self.duel.m.say();
        vec![
            (format!("The near ram, {say}"), self.ram_pt(0)),
            (format!("The far ram, {say}"), self.ram_pt(1)),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let a = self.duel.seats.seat(0).middle();
        let b = self.duel.seats.seat(1).middle();
        Some(info::Demo::new(
            "Two of you. Hold your half to rear, let go to charge.",
            vec![
                info::Stroke::hold(0.4, 1.4, a),
                info::Stroke::hold(0.6, 0.6, b),
            ],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Bighorn rams in the rut on Ram Mountain, Alberta, rear and meet head on at about 20 mph.",
            "Which gives way? The one with less momentum, or the one caught on its hind legs. The rules are above.",
            "Hold your half to rear and back up; let go to charge. A quick tap only stamps, a long hold tires it. With no finger down, your ram stands firm on all fours.",
            "Charge a ram while it is up on its hind legs to knock it far back. Shoved to its edge, it hangs on: hold to climb back before the next shove. A ram that stops charging gives up. Win three rounds.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Wild Life",
            maker: "Amanda Forbis and Wendy Tilby",
            place: "National Film Board of Canada, Calgary",
            year: 2011,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum::labels()
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&ledge::RULES, &self.duel.ledge.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.duel.ledge.on.get_mut(i) {
            *o = on;
        }
    }
}

toy_kit::ios_shell!(Rams);
