//! The Sardine Run (a working title): off Port St Johns on South Africa's Wild Coast, in the southern winter,
//! common dolphins drive a shoal of sardines up against the surface into a bait ball, Cape gannets fold and
//! plunge into it from the sky, and a bronze whaler comes up from below. Seen from the side through the water,
//! as Lotte Reiniger made *The Adventures of Prince Achmed* (1926): black card figures with hinged limbs on a
//! backlit glass table, paper and tissue laid under them for the sea, photographed a frame at a time, the
//! print tinted and toned (`table.rs`).
//!
//! The ball is the shoal's own: every sardine follows Couzin's three zones (`shoal.rs`) and flees what hunts
//! it; the dolphins hold it up from below and beside (`hunters.rs`). Draw down from the sky and you are a gannet,
//! diving where you drew; hold a finger in the water and you are one more dolphin; shake and the shark comes up.

pub mod figures;
pub mod hunters;
pub mod pose;
pub mod shoal;
pub mod sound;
pub mod table;

use figures::{Laying, Pieces, View};
use hunters::Hunters;
use shoal::{Shoal, Threat};
use toy_kit::gpu::textures::{decode, Texture};
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Haptic, Phase, PointerEvent, Toy};

/// Where it is (lon, lat): off Port St Johns, on the Wild Coast.
pub const PLACE: (f64, f64) = (29.55, -31.63);
/// The camera: frames a second (as Reiniger shot), the sea's width across a phone (m), where the surface sits.
const FPS: f64 = 24.0;
const WIDTH_M: f32 = 13.5;
const SURFACE_AT: f32 = 0.32;
/// How many sardines in the ball, and in the far shoal under the tissue.
pub const FISH: usize = 640;
const FAR: usize = 110;
/// How long the sea runs before the first frame (s), and frames a slice of that.
const RUN_AHEAD: u32 = 30 * FPS as u32;
/// The shoal's seed: the run-ahead of this one ends with the ball milling (examples/sim.rs tries others).
pub const SEED: u64 = 8;
const SLICE: u32 = 4;
/// The quiet end of the run-ahead (frames): no dive or charge in it.
const CALM: u32 = 8 * FPS as u32;
/// How far a finger draws down in the sky (m) before its gannet goes into the dive.
const STROKE: f32 = 0.7;

/// How deep a finger in the water is, for the sound: 0 at the surface .. 1 at the reef (14 m down).
fn depth(w: [f32; 2]) -> f32 {
    (-w[1] / 14.0).clamp(0.0, 1.0)
}

const RULES: [&str; 3] = ["Keep close", "Dolphins drive together", "Gannets dive"];

/// The print: the tint's dye (a pale amber base) and the blue toner's strength in each channel.
const TINT: [f32; 4] = [1.0, 0.86, 0.62, 1.0];
const TONE: [f32; 4] = [2.1, 1.25, 0.75, 0.0];

/// A finger on the glass: in the sky (a gannet held), or in the water (a dolphin), and where it went down.
#[derive(Clone, Copy)]
enum Finger {
    Sky { start: [f32; 2], last: [f32; 2] },
    Water,
}

/// The one finger the toy follows (a touch's id, and what it holds); others are let be.
#[derive(Clone, Copy)]
struct Touch {
    id: u64,
    holds: Finger,
}

pub struct Sardines {
    pieces: Pieces,
    table: table::Table,
    shoal: Shoal,
    hunters: Hunters,
    far: pose::Far,
    ears: std::sync::Arc<sound::Ears>,
    threats: Vec<Threat>,
    ball: ([f32; 2], f32),
    /// the camera's x (m), following the ball as the backgrounds were slid under the camera
    pan: f32,
    finger: Option<Touch>,
    on: [bool; 3],
    /// frames made so far, and whether the latest has been photographed
    frames: u64,
    exposed: bool,
    warmed: u32,
    /// the world's own time (s): a frame each 24th of a second of the shell's
    clock: f64,
    t: f64,
    size: [u32; 2],
    ppp: f64,
    reduce_motion: bool,
    rng: u64,
}

impl Sardines {
    fn view(&self) -> View {
        let (w, h) = (self.size[0] as f32, self.size[1] as f32);
        let scale = (w / WIDTH_M).min(h / (WIDTH_M * 2.0));
        View {
            origin: [w * 0.5 - self.pan * scale, h * SURFACE_AT],
            scale,
        }
    }

    /// Half the picture's width (m).
    fn half_width(&self) -> f32 {
        self.size[0] as f32 * 0.5 / self.view().scale
    }

    /// The finger's place in the world (m), from points.
    fn world(&self, e: &PointerEvent) -> [f32; 2] {
        self.view()
            .world([(e.x * self.ppp) as f32, (e.y * self.ppp) as f32])
    }

    /// One frame of the world: everything moves on by a 24th of a second, as the figures were moved between
    /// exposures.
    fn frame(&mut self) {
        let dt = (1.0 / FPS) as f32;
        self.hunters.threats(&mut self.threats, self.ball.0);
        // the dolphins' ring holds a shoal, not fish that no longer keep together
        self.shoal.pen = self.hunters.pen().filter(|_| self.shoal.keep_close);
        self.shoal.step(dt, &self.threats, self.ball.0);
        if self.frames.is_multiple_of(3) {
            self.ball = self.shoal.ball(Some(self.ball.0));
        }
        self.hunters.step(dt, &mut self.shoal, self.ball);
        // the camera follows the ball the dolphins hold, or, with nothing holding it, the shoal as a whole
        let edge = shoal::W - WIDTH_M * 0.5;
        let at = match self.shoal.pen {
            Some(_) => self.ball.0[0],
            None => self.shoal.middle().map_or(self.ball.0[0], |m| m[0]),
        };
        let want = at.clamp(-edge, edge);
        self.pan += (want - self.pan) * (1.0 - (-dt / 2.0).exp());
        self.shoal.frame = [self.pan, self.half_width()];
        self.frames += 1;
        self.exposed = false;
    }

    fn uniform(&self) -> table::Uniform {
        let v = self.view();
        let mut u = table::Uniform {
            screen: [
                self.size[0] as f32,
                self.size[1] as f32,
                self.ppp as f32,
                // (six hours round: the paper's motions have no common period, so they jump once in that)
                (self.frames as f64 / FPS % 21600.0) as f32,
            ],
            view: [
                v.origin[0],
                v.origin[1],
                v.scale,
                (self.frames % 4096) as f32,
            ],
            tint: TINT,
            tone: TONE,
            ..Default::default()
        };
        // the lamp's flicker from exposure to exposure, and the sand drifting
        let f = ((self.frames as f32 * 12.9898).sin() * 43758.545).fract();
        let flicker = if self.reduce_motion {
            1.0
        } else {
            0.985 + 0.03 * f
        };
        u.look = [flicker, self.frames as f32 / FPS as f32 * 0.6, 0.0, 0.0];
        table::pieces_into(&mut u, &self.pieces);
        u
    }

    fn lay(&self) -> Vec<figures::Laid> {
        let v = self.view();
        let mut l = Laying {
            pieces: &self.pieces,
            out: Vec::with_capacity(FISH * 2 + FAR * 2 + 200),
        };
        let t = (self.frames as f64 / FPS) as f32;
        self.far.lay(&mut l, &v, t);
        pose::shark(&mut l, &v, &self.hunters);
        pose::sardines(&mut l, &v, &self.shoal);
        pose::dolphins(&mut l, &v, &self.hunters);
        pose::gannets(&mut l, &v, &self.hunters);
        pose::bits(&mut l, &v, &self.hunters);
        l.out
    }

    fn after_frame(&mut self, ctx: &mut Ctx) {
        for (s, yours) in std::mem::take(&mut self.hunters.splashes) {
            // how hard it went in (m/s): a fall from 30 m is about 24
            self.ears.hits.add(1.0);
            self.ears.hard.set((s / 25.0).clamp(0.0, 1.0));
            if yours {
                self.ears.mine.add(1.0);
                ctx.feel(Haptic::Firm);
            }
        }
        if std::mem::take(&mut self.hunters.charged) > 0 {
            self.ears.charges.add(1.0);
        }
        if shoal::rand(&mut self.rng) < 0.005 {
            self.ears.whistles.add(1.0);
        }
    }
}

impl Toy for Sardines {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let pieces = Pieces::load(&ctx.assets.read("sardines-figures.json")?)?;
        let px = decode(&ctx.assets.read("sardines-figures.png")?, 1)?;
        let sheet = Texture::flat(&ctx.gpu, "sardines figures", &px);
        let table = table::Table::new(&ctx.gpu, &sheet.view);
        let at = [0.0, shoal::HELD];
        Ok(Sardines {
            pieces,
            table,
            shoal: Shoal::new(FISH, at, SEED),
            hunters: Hunters::new(at, 0xD01F_1105),
            far: pose::Far::new(FAR, 0xFA4),
            ears: std::sync::Arc::new(sound::Ears::new()),
            threats: Vec::new(),
            ball: (at, 3.0),
            pan: 0.0,
            finger: None,
            on: [true; 3],
            frames: 0,
            exposed: false,
            warmed: 0,
            clock: 0.0,
            t: 0.0,
            size: [ctx.width, ctx.height],
            ppp: ctx.ppp,
            reduce_motion: ctx.reduce_motion,
            rng: 0x77,
        })
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        // the sea runs ahead, so the ball is already turning and the dolphins at work on the first frame
        let n = SLICE.min(RUN_AHEAD - self.warmed);
        for k in 0..n {
            // the last seconds before the reader comes are quiet, so the ball has closed and is turning when
            // they arrive; the first gannet comes soon after
            if self.warmed + k + CALM > RUN_AHEAD {
                self.hunters.next_dive = self.hunters.next_dive.max(2.5);
                self.hunters.next_charge = self.hunters.next_charge.max(8.0);
            }
            self.frame();
            self.hunters.splashes.clear();
            self.hunters.charged = 0;
        }
        self.warmed += n;
        self.warmed >= RUN_AHEAD
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width, ctx.height];
        self.ppp = ctx.ppp;
        self.exposed = false;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.reduce_motion = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let w = self.world(&e);
        if e.phase == Phase::Down {
            if self.finger.is_some() {
                return;
            }
            let holds = if w[1] > 0.3 {
                self.hunters.hold_gannet(Some(w), [0.0, -1.0]);
                self.ears.sky_x.set((w[0] - self.pan) / self.half_width());
                self.ears.sky.add(1.0);
                Finger::Sky { start: w, last: w }
            } else {
                self.hunters.finger_dolphin(Some(w));
                self.ears.water.set(depth(w));
                Finger::Water
            };
            self.finger = Some(Touch { id: e.id, holds });
            ctx.haptic();
            return;
        }
        let Some(touch) = self.finger.filter(|t| t.id == e.id) else {
            return;
        };
        match (e.phase, touch.holds) {
            (Phase::Move, Finger::Sky { start, .. }) => {
                // the gannet follows the finger about the sky, at the stroke's highest point; drawn down,
                // it folds and dives from there, along the stroke, and the finger is free to follow it
                let top = if w[1] > start[1] { w } else { start };
                if top[1] - w[1] > STROKE || w[1] <= 0.3 {
                    let d = [w[0] - top[0], w[1] - top[1]];
                    self.hunters.hold_gannet(None, d);
                    self.finger = None;
                } else {
                    self.hunters.hold_gannet(Some([w[0], top[1]]), [0.0, -1.0]);
                    let holds = Finger::Sky {
                        start: top,
                        last: w,
                    };
                    self.finger = Some(Touch { id: e.id, holds });
                }
            }
            (Phase::Move, Finger::Water) => {
                self.hunters.finger_dolphin(Some(w));
                self.ears.water.set(depth(w));
            }
            (Phase::Up, Finger::Sky { start, last }) => {
                let d = [last[0] - start[0], (last[1] - start[1]).min(-0.5)];
                self.hunters.hold_gannet(None, d);
                self.finger = None;
            }
            // a cancelled touch lets its gannet go without a dive
            (Phase::Cancel, Finger::Sky { .. }) => {
                self.hunters.let_go();
                self.finger = None;
            }
            (_, Finger::Water) => {
                self.hunters.finger_dolphin(None);
                self.ears.water.set(-1.0);
                self.finger = None;
            }
            (Phase::Down, _) => {}
        }
    }

    fn shaken(&mut self, ctx: &mut Ctx) {
        self.hunters.rise();
        self.ears.shakes.add(1.0);
        ctx.feel(Haptic::Thud);
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, _dt: f64) {
        self.t = t;
        // the frames due by now, a few at most (after a pause the sea does not race to catch up)
        let step = 1.0 / FPS;
        let mut n = 0;
        while self.clock + step <= t && n < 3 {
            self.frame();
            self.after_frame(ctx);
            self.clock += step;
            n += 1;
        }
        if t - self.clock > 0.25 {
            self.clock = t;
        }
        let busy = self.shoal.fish.iter().filter(|f| f.fear > 0.3).count() as f32 / FISH as f32;
        self.ears.busy.set((busy * 4.0).min(1.0));
        let deep = if self.hunters.shark.rising > 0.0 {
            1.0
        } else {
            0.0
        };
        self.ears.deep.set(deep);
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let size = [ctx.width, ctx.height];
        let u = self.uniform();
        if !self.exposed || !self.table.has_film(size) {
            let laid = self.lay();
            self.table.expose(&ctx.gpu, size, &u, &laid);
            self.exposed = true;
        }
        self.table.print(&ctx.gpu, target, &u);
    }

    fn synth(&mut self) -> Option<Box<dyn toy_kit::Synth>> {
        Some(Box::new(sound::Sound::new(self.ears.clone())))
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let v = self.view();
        let p = |w: [f32; 2]| {
            let px = v.px(w);
            [px[0] as f64 / self.ppp, px[1] as f64 / self.ppp]
        };
        let (c, r) = self.ball;
        let sky = (self.size[1] as f32 * SURFACE_AT) / v.scale;
        vec![
            ("ball".into(), p(c)),
            ("sky".into(), p([c[0] + 0.5, sky * 0.75])),
            ("under".into(), p([c[0] - r * 0.3, c[1] - r - 2.5])),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let a = self.anchors();
        let (sky, ball) = (a[1].1, a[0].1);
        Some(info::Demo::new(
            "A sardine bait ball. Draw down from the sky.",
            vec![info::Stroke::drag(0.4, 0.6, sky, [ball[0], ball[1] - 30.0])],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "The Adventures of Prince Achmed",
            maker: "Lotte Reiniger",
            place: "Berlin",
            year: 1926,
        })
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        crate::museum()
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::new(
            &[
                "Each winter, sardines run up South Africa's Wild Coast.",
                "Each fish keeps off its nearest, turns with its neighbours and closes on the rest, so the ball mills. Dolphins drive it up; gannets dive in.",
                "The rules are above. Draw down from the sky to dive with them. Hold in the water to swim; shake for a shark.",
            ],
            "",
        ))
    }

    fn origins(&self) -> Option<info::Rules> {
        Some(info::Rules::new(
            &[
                "The three zones are Iain Couzin's model of a school (2002): keep apart, align, come together. Make the zone for aligning narrow and the one for coming together wide, and the school mills in a ring.",
                "The sizes, speeds and season are from SANBI, African Birdlife and the run's observers.",
            ],
            "",
        ))
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&RULES, &self.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.on.get_mut(i) {
            *o = on;
        }
        self.shoal.keep_close = self.on[0];
        self.hunters.together = self.on[1];
        self.shoal.held_up = self.on[1];
        self.hunters.diving = self.on[2];
    }
}

toy_kit::ios_shell!(Sardines);

/// The museum card (`Toy::museum`), and where each label comes from for its wing's globe in Terra.
pub fn museum() -> Vec<toy_kit::info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "The Adventures of Prince Achmed",
            "Lotte Reiniger, Berlin, 1926",
            "Black card figures with hinged limbs, moved a frame at a time on glass lit from below.",
        ).at(13.40, 52.52)
        .see("See it at ACMI", "https://www.acmi.net.au/works/100855--die-abenteuer-des-prinzen-achmed-the-adventures-of-prince-achmed/"),
        Exhibit::sound(
            "Zeller's score, played in the hall",
            "Wolfgang Zeller and his orchestra, Volksbühne, Berlin, 1926",
            "The film was silent. An orchestra played the score live, the conductor placing each effect by pictures of the film pasted into it.",
        ).at(13.40, 52.52)
        .see("Read about it at the DFF", "https://f-films.deutsches-filminstitut.de/film/f001556.htm"),
        Exhibit::real(
            "Collective memory and spatial sorting in animal groups",
            "Iain Couzin and others, 2002",
            "Let animals only keep apart, line up and stay close, each at its own range, and they swarm, mill or stream.",
        ).at(-1.55, 53.80)
        .see("Read the study", "https://doi.org/10.1006/jtbi.2002.3065"),
        Exhibit::place(
            "The Sardine Run",
            "Port St Johns, the Wild Coast, South Africa",
            "From May to July the shoals pass Coffee Bay, Port St Johns and Mboyti. Boats go out to the bait balls.",
        )
        .see("Plan a visit with Visit Eastern Cape", "https://visiteasterncape.co.za/?p=17503"),
    ]
}
