//! Pisa (a working title): the Leaning Tower of Pisa going up storey by storey on soft ground, a game
//! passed between people. Its sands and clay give most under the south side, and a leaning tower presses
//! its low side hardest, so the lean feeds itself (`tower.rs`). Each new storey comes down on its rope
//! and the phone's tilt bends it back, as the builders bent the upper storeys from 1272 (a tap in the sky
//! beside it pushes it, a finger held there keeps pushing); a touch on the ground draws soil out from
//! under that side, as the drills did under the north side in 1999–2001. After the bell chamber the
//! centuries pass and the clay creeps south. A tower that stands to the end bows whole, counted; past the
//! point where the ground gives way it falls and bows as its heap. The curtain comes down, the round's
//! tower (or heap) stays on the stage's ledge as a mark in its player's colour, and it opens on bare
//! ground for the next (`game.rs`). Cut from painted paper and shot on a rostrum stand as Luzzati and Gianini made their
//! films (`cut.rs`, `stage.rs`, `camera.rs`), to an overture's orchestra and the tower's bells
//! (`sound.rs`).

pub mod build;
pub mod call;
pub mod camera;
pub mod cut;
pub mod game;
pub mod scenery;
pub mod section;
pub mod sound;
pub mod stage;
pub mod tower;

use camera::Camera;
use cut::Stand;
use game::{Game, Happened};
use sound::{Hit, Sound};
use stage::{Layout, Shot};
use tower::{Event, Kind, REAL};
use toy_kit::chrome::Haptic;
use toy_kit::info::{Demo, Rules, Stroke, Style};
use toy_kit::switches::Switch;
use toy_kit::{Ctx, PointerEvent, Synth, Toy};

/// The Leaning Tower of Pisa (lon, lat).
pub const PLACE: (f64, f64) = (10.3966, 43.7230);
pub const SEED: u32 = 0x1173_0809;

/// The phone's tilt that bends a storey as far as it goes (the sine of about 12°): a small lean is enough.
const TILT_FULL: f64 = 0.21;
/// A tilt past this from where the phone was held as the round began is someone playing.
const TILT_PLAYING: f64 = 0.07;
/// Seconds over which the held position is taken as the new level (a slow drift of the hand).
const NEUTRAL_EASE: f64 = 25.0;
/// Points of drag that bend a storey as far as it goes.
const DRAG_FULL: f64 = 110.0;
/// A tap in the sky beside the storey coming down pushes it this far toward the tap's side (of as far
/// as it goes), and a finger held there keeps pushing it, this much a second.
const NUDGE: f64 = 0.4;
const PUSH: f64 = 0.7;
/// Points a finger may wander and still be held, not dragged.
const STILL: f64 = 12.0;

pub struct Pisa {
    game: Game,
    camera: Camera,
    stand: Stand,
    sound: Sound,
    at: Layout,
    ppp: f64,
    t: f64,
    steady: bool,
    laid: Option<i64>,
    /// how the phone was held as this round began (the level the tilt is read from)
    neutral: Option<[f64; 3]>,
    tilt: f64,
    /// a finger dragging in the sky: its id, where it went down, the drag's bend when it did, the side
    /// it pushes while held still (-1 north, 1 south) and whether it has moved past holding
    drag: Option<Finger>,
    drag_u: f64,
    round: u32,
}

#[derive(Clone, Copy, Debug)]
struct Finger {
    id: u64,
    x0: f64,
    base: f64,
    side: f64,
    moved: bool,
}

impl Pisa {
    /// The side of the storey coming down (or the tower's top) a point is on: -1 north, 1 south.
    fn side_of(&self, q: [f32; 2]) -> f64 {
        let top = self
            .game
            .tower
            .drawn()
            .storeys()
            .last()
            .map_or(self.at.foot, |d| self.at.px(d.p.at(0.0, 1.0)));
        if q[0] < top[0] {
            -1.0
        } else {
            1.0
        }
    }

    fn layout(ctx: &Ctx) -> Layout {
        Layout::of(ctx.width as f32, ctx.height as f32, ctx.ppp as f32)
    }

    /// The phone's tilt against how it was held as the round began, -1 to 1 (none without a sense of tilt).
    fn read_tilt(&mut self, ctx: &Ctx, dt: f64) {
        let Some(g) = ctx.sensors.gravity else {
            self.tilt = 0.0;
            return;
        };
        if !g.iter().all(|v| v.is_finite()) {
            return;
        }
        let n = self.neutral.get_or_insert(g);
        let k = (dt / NEUTRAL_EASE).min(1.0);
        for i in 0..3 {
            n[i] += (g[i] - n[i]) * k;
        }
        let dx = g[0] - n[0];
        if dx.abs() > TILT_PLAYING {
            self.game.played = true;
        }
        self.tilt = (dx / TILT_FULL).clamp(-1.0, 1.0);
    }

    fn hear(&mut self, ctx: &mut Ctx) {
        let mut strongest: Option<Haptic> = None;
        let mut feel = |h: Haptic| {
            if strongest.is_none_or(|s| h > s) {
                strongest = Some(h);
            }
        };
        let happened = std::mem::take(&mut self.game.happened);
        for h in &happened {
            match *h {
                Happened::Set { n, .. } if n == REAL => {
                    self.sound.hit(Hit::Peal);
                    feel(Haptic::Firm);
                }
                Happened::Set { n, .. } => {
                    self.sound.hit(Hit::Bell {
                        degree: ((n.max(1) - 1) % 7) as u8,
                        vel: 0.75,
                    });
                    feel(Haptic::Tick);
                    if self.drag.is_none() {
                        self.drag_u = 0.0;
                    }
                }
                Happened::Tap => self.sound.hit(Hit::Mallet),
                Happened::Curtain { closing } => {
                    self.sound.hit(Hit::Curtain);
                    if closing {
                        // the side drums roll the curtain down into the bow, as the overture opens
                        self.sound.hit(Hit::Roll {
                            secs: game::CURTAIN_S * 1.1,
                        });
                    }
                }
                Happened::Bow { n, stood } => {
                    self.sound.hit(Hit::Bow { n: n as u8, stood });
                    feel(Haptic::Firm);
                }
                Happened::Ages => {}
                Happened::Stood => {
                    self.sound.hit(Hit::Peal);
                    feel(Haptic::Firm);
                }
                Happened::Ground(Event::Drill { side }) => {
                    self.sound.hit(Hit::Drill { side });
                    feel(Haptic::Soft);
                }
                Happened::Ground(Event::Gives) => {
                    self.sound.hit(Hit::Gives);
                    feel(Haptic::Thud);
                }
                Happened::Ground(Event::Lands { kind, speed, x }) => {
                    self.sound.hit(Hit::Lands {
                        vel: (speed / 22.0).min(1.0),
                        bells: kind == Kind::Chamber,
                        pan: (x / 40.0).clamp(-1.0, 1.0),
                    });
                    if speed > 8.0 {
                        feel(Haptic::Firm);
                    }
                }
                Happened::Paused | Happened::Resumed => {}
            }
        }
        self.game.happened = happened;
        self.game.happened.clear();
        if let Some(h) = strongest {
            ctx.feel(h);
        }
        let ears = &self.sound.ears;
        let tw = &self.game.tower;
        ears.storeys.set(tw.storeys.len() as f32);
        ears.danger.set(tw.danger());
        ears.groan
            .set(if tw.fall.is_some() { 0.0 } else { tw.rate });
        ears.topple.set(tw.toppling());
        let standing = self.game.standing();
        ears.playing.set(if standing { 1.0 } else { 0.0 });
    }
}

impl Pisa {
    /// A touch in the sky: beside a storey coming down it pushes the storey toward its side at once, with
    /// the rope's knock; with none coming down, the top bell answers.
    fn sky(&mut self, id: u64, x: f64, q: [f32; 2]) {
        let side = self.side_of(q);
        if self.game.laying().is_some() {
            self.drag_u = (self.drag_u + side * NUDGE).clamp(-1.0, 1.0);
            self.sound.hit(Hit::Nudge {
                pan: side as f32 * 0.4,
            });
        } else {
            let n = self.game.tower.storeys.len().max(1);
            self.sound.hit(Hit::Bell {
                degree: ((n - 1) % 7) as u8,
                vel: 0.35,
            });
        }
        if self.drag.is_none() {
            self.drag = Some(Finger {
                id,
                x0: x,
                base: self.drag_u,
                side,
                moved: false,
            });
        }
    }

    /// A finger held still in the sky keeps pushing the storey coming down its way.
    fn hold(&mut self, dt: f64) {
        let Some(f) = self.drag.as_mut() else {
            return;
        };
        if f.moved || self.game.laying().is_none() {
            return;
        }
        self.drag_u = (self.drag_u + f.side * PUSH * dt.clamp(0.0, 0.1)).clamp(-1.0, 1.0);
        f.base = self.drag_u;
    }
}

impl Toy for Pisa {
    fn senses(&self) -> toy_kit::Senses {
        // the phone's tilt bends each storey as it is laid
        toy_kit::Senses {
            shake: false,
            gravity: true,
            field: false,
            heading: false,
        }
    }

    // (the camera's pipelines are made on a thread of their own: toy_kit::later)
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.camera.ready()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        Ok(Pisa {
            game: Game::new(SEED),
            camera: Camera::new(&ctx.gpu, [ctx.width, ctx.height], ctx.ppp as f32),
            stand: Stand::new(ctx.ppp as f32),
            sound: Sound::default(),
            at: Self::layout(ctx),
            ppp: ctx.ppp,
            t: 0.0,
            steady: ctx.reduce_motion,
            laid: None,
            neutral: None,
            tilt: 0.0,
            drag: None,
            drag_u: 0.0,
            round: 0,
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.at = Self::layout(ctx);
        self.ppp = ctx.ppp;
        self.stand = Stand::new(ctx.ppp as f32);
        self.camera
            .resize(&ctx.gpu, [ctx.width, ctx.height], ctx.ppp as f32);
        self.laid = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.steady = ctx.reduce_motion;
    }

    fn pointer(&mut self, _ctx: &mut Ctx, e: PointerEvent) {
        use toy_kit::Phase as P;
        if !(e.x.is_finite() && e.y.is_finite()) {
            return;
        }
        let q = [(e.x * self.ppp) as f32, (e.y * self.ppp) as f32];
        match e.phase {
            P::Down => {
                self.game.touched();
                if stage::on_ground(&self.at, q) {
                    let side = if q[0] < self.at.foot[0] { -1.0 } else { 1.0 };
                    if !self.game.drill(side as f32) {
                        // a drill already turning there, or no tower: the spade still answers
                        self.sound.hit(Hit::Mallet);
                    }
                } else {
                    self.sky(e.id, e.x, q);
                }
            }
            P::Move => {
                if let Some(f) = self.drag.as_mut().filter(|f| f.id == e.id) {
                    f.moved |= (e.x - f.x0).abs() > STILL;
                    if f.moved {
                        self.drag_u = (f.base + (e.x - f.x0) / DRAG_FULL).clamp(-1.0, 1.0);
                    }
                }
            }
            P::Up | P::Cancel => {
                if self.drag.is_some_and(|d| d.id == e.id) {
                    self.drag = None;
                }
            }
        }
    }

    fn update(&mut self, ctx: &mut Ctx, _t: f64, dt: f64) {
        self.hold(dt);
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.1)
        } else {
            0.0
        };
        self.t += dt;
        self.at = Self::layout(ctx);
        if self.game.round != self.round {
            // a new player: the phone's level is taken afresh, the hand let go
            self.round = self.game.round;
            self.neutral = None;
            self.drag_u = 0.0;
        }
        self.read_tilt(ctx, dt);
        self.game.hand = self
            .game
            .played
            .then(|| (self.tilt + self.drag_u).clamp(-1.0, 1.0) as f32);
        self.game.step(dt as f32);
        self.hear(ctx);
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let d = (self.t * camera::HZ).floor() as i64;
        // the animator moves the pieces every second exposure
        if self.laid.is_none_or(|l| d / 2 != l / 2) {
            let chain = self.game.tower.drawn();
            let shot = Shot {
                game: &self.game,
                at: self.at,
                drawing: d,
                chain: &chain,
                t: self.t as f32,
            };
            shot.lay(&mut self.stand);
            self.camera.shoot(&ctx.gpu, &self.stand);
            self.laid = Some(d);
        }
        self.camera.print(&ctx.gpu, target, d, self.steady);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        Some(self.game.save())
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        self.game.restore(saved);
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let k = self.ppp;
        if k <= 0.0 {
            return Vec::new();
        }
        let at = &self.at;
        let pt = |q: [f32; 2]| [q[0] as f64 / k, q[1] as f64 / k];
        let ground_y = at.lawn + (at.ledge - at.lawn) * 0.45;
        vec![
            ("sky".into(), pt([at.w * 0.55, at.h * 0.32])),
            ("north".into(), pt([at.foot[0] - at.w * 0.24, ground_y])),
            ("south".into(), pt([at.foot[0] + at.w * 0.26, ground_y])),
            ("tower".into(), pt([at.foot[0], at.lawn - 20.0 * at.s])),
        ]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<Demo> {
        let a = self.anchors();
        let get = |n: &str| a.iter().find(|(k, _)| k == n).map(|(_, p)| *p);
        let (sky, north) = (get("sky")?, get("north")?);
        Some(Demo::new(
            "The Leaning Tower of Pisa. Tilt to lay each storey back. Or drag.",
            vec![
                Stroke::drag(0.4, 1.6, sky, [sky[0] - 90.0, sky[1]]),
                Stroke::tap(2.8, north),
            ],
        ))
    }

    fn rules(&self) -> Option<Rules> {
        Some(Rules::lines(&[
            "The ground under the tower is soft, softest to the south. The more it leans, the harder it presses down its low side.",
            "Building stopped for a century after the third storey, and the clay firmed. After the bell chamber the clay crept south for six centuries. The rules are above.",
            "Tilt the phone, or drag, to lay each storey back against the lean. Tap the ground on the high side to draw soil from under it. Keep it standing to the end, then pass the phone.",
        ]))
    }

    fn style(&self) -> Option<Style> {
        Some(Style {
            name: "La gazza ladra",
            maker: "Emanuele Luzzati and Giulio Gianini",
            place: "Italy",
            year: 1964,
        })
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        use toy_kit::info::Exhibit;
        vec![
            Exhibit::look(
                "La gazza ladra",
                "Emanuele Luzzati and Giulio Gianini, Italy, 1964",
                "Luzzati painted figures on paper and cut them out, jointed like flat puppets; Gianini moved and shot them a frame at a time.",
            )
            .see("Read about it at Il Cinema Ritrovato", "https://ilcinemaritrovato.it/en/eventi/cr-kids-luzzati-100-gazza-ladra-pulcinella-italiana-in-algeri/"),
            Exhibit::sound(
                "The overture to La gazza ladra",
                "Gioachino Rossini, 1817",
                "Its orchestra has two snare drums. Here a part joins for each storey, and the tower's seven bells ring a major scale.",
            )
            .see("Read the score at IMSLP", "https://imslp.org/wiki/La_gazza_ladra_(Rossini,_Gioacchino)"),
            Exhibit::real(
                "Saving the tower",
                "John Burland and the commission, Pisa, 1990 to 2001",
                "Lead on the north side, then drills drawing soil from under it, turned the tower back 45 cm, to its lean of 1838.",
            )
            .see("Read about it at NOVA", "https://www.pbs.org/wgbh/nova/pisa/today.html"),
            Exhibit::place(
                "The Piazza dei Miracoli, Pisa",
                "The Opera della Primaziale Pisana",
                "The tower stands beside the cathedral it was built to ring for. Tickets can be bought in advance.",
            )
            .see("Plan a visit with the Opera della Primaziale", "https://www.opapisa.it/en/"),
        ]
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&tower::RULES, &self.game.tower.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.game.tower.on.get_mut(i) {
            *o = on;
        }
    }
}

toy_kit::ios_shell!(Pisa);
