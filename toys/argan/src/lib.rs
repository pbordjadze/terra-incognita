//! Argan (a working title): goats in an argan tree in the woodland near Essaouira, Morocco. By late summer
//! and autumn the ground is bare, and the goats climb: a leap onto the trunk, then branch to branch, out
//! to the fruit (`herd.rs`). Full, they come down, lie and
//! chew the cud, spitting out the stones, and some of the stones come up as seedlings. A finger taps a
//! branch and its fruit ripens; the nearest goats come. A drag across the tree shakes it.
//!
//! It is played as Henri Rivière played his shadow plays at the Chat Noir in Paris (1886–97): figures cut
//! from zinc, articulated with pins, slid on runners in a wooden frame at three distances behind a screen
//! lit by a flame, the nearest throwing a black shadow and the farther ones grey, before hand-painted glass
//! skies changed as the play went on (`zinc.rs`, `figure.rs`, `scene.rs`, `screen.wgsl`). Its sound is
//! the cabaret's: a piano and a voice from behind the screen (`sound.rs`, `music.rs`).

pub mod fall;
pub mod figure;
pub mod herd;
pub mod music;
pub mod plan;
pub mod rng;
pub mod scene;
pub mod sound;
pub mod tree;
pub mod zinc;

use figure::{Figure, View};
use herd::{Herd, RULES};
use scene::{Crown, FEATHER};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};
use tree::Tree;
use zinc::{Plane, Zinc};

/// Where it is: the argan woodland inland of Essaouira (lon, lat).
pub const PLACE: (f64, f64) = (-9.62, 31.47);

/// A day of the painted skies (s): afternoon, sunset, night, dawn.
const DAY: f64 = 120.0;
/// It opens in the afternoon.
const DAY0: f64 = 0.1;

struct Finger {
    id: u64,
    from: [f64; 2],
    last: [f64; 2],
    at: f64,
    moved: bool,
    shook: f64,
    /// where the finger has been on average (m): a drag to and fro swings the crown either side of it
    mean: f64,
}

pub struct Argan {
    tree: Tree,
    crown: Crown,
    herd: Herd,
    music: music::Music,
    sound: sound::Sound,
    zinc: Zinc,
    plates: Layer,
    screen: Backdrop,
    finger: Option<Finger>,
    t: f64,
    size: [u32; 2],
    ppp: f64,
    still: bool,
    /// the day's clock, apart from the toy's (a restore sets it)
    day: f64,
    /// the goats in the order they are drawn
    order: Vec<usize>,
}

const SCREEN: &str = include_str!("screen.wgsl");

impl Argan {
    fn view(&self) -> View {
        let (w, h) = (self.size[0] as f64, self.size[1] as f64);
        let s = (w / 4.8).min(h / 10.0);
        View {
            s,
            o: [w * 0.5, h * figure::GROUND_AT],
        }
    }

    fn world_of(&self, e: &PointerEvent) -> [f64; 2] {
        self.view().world([e.x * self.ppp, e.y * self.ppp])
    }

    fn pt(&self, w: [f64; 2]) -> [f64; 2] {
        let q = self.view().px(w);
        [q[0] as f64 / self.ppp, q[1] as f64 / self.ppp]
    }

    fn day_now(&self) -> f64 {
        (self.day / DAY + DAY0).fract()
    }

    /// A twig's end the demo and plans tap: the visible tip nearest the crown's right-hand middle.
    fn tip(&self, toward: [f64; 2]) -> [f64; 2] {
        self.tree
            .nodes
            .iter()
            .enumerate()
            .filter(|(_, n)| n.tip && n.rest[0].abs() < 2.4)
            .map(|(i, _)| self.tree.at(i))
            .min_by(|a, b| herd::dist(*a, toward).total_cmp(&herd::dist(*b, toward)))
            .unwrap_or([1.5, 4.0])
    }

    fn tap(&mut self, ctx: &mut Ctx, w: [f64; 2]) {
        if let Some(i) = self.herd.goat_at(w) {
            self.herd.bleat(i);
        } else if w[1] > 0.8 {
            self.herd.ripen(&self.tree, w);
        }
        ctx.haptic();
    }
}

impl Toy for Argan {
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.screen.ready()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let plates = Layer::new(&ctx.gpu, size);
        let screen = Backdrop::textured(&ctx.gpu, "argan screen", SCREEN, &plates.view);
        let tree = Tree::new(5);
        let crown = Crown::new(&tree);
        let mut herd = Herd::new(&tree);
        // a few seconds in: the goats already about their climbing
        let mut tr = tree;
        for _ in 0..120 {
            tr.run(0.025);
            herd.run(&tr, 0.025);
        }
        herd.events.clear();
        Ok(Argan {
            tree: tr,
            crown,
            herd,
            music: music::Music::default(),
            sound: sound::Sound::default(),
            zinc: Zinc::new(&ctx.gpu),
            plates,
            screen,
            finger: None,
            t: 0.0,
            size,
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
            day: 0.0,
            order: Vec::with_capacity(8),
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.plates = Layer::new(&ctx.gpu, self.size);
        self.screen = Backdrop::textured(&ctx.gpu, "argan screen", SCREEN, &self.plates.view);
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let w = self.world_of(&e);
        match e.phase {
            Phase::Down => {
                if self.finger.is_none() {
                    self.finger = Some(Finger {
                        id: e.id,
                        from: w,
                        last: w,
                        at: e.t,
                        moved: false,
                        shook: -1.0,
                        mean: w[0],
                    });
                }
            }
            Phase::Move => {
                let scale = self.view().s / self.ppp;
                let Some(f) = self.finger.as_mut().filter(|f| f.id == e.id) else {
                    return;
                };
                let d = herd::dist(w, f.from);
                if !f.moved && d * scale > 14.0 {
                    f.moved = true;
                }
                if f.moved && f.from[1] > 0.8 {
                    // the crown goes with the finger, as a branch held and pulled to and fro
                    f.mean += (w[0] - f.mean) * 0.08;
                    self.tree.hold(Some((w[0], w[0] - f.mean)));
                }
                if f.moved && e.t - f.shook > 0.12 {
                    // a drag across the tree works it to and fro
                    let dt = (e.t - f.shook).clamp(0.05, 0.5);
                    let v = ((w[0] - f.last[0]) / dt).clamp(-8.0, 8.0);
                    f.last = w;
                    f.shook = e.t;
                    if w[1] > 0.8 && v.abs() > 0.3 {
                        let hard = (v.abs() / 3.0).min(2.0);
                        self.tree.shake(w[0], v * 0.6);
                        self.herd.shaken(&self.tree, hard * 0.5);
                        let day = self.day_now();
                        self.music.shake(&self.sound, self.t, day, hard);
                        ctx.haptic();
                    }
                }
            }
            Phase::Up | Phase::Cancel => {
                let Some(f) = self.finger.take() else { return };
                if f.id != e.id {
                    self.finger = Some(f);
                    return;
                }
                // let go, the crown springs back and rings
                self.tree.hold(None);
                if !f.moved && e.phase == Phase::Up && e.t - f.at < 0.8 {
                    self.tap(ctx, w);
                }
            }
        }
    }

    fn update(&mut self, _ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        let dt = dt.clamp(0.0, 0.1);
        self.day += dt;
        // the goats' weight on the branches they stand on
        self.tree.load.iter_mut().for_each(|l| *l = 0.0);
        for g in &self.herd.goats {
            if let (herd::At::Node(n), false) = (g.at, matches!(g.act, herd::Act::Hop { .. })) {
                if let Some(l) = self.tree.load.get_mut(n) {
                    *l += g.size;
                }
            }
        }
        self.tree.run(dt);
        self.herd.run(&self.tree, dt);
        let day = self.day_now();
        self.music.play(&self.sound, &self.herd.events, t, day);
        self.herd.events.clear();
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let v = self.view();
        let ppp = self.ppp as f32;
        self.crown
            .draw_back(&mut self.zinc, &v, &self.tree, &self.herd, self.t, ppp);
        self.crown
            .draw_fruit(&mut self.zinc, &v, &self.tree, &self.herd, ppp);
        // nearer goats (lower on the ground) in front of farther ones
        self.order.clear();
        self.order.extend(0..self.herd.goats.len());
        let goats = &self.herd.goats;
        self.order.sort_by(|&a, &b| {
            let key = |g: &herd::Goat| {
                if g.at == herd::At::Ground {
                    -g.pos[1]
                } else {
                    -9.0
                }
            };
            key(&goats[a]).total_cmp(&key(&goats[b]))
        });
        for &i in &self.order {
            let fig = Figure {
                g: &self.herd.goats[i],
                tree: &self.tree,
                // the herd's own clock, which its leaps and spits are timed by
                t: self.herd.t,
            };
            fig.draw(&mut self.zinc, &v, Plane::Near, FEATHER[0] * ppp);
        }
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.zinc
            .render(&ctx.gpu, &mut enc, &self.plates.view, self.plates.size);
        // the flame: a slow waver and a quick flutter
        let k = if self.still { 0.0 } else { 1.0 };
        let t = self.t;
        let flick = 1.0
            + k * (0.025 * (t * 1.7).sin()
                + 0.015 * (t * 6.3 + 1.0).sin()
                + 0.01 * (t * 13.1).sin());
        let horizon = v.o[1] - 0.95 * v.s;
        let params = BackdropParams {
            time: t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                self.day_now() as f32,
                flick as f32,
                ppp,
                if self.still { 1.0 } else { 0.0 },
                horizon as f32,
                (t % 1000.0) as f32,
                v.o[1] as f32,
                self.herd.grass as f32,
            ],
        };
        self.screen
            .render(&ctx.gpu, &mut enc, target, [ctx.width, ctx.height], &params);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        Some(format!("{}", self.day))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        if let Some(d) = saved
            .split_whitespace()
            .next()
            .and_then(|s| s.parse::<f64>().ok())
        {
            if d.is_finite() {
                self.day = d.rem_euclid(DAY);
            }
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let mut out = vec![
            ("tree".to_string(), self.pt(self.tip([1.6, 4.2]))),
            ("tree-left".to_string(), self.pt(self.tip([-1.6, 4.4]))),
            ("crown-left".to_string(), self.pt([-1.6, 3.6])),
            ("crown-right".to_string(), self.pt([1.6, 3.6])),
        ];
        if let Some(g) = self.herd.goats.first() {
            out.push((
                "goat".to_string(),
                self.pt([g.pos[0], g.pos[1] + 0.5 * g.size]),
            ));
        }
        out
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let a = self.pt(self.tip([1.6, 4.2]));
        let b = self.pt(self.tip([-1.6, 4.4]));
        Some(info::Demo::new(
            "Tap a branch: its fruit ripens, and the goats climb.",
            vec![info::Stroke::tap(0.5, a), info::Stroke::tap(2.6, b)],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Near Essaouira, in Morocco, goats climb the argan trees. Why up there?",
            "By autumn the ground is bare. The leaves and the fruit are up in the tree.",
            "Lying down later to chew the cud, they spit out the stones, and some become trees. The rules are above.",
            "Tap a branch to ripen its fruit. Drag across the tree to shake it.",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "La Marche à l'étoile",
            maker: "Henri Rivière",
            place: "Paris",
            year: 1890,
        })
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        museum()
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&RULES, &self.herd.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.herd.on.get_mut(i) {
            *o = on;
        }
    }
}

toy_kit::ios_shell!(Argan);

/// The museum card's labels (`Toy::museum`), for Terra's wings too.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "La Marche à l'étoile",
            "Henri Rivière, the Chat Noir, Paris, 1890",
            "Zinc figures on runners at three distances behind a lit screen: the nearest black, the farther ones grey.",
        ).at(2.34, 48.88)
        .see(
            "Read about Rivière's shadow theatre",
            "https://en.wikipedia.org/wiki/Henri_Rivi%C3%A8re_(painter)",
        ),
        Exhibit::sound(
            "The Chat Noir's piano",
            "Erik Satie, its pianist, Paris, 1887–90",
            "A cabaret played live, never recorded. Here an upright piano, played by the goats, and a voice from behind the screen.",
        ).at(2.34, 48.88)
        .see("Read about the Chat Noir", "https://barbican.org.uk/s/intothenight-paris"),
        Exhibit::real(
            "Tree-climbing goats disperse seeds during rumination",
            "Delibes, Castañeda and Fedriani, Doñana, 2017",
            "They watched goats in argan trees, then watched them chew the cud: out came the stones, most still able to grow.",
        ).here()
        .see(
            "Read about the study",
            "https://esa.org/esablog/2017/05/24/tree-climbing-goats-disperse-seeds-by-spitting/",
        ),
        Exhibit::place(
            "The Arganeraie, south-west Morocco",
            "A UNESCO biosphere reserve since 1998",
            "On the road from Marrakech, some goats are put up trees for tourists' tips. The ones that climb by themselves do it for the fruit.",
        )
        .see("Read about the reserve", "https://www.unesco.org/en/mab/arganeraie"),
    ]
}
