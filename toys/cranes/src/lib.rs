//! Cranes (a working title): sandhill cranes on their night roost in the Platte River by Rowe Sanctuary,
//! near Gibbon, Nebraska, seen from a blind on the bank in March, from dusk to the dawn lift-off. They stand
//! in the shallow braided channels all night (`roost.rs`), calling and answering, dancing when a neighbour
//! dances, and at dawn go up in waves (`dawn.rs`). The reader is one crane, the nearest, its crown
//! stencilled red and rings running out on the water from its feet: a touch calls at once (its mate joins),
//! a finger held dances, bows and leaps by turns (at dawn it flies), a swipe up leaps. Everyone else with the toy open is one
//! crane too, standing somewhere in the shallows (`world.rs`): their calls run through the roost as anyone's
//! do, and the more who dance before dawn, the bigger the waves.
//!
//! It is drawn as Earl Hurd's cel process of 1914 made Bobby Bumps: the scene that holds still painted
//! once on grey paper in black and white (`paper.rs`), the moving cranes inked and painted on a cel each
//! drawing (`figure.rs`, `body.rs`), the far roost on a held cel, all photographed on orthochromatic film a frame at a
//! time, printed, and the print tinted for its scene, blue for the night, lavender for dusk and the grey
//! before dawn, yellow for the sunrise, spliced together (`camera.wgsl`). The sound is the picture house's
//! photoplayer: its roll piano and its effects (`sound.rs`, `piano.rs`).

pub mod body;
pub mod dawn;
pub mod figure;
pub mod paper;
pub mod people;
pub mod piano;
pub mod place;
pub mod roost;
pub mod sound;
pub mod takeoff;
pub mod view;
pub mod world;

use roost::{Ev, Move, Roost, Scene, Who, CYCLE, DAWN_AT, OUT_AT};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};
use view::View;
use world::{Link, Net};

/// Rowe Sanctuary on the Platte, by Gibbon, Nebraska (lon, lat).
pub const PLACE: (f64, f64) = (-98.888, 40.668);

/// Drawings a second (each photographed for two frames of 24), and the frames.
const DRAWINGS: f64 = 12.0;
const FRAMES: f64 = 24.0;
/// The far roost's held cel is painted again at most this often (s).
const HELD_EVERY: f64 = 1.5;

const CAMERA: &str = include_str!("camera.wgsl");
/// A finger held this long (s) turns the call into a dance.
const HOLD: f64 = 0.3;

/// A finger on the glass: where and when it came down, and what it has done.
struct Finger {
    id: u64,
    from: [f64; 2],
    at: f64,
    swiped: bool,
    holding: bool,
    moved: bool,
}

pub struct Cranes {
    roost: Roost,
    link: Link,
    figures: figure::Figures,
    painter: Painter,
    back: Layer,
    stage: Layer,
    camera: Backdrop,
    view: View,
    size: [u32; 2],
    ppp: f64,
    still: bool,
    /// the background sheet as painted: its scene, and when; the far cranes still there
    back_drawn: Option<(Scene, usize)>,
    back_at: f64,
    drawing: i64,
    drawn: Option<i64>,
    t: f64,
    finger: Option<Finger>,
    sound: sound::Sound,
    scene: Scene,
    splice_at: f64,
    /// the next ring the reader's crane makes on the water by itself (s)
    ring_at: f64,
}

/// How open the iris is at `t` into the night (0 shut, 1 wide).
fn iris(t: f64) -> f64 {
    let s = |x: f64| {
        let x = x.clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    };
    if t < 2.5 {
        s(t / 2.5)
    } else if t > OUT_AT + 0.5 {
        1.0 - s((t - OUT_AT - 0.5) / 2.5)
    } else {
        1.0
    }
}

/// The tint bath for each scene: the colour the print's whites take.
fn tint(s: Scene) -> [f32; 3] {
    match s {
        Scene::Night => [0.46, 0.64, 1.0],
        Scene::Dusk | Scene::Predawn => [0.84, 0.68, 0.96],
        Scene::Dawn => [1.0, 0.87, 0.5],
    }
}

fn hash(n: i64, k: u64) -> f32 {
    let mut x = (n as u64) ^ k.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    x ^= x >> 33;
    x = x.wrapping_mul(0xFF51_AFD7_ED55_8CCD);
    x ^= x >> 33;
    (x >> 40) as f32 / (1u64 << 24) as f32
}

impl Cranes {
    /// The toy on a line of its own (the kit's world line, or a harness's crowd).
    pub fn with_net(ctx: &mut Ctx, net: Box<dyn Net>) -> Cranes {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let back = Layer::new(&ctx.gpu, size);
        let stage = Layer::new(&ctx.gpu, size);
        let camera = Backdrop::textured(&ctx.gpu, "cranes camera", CAMERA, &stage.view);
        let roost = Roost::new(11);
        let scene = roost.scene();
        Cranes {
            roost,
            link: Link::new(net),
            figures: figure::Figures::default(),
            painter: Painter::new(&ctx.gpu),
            back,
            stage,
            camera,
            view: View::new(size, ctx.ppp),
            size,
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
            back_drawn: None,
            back_at: -10.0,
            drawing: 0,
            drawn: None,
            t: 0.0,
            finger: None,
            sound: sound::Sound::default(),
            scene,
            splice_at: -10.0,
            ring_at: 0.3,
        }
    }

    fn me_head(&self) -> [f64; 2] {
        let me = roost::ME_AT;
        self.view.pt(self.view.at(me[0] + 0.25, 1.1, me[1]))
    }

    /// The reader's crane does something, and the world hears of it (if the pace allows).
    fn mine(&mut self, ctx: &mut Ctx, m: Move) {
        let i = self.roost.me_index();
        let here = self.roost.cranes.get(i).is_some_and(|c| c.grounded());
        if !here {
            return;
        }
        let m = if matches!(m, Move::Leap | Move::Bow) && self.roost.t >= DAWN_AT {
            Move::Lift
        } else {
            m
        };
        // a ring on the water at once, and this drawing redrawn now rather than on the next of twelve
        self.ring();
        self.drawn = None;
        ctx.haptic();
        let leaping = self.roost.cranes[i].act == roost::Act::Leap;
        if m == Move::Call && leaping {
            return;
        }
        self.roost.act(i, m);
        self.link.say(m, self.t);
    }

    fn ring(&mut self) {
        let rings = &mut self.figures.rings;
        if rings.len() >= 6 {
            rings.remove(0);
        }
        rings.push(0.0);
        self.ring_at = self.t + 3.2;
    }

    /// What the roost did, for the ear.
    fn listen(&mut self) {
        let n = self.roost.events.len();
        for k in 0..n {
            let e = self.roost.events[k];
            let near = |x: f32, z: f32, who: Who| -> (f32, f32, f32) {
                let d = (x * x + z * z).sqrt();
                let mine = who == Who::Me;
                // a person's crane far off is heard as a quieter, duller part of the roost than the reader's
                let other = matches!(who, Who::Other(_));
                let gain = if mine {
                    0.8
                } else {
                    (3.2 / (d + 1.5)).min(0.7) * if other { 0.5 } else { 1.0 }
                };
                let pan = if mine {
                    -0.15
                } else {
                    (x / z.max(1.0) / 0.34).clamp(-1.0, 1.0) * 0.8
                };
                let near = (4.0 / d.max(0.5)).min(1.0) * if other { 0.35 } else { 1.0 };
                (gain, pan, near)
            };
            let hit = match e {
                Ev::Call { x, z, female, who } => {
                    let (gain, pan, n) = near(x, z, who);
                    (gain > 0.05).then_some(sound::Hit::Call {
                        pan,
                        gain,
                        hen: female,
                        near: n,
                    })
                }
                Ev::Wings { x, z, who } => {
                    let (gain, pan, n) = near(x, z, who);
                    (gain > 0.08).then_some(sound::Hit::Wings {
                        pan,
                        gain,
                        dull: n < 0.5,
                    })
                }
                Ev::Flush { x, z } => {
                    let (gain, pan, _) = near(x, z, Who::Wild);
                    (gain > 0.08).then_some(sound::Hit::Wings {
                        pan,
                        gain,
                        dull: true,
                    })
                }
                Ev::Stick { x, z } => {
                    let (gain, pan, _) = near(x, z, Who::Wild);
                    Some(sound::Hit::Stick { pan, gain })
                }
                Ev::Splash { x, z, who } => {
                    // (a person's crane coming in lands without a splash: a crowd arriving is no storm)
                    let (gain, pan, _) = near(x, z, who);
                    (gain > 0.1 && !matches!(who, Who::Other(_)))
                        .then_some(sound::Hit::Splash { pan, gain })
                }
                Ev::Wave { n, .. } => Some(sound::Hit::Wave {
                    size: (n as f32 / 250.0).min(1.0),
                }),
            };
            if let Some(h) = hit {
                self.sound.hit(h);
            }
        }
        self.roost.events.clear();
        let ears = &self.sound.ears;
        let far_here = self.roost.far.iter().filter(|f| f.here).count() as f32 / roost::FAR as f32;
        let hour = match self.roost.scene() {
            Scene::Dusk => 1.0,
            Scene::Night => {
                let deep = roost::deep(self.roost.t);
                1.0 - 0.6 * deep
            }
            Scene::Predawn => 0.9,
            Scene::Dawn => 1.0,
        };
        ears.din.set(far_here * hour);
        ears.scene.set(self.roost.scene() as u8 as f32);
        ears.stir.set(self.roost.excite);
        ears.open.set(iris(self.roost.t) as f32);
        let air = self.roost.fliers.iter().filter(|f| !f.landing).count() as f32 / 120.0;
        ears.air.set(air.min(1.0));
    }

    /// The background sheet with the far roost on it: painted for a new scene, a new size, or when the
    /// far roost has changed (at most every `HELD_EVERY`).
    fn paint_back(&mut self, ctx: &mut Ctx) {
        let scene = self.roost.scene();
        let far = self.roost.far.iter().filter(|f| f.here).count();
        let due = match self.back_drawn {
            None => true,
            Some((s, n)) => s != scene || (n != far && self.t - self.back_at >= HELD_EVERY),
        };
        if !due {
            return;
        }
        paper::paint(&mut self.painter, &self.view, scene, 1);
        figure::far(&mut self.painter, &self.view, &self.roost.far);
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        let c = paper::PAPER;
        self.painter.render(
            &ctx.gpu,
            &mut enc,
            &self.back.view,
            self.size,
            Some([c[0] as f64, c[1] as f64, c[2] as f64, 1.0]),
        );
        ctx.gpu.queue.submit([enc.finish()]);
        self.back_drawn = Some((scene, far));
        self.back_at = self.t;
    }

    /// One drawing: the background laid on the stand and this drawing's cel over it.
    fn draw_stage(&mut self, ctx: &mut Ctx) {
        self.paint_back(ctx);
        let t = self.roost.t as f32;
        let dry = !self.roost.on[roost::WATER];
        // everything on the cel, far to near
        let mut items: Vec<(f32, u8, usize)> = Vec::with_capacity(self.roost.cranes.len() + 64);
        for (i, c) in self.roost.cranes.iter().enumerate() {
            if c.here() {
                items.push((c.z, 0, i));
            }
        }
        for (i, f) in self.roost.fliers.iter().enumerate() {
            items.push((f.p[2], 1, i));
        }
        if let Some(k) = &self.roost.coyote {
            items.push((k.z, 2, 0));
        }
        items.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (_, kind, i) in items {
            match kind {
                0 => {
                    let c = &self.roost.cranes[i];
                    let on_sand = dry && c.z > roost::BAR[0] && c.z < roost::BAR[1];
                    self.figures
                        .crane(&mut self.painter, &self.view, c, t, on_sand);
                }
                1 => self
                    .figures
                    .flier(&mut self.painter, &self.view, &self.roost.fliers[i]),
                _ => {
                    if let Some(k) = &self.roost.coyote {
                        self.figures.coyote(&mut self.painter, &self.view, k);
                    }
                }
            }
        }
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.stage.clear(&mut enc);
        self.back.composite(&mut enc, &self.stage.view);
        self.painter
            .render(&ctx.gpu, &mut enc, &self.stage.view, self.size, None);
        ctx.gpu.queue.submit([enc.finish()]);
    }
}

impl Toy for Cranes {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        // (the kit's world line: alone, as `world::Alone` is, until the line opens)
        Ok(Cranes::with_net(
            ctx,
            Box::new(toy_kit::together::Mailbox::new()),
        ))
    }

    // (its camera's pipeline is made on a thread of its own: toy_kit::backdrop)
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.camera.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.view = View::new(self.size, ctx.ppp);
        self.back = Layer::new(&ctx.gpu, self.size);
        self.stage = Layer::new(&ctx.gpu, self.size);
        self.camera = Backdrop::textured(&ctx.gpu, "cranes camera", CAMERA, &self.stage.view);
        self.back_drawn = None;
        self.drawn = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        match e.phase {
            Phase::Down => {
                if self.finger.is_none() {
                    self.finger = Some(Finger {
                        id: e.id,
                        from: [e.x, e.y],
                        at: e.t,
                        swiped: false,
                        holding: false,
                        moved: false,
                    });
                    // a touch calls at once; held, the call turns into a dance
                    self.mine(ctx, Move::Call);
                }
            }
            Phase::Move => {
                let Some(f) = self.finger.as_mut().filter(|f| f.id == e.id) else {
                    return;
                };
                let (dx, dy) = (e.x - f.from[0], e.y - f.from[1]);
                if dx.hypot(dy) > 12.0 {
                    f.moved = true;
                }
                if !f.swiped && dy < -36.0 && dy.abs() > dx.abs() {
                    f.swiped = true;
                    self.mine(ctx, Move::Leap);
                }
            }
            Phase::Up | Phase::Cancel => {
                let Some(f) = self.finger.take() else { return };
                if f.id != e.id {
                    self.finger = Some(f);
                    return;
                }
                if f.holding {
                    self.roost.held = false;
                }
            }
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        // a finger held still: the reader's crane bows, and keeps bowing while it is held
        let hold = self
            .finger
            .as_ref()
            .is_some_and(|f| !f.swiped && !f.moved && !f.holding && t - f.at > HOLD);
        if hold {
            if let Some(f) = self.finger.as_mut() {
                f.holding = true;
            }
            self.roost.held = true;
            self.mine(ctx, Move::Bow);
        }
        for a in &mut self.figures.rings {
            *a += dt as f32;
        }
        self.figures.rings.retain(|&a| a < figure::RING_LIFE);
        if t >= self.ring_at && self.roost.me().is_some_and(|c| c.grounded()) {
            self.ring();
        }
        self.link.sync(&mut ctx.together);
        world::run(&mut self.roost, &mut self.link, t);
        self.roost.step(dt as f32);
        let s = self.roost.scene();
        if s != self.scene {
            self.scene = s;
            self.splice_at = t;
        }
        self.listen();
        let rate = if self.still { DRAWINGS / 2.0 } else { DRAWINGS };
        self.drawing = (t * rate).floor() as i64;
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if self.drawn != Some(self.drawing) {
            self.draw_stage(ctx);
            self.drawn = Some(self.drawing);
        }
        let e = (self.t * FRAMES).floor();
        let k = if self.still { 0.0 } else { 1.0 };
        let px = self.ppp as f32;
        let reg = [
            (hash(self.drawing, 1) - 0.5) * 1.4 * px,
            (hash(self.drawing, 2) - 0.5) * 1.1 * px,
        ];
        let flicker = 1.0 + 0.05 * (hash(e as i64, 3) - 0.5) * 2.0 * k;
        let tn = tint(self.roost.scene());
        let splice = if (self.t - self.splice_at) * FRAMES < 1.0 && k > 0.0 {
            1.0
        } else {
            0.0
        };
        let open = iris(self.roost.t) as f32;
        let params = BackdropParams {
            time: (e % 100_000.0) as f32,
            scale: (open * 1.08).max(0.0001),
            center: [tn[0], tn[1]],
            p: [
                tn[2],
                flicker,
                self.drawing.rem_euclid(997) as f32,
                px,
                1.0 - k,
                splice,
                reg[0],
                reg[1],
            ],
        };
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.camera
            .render(&ctx.gpu, &mut enc, target, [ctx.width, ctx.height], &params);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        Some(format!(
            "{} {} {}",
            self.roost.t, self.roost.night, self.roost.excite
        ))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let v: Vec<&str> = saved.split_whitespace().collect();
        if v.len() != 3 {
            return;
        }
        let t = v[0].parse::<f64>().ok().filter(|t| t.is_finite());
        let n = v[1].parse::<u32>().ok();
        let e = v[2].parse::<f32>().ok().filter(|e| e.is_finite());
        if let (Some(t), Some(n), Some(e)) = (t, n, e) {
            if (0.0..CYCLE).contains(&t) {
                self.roost.night = n;
                self.roost.settle_for(t);
                self.roost.excite = e.clamp(0.0, 1.0);
            }
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let w = self.view.pt([self.view.w * 0.62, self.view.h * 0.6]);
        vec![
            ("crane".to_string(), self.me_head()),
            ("water".to_string(), w),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let at = self.me_head();
        let body = [at[0] - 20.0, at[1] + 90.0];
        Some(info::Demo::new(
            "Cranes roosting in the Platte. Tap to call; hold to dance.",
            vec![
                info::Stroke::tap(0.4, at),
                info::Stroke::tap(1.9, at),
                info::Stroke::hold(3.4, 2.6, body),
            ],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Each March half a million sandhill cranes spend the night standing in the Platte's shallows, out of a coyote's reach.",
            "A call is answered by its mate, then its neighbours. Dancing catches. At dawn they go up in waves.",
            "The rules are above.",
            // (only a build with the world open says others are in the roost too)
            if toy_kit::together::WORLD {
                "Yours is the nearest. Tap to call; hold to dance, or at dawn to fly. A crane with a ring round its feet is someone else with this open; theirs and yours answer each other's calls."
            } else {
                "Yours is the nearest. Tap to call; hold to dance, or at dawn to fly."
            },
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "Bobby Bumps",
            maker: "Earl Hurd",
            place: "Bray Studios, New York",
            year: 1916,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum()
    }

    fn together(&self) -> Option<toy_kit::together::Together> {
        Some(toy_kit::together::Together::world(
            "cranes",
            world::MOST as u8,
        ))
    }

    fn stranger(&self, _seat: u8, keeper: bool, roll: u64) -> Option<String> {
        world::stranger(&self.roost, self.t, keeper, roll)
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&roost::RULES, &self.roost.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.roost.on.get_mut(i) {
            *o = on;
            if i == roost::WATER {
                self.roost.walk_all();
            }
        }
    }
}

toy_kit::ios_shell!(Cranes);

/// The museum card (Terra's card reads it before the toy opens).
pub fn museum() -> Vec<info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "Bobby Bumps Starts a Lodge",
            "Earl Hurd, Bray Studios, New York, 1916",
            "Made with Hurd's own cel process: the still scene painted once on grey paper, the moving figures on celluloid over it.",
        )
        .see("Read Hurd's patent", "https://patents.google.com/patent/US1143542A/en")
        .at(-74.00, 40.71),
        Exhibit::sound(
            "The photoplayer",
            "American Photo Player Company and others, 1910–28",
            "A piano and pipes played from rolls, and cords the operator pulled for the picture's sounds: a bird's chirp, the wind, a drum roll.",
        )
        .see("Read about it", "https://en.wikipedia.org/wiki/American_Fotoplayer")
        .at(-122.27, 37.87),
        Exhibit::real(
            "Assessing Sandhill Crane Roosting Habitat along the Platte River",
            "P. J. Kinzel, J. M. Nelson and R. S. Parker, USGS, 2005",
            "Flown over at night with a thermal camera: the cranes stand in water under 40 cm deep, from an hour after sunset until before sunrise.",
        )
        .see(
            "Read the fact sheet",
            "https://pubs.usgs.gov/fs/2005/3029/pdf/fs2005-3029.pdf",
        )
        .here(),
        Exhibit::place(
            "Rowe Sanctuary, Gibbon, Nebraska",
            "Audubon, on the Platte River",
            "In crane season, mid-February to early April, its blinds stand by the old roosts. Go at dusk or dawn.",
        )
        .see("Plan a visit", "https://www.audubon.org/rowe"),
    ]
}
