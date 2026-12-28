//! Rams (a working title): two bighorn rams on a ledge of Ram Mountain, Alberta, in the November rut, for
//! two people on one phone. Each holds their half: held, your ram backs away up its end of the ledge and
//! rears; let go, it charges. They meet head on with a crack heard across the valley, and the one with the
//! more momentum (mass times speed: the longer run-up) shoves the other back toward its end (`ledge.rs`).
//! Over the brink loses the round; first to three. A side no one holds plays itself.
//!
//! It is painted as Amanda Forbis and Wendy Tilby made *Wild Life* (NFB, Calgary, 2011): every frame
//! animated on the computer, printed on paper, painted over by hand in gouache and scanned back in. Here
//! each frame's rams are posed (`ram.rs`), printed as a thin line and painted in strokes of gouache
//! (`brush.rs`, `brush.wgsl`) twelve times a second, each sheet a new painting, laid over one held
//! painting of the ledge and the valley (`ground.rs`), and the scanner reads it (`scan.wgsl`). The sound is
//! a Foley stage's and the valley's echo (`sound.rs`).

pub mod brush;
pub mod duel;
pub mod eagle;
pub mod fx;
pub mod ground;
pub mod ledge;
pub mod museum;
pub mod ram;
pub mod sound;
pub mod view;

use brush::{hex, Brushes, Hand};
use duel::Duel;
use ledge::{Act, Ev};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::chrome::Haptic;
use toy_kit::rounds::{self, Event, Stage};
use toy_kit::{info, Ctx, PointerEvent, Synth, Toy};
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
    ground: Sheet,
    sheet: Sheet,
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
        }
    }

    fn resized(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp.max(0.1);
        self.duel.resize(self.points());
        self.ground = Sheet::new(ctx, "rams ground", self.size);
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

    /// Paints the held ground, once for a screen.
    fn paint_ground(&mut self, ctx: &mut Ctx) {
        let v = self.view();
        self.hand.reseed(1979);
        self.hand.shift = [0.0, 0.0];
        self.hand.strokes.clear();
        ground::paint(&mut self.hand, &v);
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.brushes.render(
            &ctx.gpu,
            &mut enc,
            &self.ground.view,
            self.size,
            self.ppp,
            &self.hand.strokes,
            // the board under the paint: the valley's dark green laid first
            Some([0.035, 0.07, 0.05, 1.0]),
        );
        ctx.gpu.queue.submit([enc.finish()]);
        self.hand.strokes.clear();
        self.ground_painted = true;
    }

    /// Paints this drawing's sheet: the ground under it, the rams, what flies, the score.
    fn paint_sheet(&mut self, ctx: &mut Ctx, d: i64) {
        let v = self.view();
        let seed = if self.still { 7 } else { d as u64 };
        self.hand.reseed(seed.wrapping_mul(31) ^ 0x5EED);
        // each painted sheet goes onto the scanner a little differently from the last
        let k = if self.still { 0.0 } else { 0.7 * self.ppp };
        self.hand.shift = [self.hand.rng.signed() * k, self.hand.rng.signed() * k];
        self.hand.strokes.clear();
        self.paint_tally(&v);
        eagle::paint(&mut self.hand, &v, self.t, |s, x| {
            s.abs() < ledge::BRINK + 0.45 && x > ground::west(s) - 0.1 && x < ground::east(s) + 0.1
        });
        // what flies is painted first, so the rams stand in their dust
        self.fx.paint(&mut self.hand, &v);
        for i in 0..2 {
            ram::paint(&mut self.hand, &v, &self.poses[i]);
        }
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        enc.copy_texture_to_texture(
            self.ground.tex.as_image_copy(),
            self.sheet.tex.as_image_copy(),
            wgpu::Extent3d {
                width: self.size[0],
                height: self.size[1],
                depth_or_array_layers: 1,
            },
        );
        self.brushes.render(
            &ctx.gpu,
            &mut enc,
            &self.sheet.view,
            self.size,
            self.ppp,
            &self.hand.strokes,
            None,
        );
        ctx.gpu.queue.submit([enc.finish()]);
        self.hand.strokes.clear();
    }

    /// Each player's score along their edge: a ram's horn for each round to win, painted in gold as it's
    /// won, a pale ghost of one until then.
    fn paint_tally(&mut self, v: &View) {
        let first = self.duel.m.rules().first_to;
        for i in 0..2 {
            let seat = *self.duel.seats.seat(i);
            let score = self.duel.m.scores().get(i).copied().unwrap_or(0);
            for t in rounds::tally(&seat, score, first, 34.0, 44.0) {
                let c = [t.at[0] * self.ppp, t.at[1] * self.ppp];
                // won: a horn's gold; to come: a ghost of one, the paint thinned
                let col = if t.won { hex(0xd8b273) } else { hex(0xe6dcc4) };
                let cover = if t.won { 1.0 } else { 0.3 };
                curl(&mut self.hand, c, 12.0 * self.ppp, t.angle, col, cover);
            }
        }
        let _ = v;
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
                    ctx.feel(Haptic::Thud);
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
                        let s = if ram == 0 {
                            -ledge::BRINK
                        } else {
                            ledge::BRINK
                        };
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
                    self.fx.stones(s, ground::LANE, 8);
                    self.sound.hit(sound::Hit::Fall {
                        pan: if ram == 0 { -0.4 } else { 0.4 },
                    });
                    ctx.feel(Haptic::Firm);
                }
                Ev::Rear { ram } => {
                    self.sound.hit(sound::Hit::Snort {
                        pan: pan_of(&self.view(), self.duel.ledge.s(ram)),
                    });
                }
            }
        }
        for e in &told.rounds {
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
}

/// Where a point on the ledge sounds, left to right (the ledge runs up the phone, so its ends pan only a
/// little).
fn pan_of(v: &View, s: f64) -> f32 {
    let p = v.px(s, ground::LANE);
    ((p[0] / v.size[0].max(1.0)) * 2.0 - 1.0).clamp(-1.0, 1.0) as f32
}

/// A horn's curl (a score mark): a spiral of strokes thinning as it winds in.
fn curl(h: &mut Hand, c: [f64; 2], r: f64, angle: f64, col: [f32; 3], cover: f64) {
    h.rag = 0.3;
    h.dry = 0.2;
    let mut prev = None;
    let n = 12;
    for k in 0..=n {
        let u = k as f64 / n as f64;
        let a = angle + 0.6 + u * 1.7 * std::f64::consts::PI;
        let rr = r * (1.0 - 0.55 * u);
        let p = [c[0] + a.cos() * rr, c[1] + a.sin() * rr];
        if let Some(q) = prev {
            h.stroke(q, p, r * 0.32 * (1.0 - 0.6 * u) + 1.0, col, cover);
        }
        prev = Some(p);
    }
}

impl Toy for Rams {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let ppp = ctx.ppp.max(0.1);
        let ground = Sheet::new(ctx, "rams ground", size);
        let sheet = Sheet::new(ctx, "rams sheet", size);
        let scan = Backdrop::textured(&ctx.gpu, "rams scan", SCAN, &sheet.view);
        let duel = Duel::new([size[0] as f64 / ppp, size[1] as f64 / ppp]);
        let mut toy = Rams {
            duel,
            fx: fx::Fx::default(),
            sound: sound::Sound::default(),
            brushes: Brushes::new(&ctx.gpu, ctx.gpu.format),
            hand: Hand::new(1, ppp),
            ground,
            sheet,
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
        if !(e.x.is_finite() && e.y.is_finite() && e.t.is_finite()) {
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
        // in small steps, so a hard charge can't pass through the other ram
        let n = ((dt / 0.01).ceil() as usize).clamp(1, 10);
        for k in 0..n {
            let told = self
                .duel
                .step(t - dt + dt * (k + 1) as f64 / n as f64, dt / n as f64);
            self.tell(ctx, &told);
        }
        let v = self.view();
        let wide = [ground::west(0.0), ground::east(0.0)];
        let _ = (v, wide);
        self.fx.step(dt, |s, x| {
            s.abs() < ledge::BRINK + 0.2 && x > ground::west(s) && x < ground::east(s)
        });
        // after a clash each turns its head side to side, showing its horns
        for i in 0..2 {
            let r = &self.duel.ledge.rams[i];
            let target = if r.act == Act::Reel || (r.act == Act::Stand && t - self.clashed < 2.5) {
                ((t - self.clashed) * 2.2 + i as f64 * 1.3).sin()
            } else {
                0.0
            };
            self.turn[i] += (target - self.turn[i]) * (1.0 - (-dt / 0.3).exp());
        }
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
            "Two of you. Hold your half to back up, let go to charge.",
            vec![
                info::Stroke::hold(0.4, 1.4, a),
                info::Stroke::hold(0.6, 0.6, b),
            ],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Bighorn rams in the rut on Ram Mountain, Alberta. They rear, run and meet head on at about 20 mph.",
            "Which one gives way? The one with less momentum: its mass times its speed. The rules are above.",
            "Hold your half to back up; the longer the run, the harder the blow. Let go to charge. Shove the other off its end three times.",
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
