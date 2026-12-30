//! Mint Tea (a working title): mint tea poured from a height in the medina of Marrakech, a game passed
//! between people. Tip the phone and the teapot tips with it; stand the phone up and the host lifts the
//! pot higher (`hand.rs`). The falling stream thins as it falls and carries air down into the glass, more
//! the faster it strikes, and the air rises as a head of foam; poured too high and too thin, it breaks
//! into beads that splash over the tray (`pour.rs`). Each player pours one glass; it is held up to the
//! lamp, then kept at their place on the tray, the best wearing a sprig of mint, and the pot moves over
//! to the next player's empty glass (`tea.rs`). A glass left untouched is set out empty and the round
//! ends: every glass lined up side by side, then the next round (`lineup.rs`). Left alone, the host
//! pours his own and pours it back into the pot to mix. Cut from painted papers on brown paper and moved by hand a frame at a time, as
//! Sofia El Khyari made *Ayam* (`cut.rs`, `scene.rs`, `paper.wgsl`); heard as the glass sings while it
//! fills, and on the guembri (`sound.rs`).

pub mod camera;
pub mod cut;
pub mod glass;
pub mod hand;
pub mod lineup;
pub mod pot;
pub mod pour;
pub mod scene;
mod sound;
pub mod tea;
mod words;

use std::sync::Arc;
use tea::{Hand, Happened, Phase, Tea, RULES};
use toy_kit::chrome::Haptic;
use toy_kit::info::{Demo, Rules, Stroke};
use toy_kit::paint::Painter;
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, PointerEvent, Synth, Toy};

/// Jemaa el-Fnaa, in the medina of Marrakech (lon, lat).
pub const PLACE: (f64, f64) = (-7.9891, 31.6258);
pub const SEED: u32 = 0x7ea_0717;
/// The papers are moved twelve times a second (on twos at 24 frames).
const DRAWINGS_HZ: f64 = 12.0;
/// The host's pour run before the first frame (s), so it opens mid-pour.
const OPENING: f32 = 2.2;

pub struct Mintea {
    tea: Tea,
    camera: camera::Camera,
    stand: cut::Stand,
    painter: Painter,
    at: scene::Layout,
    ppp: f64,
    t: f64,
    steady: bool,
    laid: Option<(i64, [u32; 2])>,
    tilt: hand::Tilt,
    finger: Option<hand::Finger>,
    ears: Arc<sound::Ears>,
    /// the phase last seen, for taking the phone's level afresh for each player
    waiting: bool,
}

impl Mintea {
    fn layout(ctx: &Ctx) -> scene::Layout {
        scene::Layout::of(ctx.width as f32, ctx.height as f32, ctx.ppp as f32)
    }

    /// What the reader asks of the pot this frame: a finger first, then the tilt.
    fn hand(&mut self, ctx: &Ctx, dt: f64) -> Option<Hand> {
        if let Some(f) = self.finger.as_mut() {
            f.held += dt;
            let y = (f.at[1] * self.ppp) as f32;
            return Some(Hand {
                tip: f.tip(),
                height: self.at.height_at(y),
            });
        }
        let idle = !self.tea.playing();
        self.tilt.read(ctx.sensors.gravity, dt, idle);
        if self.tilt.playing() {
            self.tea.claim();
        }
        let (tip, height) = self.tilt.ask();
        self.tea.playing().then_some(Hand { tip, height })
    }

    fn hear(&mut self, ctx: &mut Ctx) {
        let happened = std::mem::take(&mut self.tea.happened);
        let e = &self.ears;
        let bump = |ear: &toy_kit::voice::Ear| ear.set((ear.get() + 1.0) % 100_000.0);
        for h in &happened {
            match *h {
                Happened::Claimed => {
                    bump(&e.claimed);
                    ctx.feel(Haptic::Tick);
                }
                Happened::Started => {
                    bump(&e.started);
                    ctx.feel(Haptic::Soft);
                }
                Happened::Served { score } => {
                    e.goodness.set((score / 20.0).clamp(0.0, 1.0));
                    bump(&e.served);
                    ctx.feel(Haptic::Firm);
                }
                Happened::Kept { .. } => {
                    bump(&e.kept);
                    ctx.feel(Haptic::Thud);
                }
                Happened::Ended => {
                    // the glasses clink as they are lined up, and the guembri plays the whole phrase
                    e.goodness.set(1.0);
                    bump(&e.served);
                    bump(&e.kept);
                    ctx.feel(Haptic::Firm);
                }
                Happened::Back => {}
            }
        }
        let mut happened = happened;
        happened.clear();
        self.tea.happened = happened;
        let p = &self.tea.pour;
        let g = &self.tea.glass;
        let pouring = !matches!(self.tea.phase, Phase::Serve(_) | Phase::Done(_));
        e.flow.set(if pouring { p.q } else { 0.0 });
        e.hits.set(p.hits);
        e.inside.set(p.inside);
        let beads = if p.broken_at < p.drop_to(g) {
            (p.spread / 3.0).clamp(0.2, 1.0)
        } else {
            0.0
        };
        e.beads.set(beads);
        let air = if self.tea.on[2] {
            pour::DEPTH - g.head_top()
        } else {
            pour::DEPTH
        };
        e.air.set(air.max(0.5));
        e.foaming.set(p.foaming);
        e.host.set(if matches!(self.tea.phase, Phase::Host(..)) {
            1.0
        } else {
            0.0
        });
        e.waiting.set(if matches!(self.tea.phase, Phase::Wait(_)) {
            1.0
        } else {
            0.0
        });
        e.drops.set((p.thrown % 100_000) as f32);
    }

    /// Steam off the hot tea and the spout: soft pastel, rubbed on fresh each drawing.
    fn steam(&mut self, d: i64) {
        let at = self.at;
        let s = at.s;
        let c = at.mouth;
        let df = d as f32;
        for i in 0..5 {
            let fi = i as f32;
            let u = ((df * 0.04 + fi * 0.21) % 1.0 + 1.0) % 1.0;
            let x = c[0] + ((fi * 1.7 + df * 0.05).sin() * 1.6 + (u * 4.0).sin()) * s;
            let y = c[1] - (1.0 + u * 9.0) * s;
            let a = 0.1 * (1.0 - u) * (u * 6.0).min(1.0);
            self.painter
                .disc([x, y], (0.8 + u * 1.6) * s, 0.9 * s, [0.98, 0.94, 0.86, a]);
        }
    }
}

impl Toy for Mintea {
    fn senses(&self) -> toy_kit::Senses {
        // the phone's tilt tips the pot and lifts it (`hand::Tilt`)
        toy_kit::Senses {
            shake: false,
            gravity: true,
            field: false,
            heading: false,
        }
    }

    // (the camera's pipeline is made on a thread of its own: toy_kit::later)
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.camera.ready()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let mut tea = Tea::new(SEED);
        for _ in 0..(OPENING * 30.0) as usize {
            tea.step(1.0 / 30.0, None);
        }
        tea.happened.clear();
        Ok(Mintea {
            tea,
            camera: camera::Camera::new(&ctx.gpu),
            stand: cut::Stand::new(ctx.ppp as f32),
            painter: Painter::new(&ctx.gpu),
            at: Self::layout(ctx),
            ppp: ctx.ppp,
            t: 0.0,
            steady: ctx.reduce_motion,
            laid: None,
            tilt: hand::Tilt::default(),
            finger: None,
            ears: Default::default(),
            waiting: false,
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.at = Self::layout(ctx);
        self.ppp = ctx.ppp;
        self.stand = cut::Stand::new(ctx.ppp as f32);
        self.laid = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.steady = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        use toy_kit::Phase as P;
        if !(e.x.is_finite() && e.y.is_finite()) {
            return;
        }
        match e.phase {
            P::Down => {
                if self.finger.is_none() {
                    self.finger = Some(hand::Finger {
                        id: e.id,
                        down: [e.x, e.y],
                        at: [e.x, e.y],
                        held: 0.0,
                    });
                    self.tea.claim();
                    ctx.feel(Haptic::Tick);
                }
            }
            P::Move => {
                if let Some(f) = self.finger.as_mut().filter(|f| f.id == e.id) {
                    f.at = [e.x, e.y];
                }
            }
            P::Up | P::Cancel => {
                if self.finger.is_some_and(|f| f.id == e.id) {
                    self.finger = None;
                }
            }
        }
    }

    fn update(&mut self, ctx: &mut Ctx, _t: f64, dt: f64) {
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        self.t += dt;
        self.at = Self::layout(ctx);
        let waiting = matches!(
            self.tea.phase,
            Phase::Wait(_) | Phase::Host(..) | Phase::Done(_)
        );
        if waiting && !self.waiting {
            // a new player is handed the phone: its level is taken when it next comes to rest
            self.tilt.reset();
        }
        self.waiting = waiting;
        let hand = self.hand(ctx, dt);
        self.tea.step(dt as f32, hand);
        self.hear(ctx);
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let d = (self.t * DRAWINGS_HZ).floor() as i64;
        let size = [ctx.width, ctx.height];
        if self.laid != Some((d, size)) {
            let frame = scene::Frame {
                tea: &self.tea,
                at: self.at,
                drawing: if self.steady { 0 } else { d },
            };
            frame.lay(&mut self.stand);
            self.camera.place(&ctx.gpu, &self.stand);
            self.laid = Some((d, size));
        }
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.camera
            .shoot(&ctx.gpu, &mut enc, target, size, ctx.ppp as f32);
        self.steam(if self.steady { 0 } else { d });
        self.painter.render(&ctx.gpu, &mut enc, target, size, None);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(Box::new(sound::Sound::new(self.ears.clone())))
    }

    fn save(&self) -> Option<String> {
        Some(words::save(&self.tea))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        words::restore(&mut self.tea, saved);
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let k = self.ppp;
        if k.is_nan() || k <= 0.0 {
            return Vec::new();
        }
        let at = &self.at;
        let pt = |q: [f32; 2]| [q[0] as f64 / k, q[1] as f64 / k];
        let m = at.mouth;
        vec![
            ("glass".into(), pt([m[0], m[1] - 6.0 * at.s])),
            ("high".into(), pt([m[0], m[1] - 40.0 * at.s])),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<Demo> {
        let a = self.anchors();
        let get = |n: &str| a.iter().find(|(k, _)| k == n).map(|(_, p)| *p);
        let (low, high) = (get("glass")?, get("high")?);
        Some(Demo::new(
            words::DEMO,
            vec![Stroke::drag(0.4, 3.0, low, high)],
        ))
    }

    fn rules(&self) -> Option<Rules> {
        Some(Rules::lines(&words::RULES_TEXT))
    }

    fn style(&self) -> Option<info::Style> {
        Some(words::style())
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        words::museum()
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&RULES, &self.tea.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.tea.on.get_mut(i) {
            *o = on;
        }
    }
}

toy_kit::ios_shell!(Mintea);
