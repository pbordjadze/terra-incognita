//! Olives (a working title): the olive harvest in a grove near Jaén, Andalusia, the biggest olive country
//! on Earth. One tree a round (`harvest.rs`): shake the phone and the tree shakes, and its olives let go
//! as ripe as they are, the black ones first (`tree.rs`), down onto the jute net laid under it; tip the
//! phone and the net tips, and they roll down it into the crate. The crate goes to the end of the row,
//! painted in the player's colour, and the next tree comes into view for the next player: pass the phone.
//! By touch, rub the tree to shake it, tap it to beat it with the pole, drag the net to tip it.
//!
//! Drawn as Garbancito de la Mancha was made (Barcelona, 1945): figures inked and painted on cels
//! (`cels.rs`) over a painted background, shot on Dufaycolor (`camera.wgsl`); the sound is a guitar the
//! olives pluck as they land, on the film's optical track (`sound.rs`).

pub mod cart;
pub mod cels;
mod crown;
pub mod harvest;
mod mule;
mod sound;
pub mod tree;

use cels::View;
use harvest::{Harvest, RULES};
use std::sync::Arc;
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Haptic, Phase as Touch, PointerEvent, Toy};

/// Where it is: the olive groves round Jaén, Andalusia (lon, lat).
pub const PLACE: (f64, f64) = (-3.79, 37.77);
/// From one tree to the next along the row (m).
pub const ROW: f32 = 7.4;
/// Frames of film a second: a new set of cels for each.
const FRAMES: f64 = 24.0;
/// How far the phone must lean (the sine of its tilt from where it was held as the round began) to tip
/// the net all the way: a small lean is enough.
const TILT_FULL: f64 = 0.22;
/// How quickly the phone's lean is followed, and how slowly the held position is re-learned (s).
const EASE: f64 = 0.2;
const RELEARN: f64 = 8.0;
/// A rub's speed (points a second) that shakes like a hard hand (2.5 g).
const RUB: f64 = 900.0;

const CAMERA: &str = include_str!("camera.wgsl");

struct Finger {
    id: u64,
    from: [f64; 2],
    last: [f64; 2],
    at: f64,
    last_t: f64,
    moved: f64,
    on_net: bool,
}

pub struct Olives {
    harvest: Harvest,
    painter: Painter,
    sheet: Layer,
    /// the painter's scratch for filling shapes
    xs: Vec<f32>,
    camera: Backdrop,
    ears: Arc<sound::Ears>,
    size: [u32; 2],
    ppp: f64,
    still: bool,
    fingers: Vec<Finger>,
    rub: f64,
    touch_slope: f64,
    lean: Option<f64>,
    neutral: f64,
    was_round: bool,
    t: f64,
    frame: i64,
    drawn: Option<i64>,
    felt: f64,
    /// the phone's shaking as last read, when it last changed, and as the tree feels it
    sensed: f64,
    sensed_at: f64,
    shake: f64,
}

impl Olives {
    /// How hard the phone shakes the tree: the sensor's level, held a little past each stroke (a crown
    /// keeps swinging between a hand's strokes), and let go when no new motion comes (a phone's motion
    /// stops arriving when it is still in some shells; the check's plans stop with the last stroke).
    fn shake_level(&mut self, ctx: &Ctx, t: f64, dt: f64) -> f64 {
        let raw = ctx.sensors.shaking.unwrap_or(0.0);
        let raw = if raw.is_finite() {
            raw.clamp(0.0, 4.0)
        } else {
            0.0
        };
        if raw != self.sensed {
            self.sensed = raw;
            self.sensed_at = t;
        }
        let stale = (t - self.sensed_at - 0.1).max(0.0);
        let now = raw * (-stale / 0.3).exp();
        self.shake = now.max(self.shake * (-dt / 0.5).exp());
        self.shake
    }

    fn view(&self) -> View {
        View::new([self.size[0] as f32, self.size[1] as f32])
    }

    /// A screen point (pt) to the row (m).
    fn world(&self, p: [f64; 2]) -> [f32; 2] {
        self.view()
            .world([(p[0] * self.ppp) as f32, (p[1] * self.ppp) as f32])
    }

    /// A place in the row (m) on the screen, in points.
    fn pt(&self, x: f32, h: f32, z: f32) -> [f64; 2] {
        let q = self.view().px(x, h, z);
        [q[0] as f64 / self.ppp, q[1] as f64 / self.ppp]
    }

    /// The phone's lean along the row now (the sine of its tilt: + to the right), eased.
    fn sense_lean(&mut self, ctx: &Ctx, dt: f64) {
        let Some(d) = ctx.sensors.downhill() else {
            self.lean = None;
            return;
        };
        let x = d[0].clamp(-1.0, 1.0);
        let k = 1.0 - (-dt / EASE).exp();
        self.lean = Some(match self.lean {
            Some(l) => l + (x - l) * k,
            None => {
                self.neutral = x;
                x
            }
        });
    }

    /// The slope the player asks of the net: the phone's lean from where it was held, and a finger's drag.
    /// A lean past a fifth of the full tip counts as playing.
    fn slope(&mut self, dt: f64, round_began: bool) -> f64 {
        let Some(l) = self.lean else {
            return self.touch_slope;
        };
        if round_began {
            self.neutral = l;
        }
        // with nothing on the net there is nothing to tip: the held position is slowly re-learned
        let on_net = self.harvest.count(tree::At::Net).iter().sum::<usize>();
        if on_net == 0 {
            self.neutral += (l - self.neutral) * (1.0 - (-dt / RELEARN).exp());
        }
        let lean = ((l - self.neutral) / TILT_FULL).clamp(-1.0, 1.0);
        if lean.abs() > 0.2 {
            self.harvest.lean();
        }
        (lean * 0.45 + self.touch_slope).clamp(-0.5, 0.5)
    }

    fn listen(&mut self, ctx: &mut Ctx, level: f64) {
        let h = &self.harvest.heard;
        let ears = &self.ears;
        ears.shaking.set(level as f32);
        ears.rolling.set(h.rolling);
        let n: u16 = h.landed.iter().sum();
        for (ripe, &k) in h.landed.iter().enumerate() {
            for _ in 0..k.min(3) {
                ears.send(sound::Ev::Land {
                    ripe: ripe as u8,
                    x: 0.0,
                });
            }
        }
        for _ in 0..h.thud.min(3) {
            ears.send(sound::Ev::Thud { x: 0.0 });
        }
        if h.struck {
            let x = self.harvest.strikes.last().map_or(0.0, |s| s.at[0] / 3.0);
            ears.send(sound::Ev::Clack { x });
        }
        if h.crated > 0 {
            ears.send(sound::Ev::Crate { n: h.crated as f32 });
        }
        if h.marked {
            ears.send(sound::Ev::Strum);
            ctx.feel(Haptic::Thud);
        }
        if h.new_tree {
            ears.send(sound::Ev::Turn);
        }
        for _ in 0..h.chalk.min(3) {
            ears.send(sound::Ev::Chalk);
        }
        if h.best {
            // the sprig laid on the fullest crate: the cadence comes home, strummed
            ears.send(sound::Ev::Best);
            ctx.feel(Haptic::Firm);
        }
        // the olives' landing felt in the hand, now and then
        if self.harvest.playing && n > 0 && self.t - self.felt > 0.3 {
            self.felt = self.t;
            ctx.feel(Haptic::Tick);
        }
    }

    fn paint(&mut self, ctx: &mut Ctx) {
        let v = self.view();
        let line = (1.25 * self.ppp) as f32;
        // each sheet traced anew, unless motion is to be kept still
        let sheet = if self.still { 0 } else { self.frame };
        cels::paint(
            &mut self.painter,
            &mut self.xs,
            v,
            &self.harvest,
            line,
            sheet,
        );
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

    fn walked(&self) -> f32 {
        let w = self.harvest.walk();
        w * w * (3.0 - 2.0 * w) * ROW + self.harvest.trees as f32 * ROW
    }
}

impl Toy for Olives {
    fn senses(&self) -> toy_kit::Senses {
        // the shake shakes the tree; the phone's lean tips the net
        toy_kit::Senses {
            shake: true,
            gravity: true,
            field: false,
            heading: false,
        }
    }

    // (its camera's pipeline is made on a thread of its own: toy_kit::backdrop)
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.camera.ready()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let sheet = Layer::new(&ctx.gpu, size);
        let camera = Backdrop::textured(&ctx.gpu, "olives camera", CAMERA, &sheet.view);
        let mut harvest = Harvest::new(1);
        // it opens with the picker's pole just striking the laden tree, the first olives in the air
        for _ in 0..(0.45 * 120.0) as usize {
            harvest.step(1.0 / 120.0, 0.0, 0.0);
        }
        Ok(Olives {
            harvest,
            painter: Painter::new(&ctx.gpu),
            sheet,
            xs: Vec::with_capacity(64),
            camera,
            ears: Arc::new(sound::Ears::new()),
            size,
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
            fingers: Vec::with_capacity(4),
            rub: 0.0,
            touch_slope: 0.0,
            lean: None,
            neutral: 0.0,
            was_round: false,
            t: 0.0,
            frame: 0,
            drawn: None,
            felt: 0.0,
            sensed: 0.0,
            sensed_at: 0.0,
            shake: 0.0,
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.sheet = Layer::new(&ctx.gpu, self.size);
        self.camera = Backdrop::textured(&ctx.gpu, "olives camera", CAMERA, &self.sheet.view);
        self.drawn = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let p = [e.x, e.y];
        match e.phase {
            Touch::Down => {
                if self.fingers.len() >= 4 {
                    return;
                }
                let ground = self.pt(0.0, 0.0, 0.0)[1];
                self.fingers.push(Finger {
                    id: e.id,
                    from: p,
                    last: p,
                    at: e.t,
                    last_t: e.t,
                    moved: 0.0,
                    on_net: p[1] > ground,
                });
                self.harvest.play();
            }
            Touch::Move => self.moved(e.id, p, e.t),
            Touch::Up | Touch::Cancel => {
                let Some(i) = self.fingers.iter().position(|f| f.id == e.id) else {
                    return;
                };
                let f = self.fingers.remove(i);
                if f.on_net {
                    if !self.fingers.iter().any(|f| f.on_net) {
                        self.touch_slope = 0.0;
                    }
                } else if e.phase == Touch::Up && f.moved < 12.0 && e.t - f.at < 0.5 {
                    // a tap on the tree: the pole beats it there
                    let w = self.world(p);
                    self.harvest.play();
                    self.harvest.strike(w);
                    ctx.feel(Haptic::Soft);
                }
            }
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        let dt = dt.clamp(0.0, 0.1);
        self.sense_lean(ctx, dt);
        self.rub *= (-dt / 0.3).exp();
        let level = self.shake_level(ctx, t, dt).max(self.rub);
        let steps = (dt * 120.0).ceil().max(1.0) as usize;
        let h = (dt / steps as f64) as f32;
        let mut heard = harvest::Heard::default();
        for _ in 0..steps {
            // a round begun by a shake, a touch or a tip takes the phone's level as it is held now
            let round = self.harvest.players_round();
            let began = round && !self.was_round;
            self.was_round = round;
            let slope = self.slope(h as f64, began) as f32;
            self.harvest.step(h, level as f32, slope);
            let s = &self.harvest.heard;
            for i in 0..3 {
                heard.landed[i] += s.landed[i];
            }
            heard.thud += s.thud;
            heard.crated += s.crated;
            heard.rolling = heard.rolling.max(s.rolling);
            heard.struck |= s.struck;
            heard.marked |= s.marked;
            heard.new_tree |= s.new_tree;
            heard.chalk += s.chalk;
            heard.best |= s.best;
        }
        self.harvest.heard = heard;
        self.listen(ctx, level);
        self.frame = (t * FRAMES).floor() as i64;
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if self.drawn != Some(self.frame) {
            self.paint(ctx);
            self.drawn = Some(self.frame);
        }
        let e = (self.frame.rem_euclid(100_000)) as f32;
        let still = if self.still { 1.0 } else { 0.0 };
        let flicker = 1.0 + 0.025 * (((e * 12.9898).sin() * 43758.5).fract() - 0.5) * (1.0 - still);
        let v = self.view();
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                self.walked() % 2000.0,
                e,
                self.ppp as f32,
                still,
                flicker,
                (self.frame.rem_euclid(997)) as f32 * 0.37 + 0.5,
                v.ground,
                v.s,
            ],
        };
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.camera
            .render(&ctx.gpu, &mut enc, target, [ctx.width, ctx.height], &params);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn toy_kit::Synth>> {
        Some(Box::new(sound::Sound::new(self.ears.clone())))
    }

    fn save(&self) -> Option<String> {
        Some(self.harvest.save())
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        self.harvest.restore(saved);
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        vec![
            ("crown".into(), self.pt(-0.6, 3.6, 0.35)),
            ("crown-right".into(), self.pt(1.2, 3.0, 0.35)),
            ("net".into(), self.pt(-1.0, 0.0, 0.9)),
            ("net-right".into(), self.pt(1.4, 0.0, 0.9)),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let a = self.pt(-1.2, 3.4, 0.35);
        let b = self.pt(1.0, 3.2, 0.35);
        let mut rub = Vec::new();
        for k in 0..9 {
            rub.push(if k % 2 == 0 { a } else { b });
        }
        let n0 = self.pt(-1.2, 0.0, 0.9);
        let n1 = self.pt(1.4, 0.0, 0.9);
        Some(info::Demo::new(
            "Shake the phone, then tip it. Or rub the tree and drag the net.",
            vec![
                info::Stroke {
                    start: 0.3,
                    seconds: 2.6,
                    path: rub,
                },
                info::Stroke::drag(3.4, 2.4, n0, n1),
            ],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "An olive tree in the groves round Jaén, in Andalusia. Which olives let go first?",
            "The black ones: as an olive ripens, its stalk holds it less. Green ones take a harder shake.",
            "The rules are above. Shake the phone to shake the tree; tip it to roll the olives into the crate. Or rub the tree and drag the net.",
            "Pass the phone: each crate on the cart is one player's tree, its kilos chalked on it. The fullest gets a sprig.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Garbancito de la Mancha",
            maker: "Arturo Moreno",
            place: "Balet y Blay, Barcelona",
            year: 1945,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum()
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&RULES, &self.harvest.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.harvest.on.get_mut(i) {
            *o = on;
        }
    }
}

impl Olives {
    fn moved(&mut self, id: u64, p: [f64; 2], t: f64) {
        let Some(i) = self.fingers.iter().position(|f| f.id == id) else {
            return;
        };
        let f = &mut self.fingers[i];
        let d = ((p[0] - f.last[0]).powi(2) + (p[1] - f.last[1]).powi(2)).sqrt();
        let dt = (t - f.last_t).max(1.0 / 240.0);
        f.moved += d;
        f.last = p;
        f.last_t = t;
        if f.on_net {
            // drag the net down to one side: it tips that way
            let dx = p[0] - f.from[0];
            self.touch_slope = (dx / 110.0 * 0.4).clamp(-0.5, 0.5);
        } else {
            // a rub: the faster, the harder the tree shakes
            self.rub = self.rub.max((d / dt / RUB * 2.5).min(3.2));
        }
        self.harvest.play();
    }
}

fn museum() -> Vec<info::Exhibit> {
    use info::Exhibit;
    vec![
        Exhibit::look(
            "Garbancito de la Mancha",
            "Arturo Moreno and José María Blay, Balet y Blay, Barcelona, 1945",
            "Europe's first cel-animated feature: some 400,000 celluloid sheets from Switzerland, coloured by twenty women, shot in Dufaycolor.",
        )
        .see("Read about it", "https://en.wikipedia.org/wiki/Garbancito_de_la_Mancha"),
        Exhibit::sound(
            "Jacinto Guerrero's score",
            "Garbancito de la Mancha, 1945",
            "The zarzuela composer of Los Gavilanes wrapped the film in Spanish folk tunes. Here a guitar plays the olives as they land.",
        )
        .see(
            "Read about the film's music",
            "https://riunet.upv.es/bitstream/10251/14877/1/1053-2283-1-SM.pdf",
        ),
        Exhibit::real(
            "The vareo",
            "Olivaterm, the University of Jaén's olive dictionary",
            "Beating the branches with a pole so the fruit falls on a net. A ripe olive needs a smaller pull to come off.",
        )
        .see("Read the entry", "https://olivaterm.ujaen.es/en/word/386/vareo"),
        Exhibit::place(
            "The olive groves of Jaén, Andalusia",
            "In the harvest, from late autumn into winter",
            "Hills of olive trees in rows as far as you can see. The harvest ends with a feast, the botifuera.",
        )
        .see(
            "Read about the harvest",
            "https://en.andalucia.org/blog/post/the-olive-harvest-from-the-verdeo-to-the-botifuera/",
        ),
    ]
}

toy_kit::ios_shell!(Olives);
