//! The Weavers (a working title): sociable weavers in the Kgalagadi, Northern Cape, thatching their one
//! great nest on a camelthorn through a winter's day, so that their chambers stay warm through a night
//! below freezing (White, Bartholomew and Howell 1975; Lowney et al. 2020). A tap on the nest sends your
//! weaver down for a straw and up to push it in there; a tap on the genet sends it to peck. At night each
//! chamber is judged, and the night's count is held: the birds asleep warm. Alone the colony thatches
//! beside you; with friends, each flies their own weaver on their own phone, in their own ink.
//!
//! It is drawn as Alpha Film Studio's drawtoons were made in South Africa from 1947 (Denis Purchase):
//! the scene pencilled, rubbed back to faint guides, then inked a section at a time under the camera,
//! a frame shot at each pause, the colourists' washes laid in. Here the guides are `scene.rs`, each straw
//! an ink stroke shot as the nib moves (`thatch.rs`), the figures drawn again for every exposure, twelve a
//! second (`picture.rs`, `ink.rs`), and the stand camera and its print `camera.wgsl`. The game is
//! `game.rs`, its messages `net.rs`, the day `day.rs`, the nest `nest.rs`, the sound kwela (`sound.rs`).

pub mod birds;
pub mod day;
pub mod game;
pub mod genet;
pub mod ink;
pub mod nest;
pub mod net;
pub mod night;
pub mod picture;
pub mod scene;
pub mod sound;
pub mod thatch;

use day::RaidNews;
use game::{Event, Game};
use ink::View;
use picture::{Judged, Kind, Mark, Scene};
use sound::{degree, Hit, Sound};
use thatch::Thatch;
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::paint::Painter;
use toy_kit::together::Together;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};

/// Where it is: a nest by the Auob riverbed in the Kgalagadi (lon, lat), near Twee Rivieren.
pub const PLACE: (f64, f64) = (20.6, -26.3);
/// Drawings a second: the figures are drawn again twelve times a second (shot on twos).
const DRAWINGS: f64 = 12.0;
const MOST: u8 = 4;
const MARKS: usize = 32;

pub struct Weavers {
    game: Game,
    sound: Sound,
    painter: Painter,
    nib: Painter,
    /// the straws baked on the update's clock: the colony's, and people's (in a layer above)
    colony_p: Painter,
    bold_p: Painter,
    /// the straws' layers are to be cleared at the next drawing (the whole nest is in the painters)
    wipe: bool,
    /// a drawing composed and not yet shot
    composed: bool,
    base: Layer,
    nest: Layer,
    bold: Layer,
    sheet: Layer,
    camera: Backdrop,
    view: View,
    thatch: Thatch,
    base_drawn: bool,
    marks: Vec<Mark>,
    judged: [Judged; nest::CHAMBERS],
    count: Option<(u32, u32, f64)>,
    opened: Option<(usize, f64)>,
    held: Option<(u64, [f64; 2], f64)>,
    exposure: i64,
    t: f64,
    size: [u32; 2],
    ppp: f64,
    still: bool,
    busy: f64,
}

const CAMERA: &str = include_str!("camera.wgsl");

impl Weavers {
    fn mark(&mut self, at: [f64; 2], owner: u8, kind: Kind) {
        if self.marks.len() >= MARKS {
            self.marks.remove(0);
        }
        self.marks.push(Mark {
            at,
            owner,
            t0: self.game.now(),
            kind,
        });
    }

    fn pan(x: f64) -> f32 {
        (x / 0.5).clamp(-1.0, 1.0) as f32
    }

    /// What happened in the game, heard and marked.
    fn events(&mut self, ctx: &mut Ctx) {
        let events = std::mem::take(&mut self.game.events);
        for e in &events {
            self.event(ctx, *e);
        }
        self.game.events = events;
        self.game.events.clear();
    }

    fn event(&mut self, ctx: &mut Ctx, e: Event) {
        match e {
            Event::Straw {
                cell,
                slot,
                owner,
                mine,
            } => self.straw_heard(ctx, cell, slot, (owner, mine)),
            Event::Sent { owner, at } => {
                self.mark(at, owner, Kind::Aim);
                self.sound.hit(Hit::Whistle {
                    who: owner,
                    notes: [degree(4), degree(6), 0.0, 0.0],
                    each: 0.05,
                    vel: 0.6,
                    pan: Self::pan(at[0]),
                });
            }
            Event::Peck { owner, at } => {
                self.mark(at, owner, Kind::Burst);
                self.sound.hit(Hit::Knock {
                    vel: 0.9,
                    pan: Self::pan(at[0]),
                });
                self.sound.hit(Hit::Whistle {
                    who: owner,
                    notes: [degree(7), degree(5), degree(7), 0.0],
                    each: 0.04,
                    vel: 0.7,
                    pan: Self::pan(at[0]),
                });
                if owner == self.game.owner() {
                    ctx.haptic();
                }
            }
            Event::Call { owner, at } => {
                self.mark(at, owner, Kind::Call);
                self.sound.hit(Hit::Whistle {
                    who: owner,
                    notes: [degree(5), degree(7), degree(9), 0.0],
                    each: 0.08,
                    vel: 0.7,
                    pan: Self::pan(at[0]),
                });
            }
            Event::Genet(n) => self.genet_heard(n),
            Event::Came(owner) => {
                ctx.feel(toy_kit::Haptic::Soft);
                self.sound.hit(Hit::Whistle {
                    who: owner,
                    notes: [degree(0), degree(2), degree(4), degree(7)],
                    each: 0.12,
                    vel: 0.8,
                    pan: 0.0,
                });
            }
            Event::Went(owner) => {
                if let Some(f) = self.game.friends.iter().find(|f| f.owner == owner) {
                    self.mark(f.at, owner, Kind::Call);
                }
                self.sound.hit(Hit::Whistle {
                    who: owner,
                    notes: [degree(7), degree(4), degree(2), degree(0)],
                    each: 0.14,
                    vel: 0.7,
                    pan: 0.0,
                });
            }
            Event::Judged { .. } | Event::Night { .. } => self.night_heard(ctx, e),
            Event::Dawn => {
                self.judged = [Judged::default(); nest::CHAMBERS];
                self.count = None;
            }
            Event::Joined => {
                self.thatch.full = true;
            }
            Event::Opened(k) => self.opened_heard(ctx, k),
        }
    }

    /// A straw in, heard: the colony's a soft note, a person's their whistle and their ink's flick.
    fn straw_heard(&mut self, ctx: &mut Ctx, cell: usize, slot: usize, (owner, mine): (u8, bool)) {
        let at = ink::straw(cell, slot)[1];
        let up = ((at[1] - nest::CENTRE[1]) / nest::RY * 2.5).round() as i32;
        if owner == 0 {
            self.busy += 1.0;
            self.sound.hit(Hit::Whistle {
                who: 0,
                notes: [degree(up + 2), 0.0, 0.0, 0.0],
                each: 0.06,
                vel: 0.22,
                pan: Self::pan(at[0]),
            });
        } else {
            self.busy += 1.5;
            self.mark(at, owner, Kind::Flick);
            self.sound.hit(Hit::Whistle {
                who: owner,
                notes: [degree(up + 1), degree(up + 2), 0.0, 0.0],
                each: 0.09,
                vel: if mine { 0.85 } else { 0.75 },
                pan: Self::pan(at[0]),
            });
            if mine {
                ctx.haptic();
            }
        }
    }

    /// The night's judging, heard.
    fn night_heard(&mut self, ctx: &mut Ctx, e: Event) {
        match e {
            Event::Judged { k, warm } => {
                self.judged[k] = Judged {
                    at: Some(self.game.now()),
                    warm,
                };
                let x = nest::chamber_x(k);
                let note = if warm { degree(k as i32) } else { degree(-3) };
                self.sound.hit(Hit::Whistle {
                    who: if warm { 1 } else { 3 },
                    notes: [note, 0.0, 0.0, 0.0],
                    each: if warm { 0.3 } else { 0.18 },
                    vel: if warm { 0.7 } else { 0.4 },
                    pan: Self::pan(x),
                });
            }
            Event::Night { warm, of } => {
                self.count = Some((warm, of, self.game.now()));
                let all = warm >= of && of > 0;
                self.sound.hit(Hit::Strum {
                    chord: 0,
                    vel: if all { 1.0 } else { 0.5 },
                });
                if all {
                    self.sound.hit(Hit::Whistle {
                        who: 1,
                        notes: [degree(5), degree(7), degree(9), degree(10)],
                        each: 0.35,
                        vel: 0.85,
                        pan: -0.2,
                    });
                    self.sound.hit(Hit::Whistle {
                        who: 3,
                        notes: [degree(2), degree(4), degree(5), degree(7)],
                        each: 0.35,
                        vel: 0.7,
                        pan: 0.2,
                    });
                    ctx.feel(toy_kit::Haptic::Soft);
                }
            }
            _ => {}
        }
    }

    /// A new chamber at dawn: the band's chord and two whistles climbing together.
    fn opened_heard(&mut self, ctx: &mut Ctx, k: usize) {
        // timed from the dawn's moment, so a phone that heard it a little late draws it in step
        let late = (self.game.d() - day::OPENS).clamp(0.0, 3.0);
        self.opened = Some((k, self.game.now() - late));
        let pan = Self::pan(nest::chamber_x(k));
        self.sound.hit(Hit::Strum { chord: 0, vel: 1.0 });
        self.sound.hit(Hit::Whistle {
            who: 1,
            notes: [degree(5), degree(6), degree(7), degree(10)],
            each: 0.22,
            vel: 0.9,
            pan,
        });
        self.sound.hit(Hit::Whistle {
            who: 2,
            notes: [degree(4), degree(5), degree(7), degree(9)],
            each: 0.22,
            vel: 0.75,
            pan: -pan,
        });
        ctx.feel(toy_kit::Haptic::Soft);
    }

    fn genet_heard(&mut self, n: RaidNews) {
        match n {
            RaidNews::Came | RaidNews::Mobbed => {}
            RaidNews::Fell => {
                self.sound.hit(Hit::Strum { chord: 2, vel: 0.7 });
                self.sound.hit(Hit::Whistle {
                    who: 1,
                    notes: [degree(4), degree(7), degree(4), degree(9)],
                    each: 0.1,
                    vel: 0.8,
                    pan: 0.1,
                });
                if let Some(at) = self.game.genet.head() {
                    self.mark(at, 0, Kind::Burst);
                }
            }
            RaidNews::Raided(k) => {
                self.sound.hit(Hit::Whistle {
                    who: 3,
                    notes: [degree(2), degree(1), degree(0), degree(-2)],
                    each: 0.12,
                    vel: 0.6,
                    pan: Self::pan(nest::chamber_x(k as usize)),
                });
            }
        }
    }

    /// What the band reads: the vamp while the colony builds, the alarm while the genet is up.
    fn ears(&mut self, dt: f64) {
        let d = self.game.d();
        let genet = matches!(
            self.game.genet.phase,
            day::Phase::Climbing | day::Phase::AtDoor
        );
        self.busy = (self.busy * (-dt / 2.5).exp()).min(10.0);
        let (day_l, _, _) = day::light(d);
        let building = (day::BUILD_FROM..day::DUSK).contains(&d);
        // the band never stops: it plays on, thinner, while the genet is up, and softly through the night
        let vamp = if building {
            (0.45 + 0.08 * self.busy).min(0.85) * if genet { 0.6 } else { 1.0 }
        } else {
            0.32
        } * day_l
            + 0.32 * (1.0 - day_l);
        let e = &self.sound.ears;
        e.vamp.set(vamp as f32);
        e.alarm.set(if genet { 1.0 } else { 0.0 });
        e.chatter.set(if building {
            (0.3 + 0.1 * self.busy).min(1.0) as f32
        } else {
            0.0
        });
    }

    /// The stand's zoom: in on the nest while the night's count holds.
    fn zoom(&self) -> f64 {
        let d = self.game.d();
        let z = day::smooth((d - day::HOLD + 0.3) / 1.4)
            * (1.0 - day::smooth((d - day::HOLD_END + 1.2) / 1.6));
        1.0 + 0.32 * z
    }

    fn world_at(&self, e: &PointerEvent) -> [f64; 2] {
        self.view.world([e.x * self.ppp, e.y * self.ppp])
    }

    /// The next drawing, composed on the update's clock when a new exposure begins (twelve a second): the
    /// straws done since the last one baked into their layers' painters, the straws being inked, the sky's
    /// figures and everything over the tree, so the sheet shot is the same however often it is shown.
    fn compose(&mut self) {
        self.thatch.look(&self.game.nest, self.t, &self.game.fades);
        if self.thatch.full {
            for p in [&mut self.colony_p, &mut self.bold_p] {
                p.shapes_over.clear();
                p.shapes_add.clear();
            }
            self.thatch.draw_all(
                &mut self.colony_p,
                &mut self.bold_p,
                &self.view,
                self.t,
                &self.game.fades,
            );
            self.wipe = true;
        }
        self.thatch.bake_done(
            (&mut self.colony_p, &mut self.bold_p),
            &self.view,
            self.t,
            &self.game.fades,
        );
        for p in [&mut self.painter, &mut self.nib] {
            p.shapes_over.clear();
            p.shapes_add.clear();
        }
        self.thatch
            .ink_on(&mut self.painter, &self.view, self.t, &self.game.fades);
        // the figures are timed on the shared clock, so both phones draw the same drawing at once
        let now = self.game.now();
        let scene = Scene {
            game: &self.game,
            view: &self.view,
            t: if self.still {
                now
            } else {
                (now * DRAWINGS).floor() / DRAWINGS
            },
            marks: &self.marks,
            judged: &self.judged,
            count: self.count,
            opened: self.opened,
            boil: if self.still {
                0
            } else {
                (now * DRAWINGS).floor().rem_euclid(1.0e6) as u32 | 1
            },
        };
        picture::sky(&mut self.nib, &scene);
        picture::over(&mut self.painter, &scene);
        picture::count(&mut self.painter, &scene);
        self.composed = true;
    }

    fn draw_sheet(&mut self, ctx: &mut Ctx) {
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        if !self.base_drawn {
            let mut base = Painter::new(&ctx.gpu);
            scene::draw(&mut base, &self.view);
            base.render(
                &ctx.gpu,
                &mut enc,
                &self.base.view,
                self.base.size,
                Some([0.0; 4]),
            );
            self.base_drawn = true;
        }
        let clear = if self.wipe { Some([0.0; 4]) } else { None };
        if self.wipe || !self.colony_p.is_empty() {
            self.colony_p
                .render(&ctx.gpu, &mut enc, &self.nest.view, self.nest.size, clear);
        }
        if self.wipe || !self.bold_p.is_empty() {
            self.bold_p
                .render(&ctx.gpu, &mut enc, &self.bold.view, self.bold.size, clear);
        }
        self.wipe = false;
        self.nib.render(
            &ctx.gpu,
            &mut enc,
            &self.sheet.view,
            self.sheet.size,
            Some([0.0; 4]),
        );
        self.base.composite(&mut enc, &self.sheet.view);
        self.nest.composite(&mut enc, &self.sheet.view);
        self.bold.composite(&mut enc, &self.sheet.view);
        self.painter
            .render(&ctx.gpu, &mut enc, &self.sheet.view, self.sheet.size, None);
        ctx.gpu.queue.submit([enc.finish()]);
        self.composed = false;
    }

    fn layers(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp.max(0.5);
        self.base = Layer::new(&ctx.gpu, self.size);
        self.nest = Layer::new(&ctx.gpu, self.size);
        self.bold = Layer::new(&ctx.gpu, self.size);
        self.sheet = Layer::new(&ctx.gpu, self.size);
        self.camera = Backdrop::textured(&ctx.gpu, "weavers camera", CAMERA, &self.sheet.view);
        self.view = View::new(self.size[0] as f64, self.size[1] as f64, self.ppp);
        self.base_drawn = false;
        self.thatch.full = true;
        self.exposure = -1;
    }

    fn thin_place(&self) -> [f64; 2] {
        let n = &self.game.nest;
        let k = (0..nest::CHAMBERS)
            .filter(|&k| n.taken(k))
            .min_by(|&a, &b| n.insulation(a).total_cmp(&n.insulation(b)))
            .unwrap_or(4);
        let d = nest::door(k);
        [d[0], d[1] + 0.05]
    }

    fn points(&self, p: [f64; 2]) -> [f64; 2] {
        let q = self.view.px(p);
        [q[0] as f64 / self.ppp, q[1] as f64 / self.ppp]
    }
}

impl Toy for Weavers {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let sheet = Layer::new(&ctx.gpu, size);
        let camera = Backdrop::textured(&ctx.gpu, "weavers camera", CAMERA, &sheet.view);
        let ppp = ctx.ppp.max(0.5);
        Ok(Weavers {
            game: Game::new(),
            sound: Sound::default(),
            painter: Painter::new(&ctx.gpu),
            nib: Painter::new(&ctx.gpu),
            colony_p: Painter::new(&ctx.gpu),
            bold_p: Painter::new(&ctx.gpu),
            wipe: true,
            composed: false,
            base: Layer::new(&ctx.gpu, size),
            nest: Layer::new(&ctx.gpu, size),
            bold: Layer::new(&ctx.gpu, size),
            sheet,
            camera,
            view: View::new(size[0] as f64, size[1] as f64, ppp),
            thatch: Thatch::default(),
            base_drawn: false,
            marks: Vec::with_capacity(MARKS),
            judged: [Judged::default(); nest::CHAMBERS],
            count: None,
            opened: None,
            held: None,
            exposure: -1,
            t: 0.0,
            size,
            ppp,
            still: ctx.reduce_motion,
            busy: 0.0,
        })
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.camera.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.layers(ctx);
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        if !(e.x.is_finite() && e.y.is_finite()) {
            return;
        }
        let p = self.world_at(&e);
        match e.phase {
            Phase::Down => {
                if self.held.is_some() {
                    return;
                }
                self.game.tap(p, &mut ctx.together);
                self.held = Some((e.id, p, self.t + 0.8));
                ctx.haptic();
            }
            Phase::Move => {
                if let Some(h) = &mut self.held {
                    if h.0 == e.id {
                        h.1 = p;
                    }
                }
            }
            Phase::Up | Phase::Cancel => {
                if self.held.is_some_and(|h| h.0 == e.id) {
                    self.held = None;
                }
            }
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        let t = if t.is_finite() { t } else { self.t };
        let dt = if dt.is_finite() {
            dt.clamp(0.0, 0.5)
        } else {
            0.0
        };
        self.t = t;
        // a finger held on the nest keeps its weaver fetching
        if let Some((id, p, next)) = self.held {
            if t >= next {
                if self.game.building()
                    && self.game.nest.cell_at(p).is_some()
                    && !self.game.me.busy()
                {
                    self.game.tap(p, &mut ctx.together);
                }
                self.held = Some((id, p, t + 0.4));
            }
        }
        self.game.run(t, dt, &mut ctx.together);
        self.events(ctx);
        let now = self.game.now();
        let e = (now * DRAWINGS).floor() as i64;
        if e != self.exposure || self.still {
            self.exposure = e;
            self.compose();
        }
        self.ears(dt);
        self.marks.retain(|m| (0.0..1.0).contains(&(now - m.t0)));
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if self.composed || !self.base_drawn || self.wipe {
            self.draw_sheet(ctx);
        }
        let frame = if self.still {
            0.0
        } else {
            (self.t * 24.0).floor() % 10_000.0
        };
        let (day_l, dusk, night) = day::light(self.game.d());
        let horizon = self.view.px([0.0, 0.1])[1] as f64;
        let zoom = self.zoom();
        let cy = self.view.px(nest::CENTRE)[1] as f64;
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                frame as f32,
                day_l as f32,
                dusk as f32,
                night as f32,
                self.ppp as f32,
                horizon as f32,
                zoom as f32,
                cy as f32,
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

    fn together(&self) -> Option<Together> {
        Some(Together::new("weavers", MOST))
    }

    fn save(&self) -> Option<String> {
        Some(self.game.save())
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        self.game.restore(saved);
        self.thatch.full = true;
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let mut v = vec![
            ("nest".to_string(), self.points(self.thin_place())),
            (
                "middle".to_string(),
                self.points([0.0, nest::CENTRE[1] + 0.05]),
            ),
            ("sky".to_string(), self.points([0.32, 1.35])),
        ];
        if let Some(h) = self.game.genet.head() {
            v.push(("genet".to_string(), self.points(h)));
        }
        v
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let at = self.points(self.thin_place());
        let side = self.points([self.thin_place()[0] + 0.05, self.thin_place()[1] + 0.02]);
        Some(info::Demo::new(
            "Weavers thatching one nest. Tap where it is thin.",
            vec![
                info::Stroke::tap(0.6, at),
                info::Stroke::tap(2.4, side),
                info::Stroke::tap(4.2, at),
            ],
        ))
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&[
            "Sociable weavers share one nest, each pair a chamber of its own. Winter nights here freeze; thick thatch keeps them warm.",
            "Tap thin thatch to add a straw. Tap a genet to drive it off. After a night with every bird warm, a new pair moves in at dawn.",
            "The rules are above: what if the thatch held no heat?",
        ]))
    }

    fn style(&self) -> Option<info::Style> {
        Some(info::Style {
            name: "the drawtoons",
            maker: "Alpha Film Studio",
            place: "South Africa",
            year: 1947,
        })
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        museum()
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        toy_kit::switches::Switch::all(&game::RULES, &self.game.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.game.on.get_mut(i) {
            *o = on;
        }
    }
}

toy_kit::ios_shell!(Weavers);

/// The museum card (`Toy::museum`), free so a host reads it without opening the toy (Terra's wings).
pub fn museum() -> Vec<info::Exhibit> {
    use toy_kit::info::Exhibit;
    vec![
        Exhibit::look(
            "The drawtoons",
            "Denis Purchase and Alpha Film Studio, South Africa, from 1947",
            "Advertisements drawn under the camera: pencilled, rubbed back to faint guides, then inked a section at a time, shot at each pause.",
        ).at(28.05, -26.20)
        .see("Read the history", "https://wiredspace.wits.ac.za/items/e774a306-52f8-406c-9f27-2df84c231cdd"),
        Exhibit::sound(
            "Kwela",
            "South Africa's street music of the 1950s",
            "Led by the pennywhistle, cheap and easy to carry. Here each weaver is a pennywhistle.",
        ).at(28.05, -26.20)
        .see("Read about kwela", "https://en.wikipedia.org/wiki/Kwela"),
        Exhibit::real(
            "The large communal nests of sociable weavers",
            "Lowney, Bolopo, Krochuk and Thomson, Frontiers in Ecology and Evolution, 2020",
            "Cooler than the air in summer, warmer in winter, with up to eight birds roosting in a chamber.",
        ).here()
        .see("Read the paper", "https://www.frontiersin.org/journals/ecology-and-evolution/articles/10.3389/fevo.2020.570006/full"),
        Exhibit::place(
            "Kgalagadi Transfrontier Park",
            "The southern Kalahari, South Africa and Botswana",
            "Camelthorns grow in the dry beds of the Auob and the Nossob. Look up into them for the weavers' nests.",
        )
        .see("Read about the park", "https://en.wikipedia.org/wiki/Kgalagadi_Transfrontier_Park"),
    ]
}
