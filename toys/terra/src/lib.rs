//! Terra Incognita: the toy that holds the others (painting-company row 217). The whole Earth, turning
//! slowly, and on it a plain light of each toy's colour at the place where it is real (`doors`). Touch a
//! light: it stirs and rings, and its postcard rises with the toy already going in it, its name, its place
//! and one line (`card`). Touch the card: it grows until the toy is the whole screen (`rooms`). The Earth
//! mark, bottom left, shrinks the toy back into its card over the Earth where the reader was; a touch on
//! the Earth elsewhere, or a swipe down on the card, puts the card away. (Row 351, Nov 15 2026: the dive
//! through the Earth into each toy, its likenesses and windows, gave way to this, which a new toy needs
//! nothing for but its place, its colour and its words.)
//!
//! Only one toy is open at a time; putting its card away frees it, and a toy opened afresh starts as new.

mod atlas;
pub mod card;
mod card_words;
mod clock;
pub mod doors;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod dozen_tests;
mod earth;
mod find;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod find_tests;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod finger_tests;
mod flight;
mod halls;
mod keep;
mod mixer;
pub mod notes;
mod passage;
pub mod rooms;
#[cfg(test)]
mod scale_tests;
pub mod tally;
mod veil;
mod words;

use std::sync::Arc;
use toy_kit::info::{Demo, Rules};
use toy_kit::paint::Painter;
use toy_kit::sound::{pentatonic, Bells, Note};
use toy_kit::{Assets, Camera, Ctx, Globe, Label, MemoryAssets, Phase, PointerEvent, Synth, Toy};

use doors::Life;
use flight::{ease, Flight};
use rooms::{Room, Shared};
use veil::Veil;

pub use clock::first_land;

/// The Earth mark: bottom left, as the toy's own mark is bottom right (toy-kit info.rs).
fn earth_spot(points: [f64; 2]) -> [f64; 2] {
    let m = toy_kit::info::Info::mark_scale(points);
    [26.0 * m, points[1] - 34.0 * m]
}
const EARTH_REACH: f64 = 24.0;
/// The way back from a toy, in words (the screen reader's, the frame's back button).
const BACK: &str = "Back to the Earth";
/// The opening's zoom: on a tall phone the Earth a little wider than the screen, so its lights are large
/// (1.4, its height well inside); on a squarer screen (the iPad) the Earth just the screen's width, so no
/// light opens cut by the frame or hidden past it (painting-company row 246: at 1.4 the 13-inch iPad's
/// Earth ran off all four sides). The kit's disc radius is (short side / 2 - 14) x zoom.
pub fn opening_zoom(points: [f64; 2]) -> f64 {
    let (w, h) = (points[0].min(points[1]), points[0].max(points[1]));
    if points[0] > points[1] && w > 600.0 {
        // on its side (a laptop's browser, however wide; a landscape iPad): the whole Earth inside the
        // height, lights and all (a phone on its side keeps the phone's)
        return (w * 0.45) / (w / 2.0 - 14.0);
    }
    if h / w > 1.8 {
        return 1.4;
    }
    // (never under 1: a frame's first layout can be 0 by 0, and a zoom of 0 became the Earth's home)
    ((w * 0.53) / (w / 2.0 - 14.0).max(40.0)).clamp(1.0, 1.4)
}

enum State {
    /// The Earth and its lights, and a toy's card if one is up.
    Atlas,
    /// The card growing to the glass.
    Opening { t0: f64 },
    /// In the toy.
    Inside,
    /// The toy shrinking back into its card.
    Closing { t0: f64 },
}

/// A toy's card over the Earth: when it rose, and since when it has been going away.
#[derive(Clone, Copy)]
struct Up {
    t0: f64,
    gone: Option<f64>,
}

/// How far the card has risen at `t` (0 below the screen .. 1 at rest); under Reduce Motion it is up
/// or away at once, never sliding.
fn rise(card: Option<Up>, t: f64, reduce_motion: bool) -> f64 {
    let r = match card {
        Some(Up { gone: Some(_), .. }) if reduce_motion => 0.0,
        Some(Up { gone: Some(t1), .. }) => 1.0 - (t - t1) / card::RISE,
        Some(Up { t0, .. }) if !reduce_motion => (t - t0) / card::RISE,
        Some(_) => 1.0,
        None => 0.0,
    };
    r.clamp(0.0, 1.0)
}

/// Seconds after the last touch before the bare Earth is calm (`Toy::calm`): the hand's coast and the
/// lights' stir are over by then.
const CALM_AFTER: f64 = 2.0;

pub struct Terra {
    globe: Globe,
    painter: Painter,
    assets: Arc<dyn Assets>,
    life: Life,
    bells: Bells,
    /// The open toy's sound and its level, handed to the audio thread (`mixer::Sound`).
    room_sound: mixer::Sound,
    room: Option<Box<dyn Room>>,
    /// The held toy's readiness (`rooms::Warming`): when it came ready, if after its card rose, and a touch
    /// that asked to go in before.
    warming: rooms::Warming,
    /// The light whose toy is held (its card up, or open).
    door: usize,
    seen: std::collections::HashSet<usize>, // toys whose demo has played (kept: `keep.rs`), so it plays once ever
    /// The Earth's own demo has been seen, or a finger has touched it (kept): it plays once, on a first launch.
    introduced: bool,
    state: State,
    card: Option<Up>,
    /// When the last card rose, and a light touched since, sooner than `card::RAISE_GAP` after it, whose card
    /// rises once that time is up.
    raised: (f64, Option<usize>),
    flight: Option<Flight>,
    veil: Veil,
    t: f64,
    last_touch: f64,
    /// Fingers in a globe toy, and a two-finger pinch's start (their spread, the toy's zoom): pinched out
    /// past the whole Earth, the toy goes back into its card.
    inside_fingers: std::collections::HashMap<u64, [f64; 2]>,
    pinch: Option<(f64, f64)>,
    /// Fingers down on the Earth: where and when, and whether they moved or had company (a tap is alone, still and short).
    downs: std::collections::HashMap<u64, ([f64; 2], f64, bool)>,
    /// A finger on the card: where it went down and when.
    card_finger: Option<(u64, [f64; 2], f64)>,
    /// A finger on the Earth mark.
    earth_finger: Option<u64>,
    reduce_motion: bool,
    /// The reader's text size against the default (`Ctx::text_scale`): the card's words take more room.
    text: f64,
    /// A passage played by itself (`TERRA_PASSAGE=<toy id>`, set by the Simulator's check: sim.env):
    /// that toy's card a few seconds after launch, in, and out again; with the first frame's time.
    auto: Option<(usize, f64, u8)>,
    /// The idle turn's pace now, degrees a second (eased toward what the lights in view ask).
    drift: f64,
    /// A toy this phone's GPU could not make, and when (`atlas::refusal`: said for a moment).
    refused: Option<(&'static str, f64)>,
    /// The reader's reactions and times in each toy.
    tally: tally::Tallies,
    /// The tagline at the top of the Earth while it is left alone (`words::Taglines`).
    tagline: words::Taglines,
    /// A friend's gift from a link, for its toy once that is open and ready (passage.rs).
    gift: Option<toy_kit::gift::Gift>,
    /// A spin being stopped by a finger, to pick a toy (`find.rs`).
    catch: find::Catch,
}

impl Terra {
    fn strike(&self, degree: i32, amp: f32, pan: f32) {
        self.bells.strike(Note {
            freq: pentatonic(392.0, degree),
            amp,
            decay: 2.2,
            pan,
            bright: 0.9,
        });
    }

    /// How far the card is grown (0 a card .. 1 the glass), and how far risen (0 below the screen .. 1 at rest).
    fn growth(&self) -> (f64, f64) {
        let g = match self.state {
            State::Atlas => 0.0,
            // (each way quick at its start: the motion answers the touch that began it)
            State::Opening { t0 } => card::ease_out((self.t - t0) / self.grow_time(true)),
            State::Inside => 1.0,
            State::Closing { t0 } => 1.0 - card::ease_out((self.t - t0) / self.grow_time(false)),
        };
        (g, rise(self.card, self.t, self.reduce_motion))
    }

    /// The card is up and still on the Earth (risen, not going away).
    pub(crate) fn card_at_rest(&self, t: f64) -> bool {
        matches!(self.state, State::Atlas)
            && self.card.is_some_and(|c| c.gone.is_none())
            && rise(self.card, t, self.reduce_motion) >= 1.0
    }

    /// Seconds to grow into the toy (`opening`) or shrink out of it.
    fn grow_time(&self, opening: bool) -> f64 {
        match (self.reduce_motion, opening) {
            (true, _) => 0.2,
            (false, true) => card::GROW,
            (false, false) => card::SHRINK,
        }
    }

    /// The Earth with its lights (dimmed by `fade`).
    fn draw_atlas(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView, fade: f64) {
        self.globe.upload(&ctx.gpu);
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        {
            let mut rp = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("terra"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            // a wing's Earth covers the kit's whole screen once it has dissolved in: no need to draw beneath it
            if !self.life.halls.covers(self.t) {
                self.globe.draw(&mut rp);
            }
        }
        let (g, t, rm) = (&self.globe, self.t, self.reduce_motion);
        self.life.halls.draw(&ctx.gpu, &mut enc, g, t, rm, target);
        let chosen = self.card.map(|_| self.door);
        self.life.paint(
            &mut self.painter,
            &self.globe,
            self.t,
            ctx.ppp,
            fade,
            self.reduce_motion,
            chosen,
        );
        self.painter
            .render(&ctx.gpu, &mut enc, target, [ctx.width, ctx.height], None);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    /// The held toy in its card, grown `g` of the way to the glass.
    fn draw_card(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let (g, rise) = self.growth();
        let Some(r) = self.room.as_mut() else { return };
        let ready = r.ready();
        let view = self.veil.view(ctx);
        r.draw(view);
        // (a toy not yet ready shows its card's picture dark, of its colour; then fades in)
        let dark = self.warming.dark(ready, self.t);
        if dark > 0.0 {
            let tint = self.life.doors[self.door].tint;
            let (w, h) = (ctx.width as f32, ctx.height as f32);
            let ink = [tint[0] * 0.12, tint[1] * 0.12, tint[2] * 0.12, dark];
            self.painter.disc([w / 2.0, h / 2.0], w.hypot(h), 0.0, ink);
            let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
            self.painter
                .render(&ctx.gpu, &mut enc, view, [ctx.width, ctx.height], None);
            ctx.gpu.queue.submit([enc.finish()]);
        }
        let l = card::lay(
            ctx.points(),
            self.text,
            ctx.ppp,
            card::focus(self.life.doors[self.door].id),
            rise,
            g,
            1.0,
        );
        self.veil.lay(ctx, target, &l);
    }
}

impl Toy for Terra {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        // the data shared with every toy Terra opens
        let assets: Arc<dyn Assets> = Arc::from(std::mem::replace(
            &mut ctx.assets,
            Box::new(MemoryAssets(Default::default())),
        ));
        ctx.assets = Box::new(Shared(assets.clone()));
        let month = clock::this_month();
        let mut globe = Globe::new(
            &ctx.gpu,
            assets.as_ref(),
            ctx.width,
            ctx.height,
            ctx.ppp,
            month,
        )?;
        // (no rivers: their ink over the whole Earth read as a little creepy, Nov 13; the kit's
        // `with_rivers` brings them back)
        // over the Atlantic's west: the Americas' lights and Europe's in view, the Pacific's coming round
        globe.camera = Camera::new(-66.0, 20.0, opening_zoom(ctx.points()));
        // the Earth by day on the night's page, as from space (Nov 30: the paper was the generic look)
        globe.page = 1.0;
        // (an opening under the whole-screen Earth stays there: the hand's coast would ease it up to 1)
        globe.hand.rest_zoom = globe.camera.zoom.min(1.0);
        globe.set_home();
        // a hard fling spins the Earth on, for a finger to stop it (`find.rs`)
        globe.hand.free_spin = true;
        let mut life = Life::new();
        let [w, h] = ctx.points();
        life.beckon = life.nearest(&globe, [w / 2.0, h / 2.0]);
        Ok(Terra {
            globe,
            painter: Painter::new(&ctx.gpu),
            assets,
            life,
            bells: Bells::new(),
            room_sound: mixer::Sound::default(),
            room: None,
            refused: None,
            warming: Default::default(),
            door: 0,
            seen: Default::default(),
            introduced: false,
            state: State::Atlas,
            card: None,
            raised: (f64::NEG_INFINITY, None),
            flight: None,
            veil: Veil::new(ctx),
            t: 0.0,
            last_touch: -100.0,
            downs: Default::default(),
            card_finger: None,
            earth_finger: None,
            inside_fingers: Default::default(),
            pinch: None,
            reduce_motion: ctx.reduce_motion,
            text: ctx.text_scale,
            auto: std::env::var("TERRA_PASSAGE")
                .ok()
                .and_then(|id| rooms::life_index(&id))
                .map(|i| (i, f64::NAN, 0)),
            drift: 1.6,
            tally: Default::default(),
            tagline: Default::default(),
            gift: None,
            catch: Default::default(),
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.globe.resize(ctx.width, ctx.height, ctx.ppp);
        if let Some(r) = self.room.as_mut() {
            r.resize(ctx.width, ctx.height, ctx.ppp);
        }
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        if matches!(e.phase, Phase::Down) {
            self.introduced = true;
        }
        match self.state {
            State::Atlas => self.atlas_pointer(ctx, e),
            State::Inside => {
                // the Earth mark is Terra's (unless the frame's back button is it); everything else is the toy's
                if !ctx.native_chrome && self.earth_mark_pointer(ctx, &e) {
                    return;
                }
                // (every toy's fingers are kept, globe or not, so leaving lets go of them all)
                let out = self.pinched_out(&e);
                if let Some(r) = self.room.as_mut() {
                    r.pointer(e);
                }
                if out {
                    self.tally.left = Some(toy_kit::play::Left::Pinch);
                    self.leave(ctx, e.t);
                }
            }
            // a touch while the toy shrinks away is the Earth's at once: the shrink isn't waited for
            State::Closing { .. } if matches!(e.phase, Phase::Down) => {
                self.state = State::Atlas;
                self.tally.closed(toy_kit::wall_clock());
                self.last_touch = e.t;
                self.atlas_pointer(ctx, e);
            }
            State::Opening { .. } | State::Closing { .. } => self.last_touch = e.t,
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t;
        if ctx.take_first_shown() && self.inside() {
            self.seen.insert(self.door);
        }
        self.tally
            .notes
            .step(toy_kit::wall_clock(), self.introduced);
        self.auto_step(ctx, t);
        self.hand_gift();
        let held = self.globe.camera;
        self.globe.update(&ctx.gpu, self.assets.as_ref(), t, dt);
        if !matches!(self.state, State::Atlas) {
            self.globe.camera = held;
        }
        self.life.update(t, dt);
        self.halls_step(t);
        self.warm_room(t, false);
        self.raise_held_card(ctx, t);
        if let Some(r) = self.room.as_mut() {
            r.sense(ctx.sensors);
            // (the line to friends is Terra's, the frame's: lent to the toy for its update)
            ctx.together.lend(r.line());
            r.update(t);
            ctx.together.lend(r.line());
        }
        match self.state {
            State::Atlas => self.atlas_step(ctx, t, dt),
            State::Opening { t0 } => {
                if t - t0 >= self.grow_time(true) {
                    self.settle_inside(ctx);
                }
            }
            State::Inside => {
                let (id, clock) = (self.life.doors[self.door].id, toy_kit::wall_clock());
                if self.tally.open_now().is_none() {
                    self.tally.resume(id, clock);
                }
                self.tally.step(clock);
            }
            State::Closing { t0 } => {
                if t - t0 >= self.grow_time(false) {
                    self.state = State::Atlas;
                    self.tally.closed(toy_kit::wall_clock());
                    self.last_touch = t;
                }
            }
        }
        let (g, rise) = self.growth();
        let level = if self.room.is_some() {
            0.35 * rise + 0.65 * g
        } else {
            0.0
        };
        self.room_sound.level(level as f32);
        self.room_sound.tidy();
        if let Some(r) = self.room.as_mut() {
            for h in r.take_haptics() {
                ctx.feel(h);
            }
            for m in r.take_moments() {
                ctx.moment(m);
            }
        }
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let (g, _) = self.growth();
        match self.state {
            State::Inside => {
                if let Some(r) = self.room.as_mut() {
                    r.draw(target);
                }
                if !ctx.native_chrome {
                    self.draw_earth_mark(ctx, target, 1.0);
                }
            }
            _ => {
                self.draw_atlas(ctx, target, 1.0 - 0.5 * g);
                if self.card.is_some() {
                    self.draw_card(ctx, target);
                }
                if g > 0.0 && !ctx.native_chrome {
                    self.draw_earth_mark(ctx, target, ease((g - 0.6) / 0.4) as f32);
                }
            }
        }
    }

    fn shaken(&mut self, _ctx: &mut Ctx) {
        // a shake is the open toy's (Frost sweeps its window clear); on the Earth, nothing
        if matches!(self.state, State::Inside) {
            if let Some(r) = self.room.as_mut() {
                r.shaken();
            }
        }
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(Box::new(self.room_sound.mixer(self.bells.synth())))
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.reduce_motion = ctx.reduce_motion;
        self.text = ctx.text_scale;
        self.globe.hand.reduce_motion = ctx.reduce_motion;
        if let Some(r) = self.room.as_mut() {
            r.settings(ctx.night, ctx.reduce_motion);
        }
    }

    fn save(&self) -> Option<String> {
        self.saved()
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        self.take_back(saved);
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        if self.inside() {
            let mut a = self.room.as_ref().map(|r| r.anchors()).unwrap_or_default();
            a.push(("earth".into(), earth_spot(self.globe_points())));
            return a;
        }
        // each toy's light by its id (a gathered one's at its gathering; one under the card is out of
        // reach), and the card
        let pts = self.globe_points();
        let up = self.card.is_some_and(|c| c.gone.is_none());
        let mut a: Vec<(String, [f64; 2])> = self
            .life
            .shown(&self.globe)
            .into_iter()
            .filter(|s| s.facing > 0.35 && !(up && card::on_card(pts, self.text, s.at)))
            .flat_map(|s| {
                s.doors
                    .iter()
                    .map(|&i| (self.life.doors[i].id.to_string(), s.at))
                    .collect::<Vec<_>>()
            })
            .collect();
        if up {
            let p = card::shape(pts, self.text).pic;
            a.push(("card".into(), [(p[0] + p[2]) / 2.0, (p[1] + p[3]) / 2.0]));
        }
        a
    }

    fn project(&self, lonlat: [f64; 2]) -> Option<[f64; 2]> {
        if self.inside() {
            return self.room.as_ref().and_then(|r| r.project(lonlat));
        }
        self.globe.point(lonlat)
    }

    fn demo(&self, ctx: &Ctx) -> Option<Demo> {
        if self.inside() {
            return self.room.as_ref().and_then(|r| r.demo());
        }
        // on a first launch only, until the first touch: a fingertip touches the light nearest the middle (the
        // bare Earth has no mark after that, and a raised card is a preview, not a place with a sheet of its own)
        if self.introduced || self.card.is_some() {
            return None;
        }
        let [w, h] = ctx.points();
        let at = self
            .life
            .nearest(&self.globe, [w / 2.0, h / 2.0])
            .map(|i| self.life.spot(&self.globe, i).0)
            .unwrap_or([w / 2.0, h / 2.0]);
        Some(words::earth_demo(at))
    }

    fn label(&self, ctx: &Ctx) -> Option<Label> {
        if matches!(self.state, State::Inside) || self.room.is_none() {
            return None;
        }
        self.card?;
        let (g, rise) = self.growth();
        let s = card::shape(ctx.points(), self.text);
        let dy = (1.0 - ease(rise)) * (ctx.points()[1] - s.card[1] + 24.0);
        Some(Label {
            at: [
                s.words[0],
                s.words[1] + dy,
                s.words[2] - s.words[0],
                s.words[3] - s.words[1],
            ],
            alpha: (1.0 - ease(g / 0.25)) * ease((rise - 0.5) / 0.5),
            // (white on the card's dark glass)
            dark: false,
            lines: self.life.words(self.door).map(String::from).to_vec(),
        })
    }

    fn buttons(&self, ctx: &Ctx) -> Vec<(String, [f64; 2])> {
        if self.inside() {
            // (where the frame draws its own back button, it offers it itself: `back`)
            if ctx.native_chrome {
                return Vec::new();
            }
            return vec![(BACK.into(), earth_spot(ctx.points()))];
        }
        self.button_list(ctx)
            .into_iter()
            .map(|(l, p, _)| (l, p))
            .collect()
    }

    fn press(&mut self, ctx: &mut Ctx, i: usize, t: f64) {
        if self.inside() {
            match self.state {
                State::Inside => self.leave(ctx, t),
                State::Opening { .. } => self.turn_back(t),
                _ => {}
            }
            return;
        }
        if let Some((_, _, what)) = self.button_list(ctx).get(i).cloned() {
            match what {
                None => self.open_card(t),
                Some(d) => {
                    self.tally.notes.found = toy_kit::play::Found::Reader;
                    self.raise_card(ctx, d, t)
                }
            }
        }
    }

    fn origins(&self) -> Option<Rules> {
        self.held_origins()
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        self.held_museum()
    }

    fn about(&self, _ctx: &Ctx) -> Option<toy_kit::About> {
        // the toy whose card is up or open; on the bare Earth, nothing
        self.room.as_ref()?;
        let d = &self.life.doors[self.door];
        Some(toy_kit::About {
            name: d.name.into(),
            place: d.place.into(),
            line: d.line.into(),
        })
    }

    fn back(&self, _ctx: &Ctx) -> Option<String> {
        match self.state {
            State::Inside | State::Opening { .. } => Some(BACK.into()),
            // a card up on the Earth: back puts it away (Android's back gesture)
            State::Atlas if self.card.is_some_and(|c| c.gone.is_none()) => {
                Some("Put the card away".into())
            }
            _ => None,
        }
    }

    fn back_shown(&self, _ctx: &Ctx) -> bool {
        // a card over the Earth is put away by a swipe, a touch on the Earth or the system's back gesture; a
        // back button there would say there is a screen behind the Earth
        self.inside()
    }

    fn go_back(&mut self, ctx: &mut Ctx, t: f64) {
        match self.state {
            State::Inside => self.leave(ctx, t),
            State::Opening { .. } => self.turn_back(t),
            State::Atlas => self.put_card_away(t),
            State::Closing { .. } => {}
        }
    }

    fn reaction(&self) -> Option<toy_kit::Reaction> {
        matches!(self.state, State::Inside)
            .then(|| self.tally.reaction(self.life.doors[self.door].id))
    }

    fn together(&self) -> Option<toy_kit::together::Together> {
        matches!(self.state, State::Inside)
            .then(|| self.room.as_ref().and_then(|r| r.together()))
            .flatten()
    }

    fn halls(&self) -> Option<toy_kit::chrome::Halls> {
        self.halls_offer()
    }

    fn hall(&mut self, kind: toy_kit::info::Kind) {
        self.go_hall(kind);
    }

    fn react(&mut self, r: toy_kit::Reaction) {
        if matches!(self.state, State::Inside) {
            self.tally.react(self.life.doors[self.door].id, r);
            self.life.keep(&self.tally);
        }
    }

    fn take_visits(&mut self) -> Vec<toy_kit::chrome::Visit> {
        let v = self.tally.take();
        // (a passage the Simulator's check plays is no reader's: nothing of it is sent)
        if std::env::var_os("TERRA_PASSAGE").is_some() {
            return Vec::new();
        }
        v
    }

    fn take_notes(&mut self) -> Vec<toy_kit::play::Note> {
        let n = self.tally.take_notes();
        if std::env::var_os("TERRA_PASSAGE").is_some() {
            return Vec::new();
        }
        n
    }

    fn paused(&mut self) {
        self.tally.away(toy_kit::wall_clock());
    }

    fn calm(&self) -> bool {
        // the bare Earth left alone: its slow turn (a few degrees a second, under a point a frame at 60), the
        // lights' glints and the tagline's fade read the same at 60 frames as at 120; a finger, a fling, a flight
        // or a card's rise want every frame, and a toy (open, or live in its card) is its own
        matches!(self.state, State::Atlas)
            && self.room.is_none()
            && self.card.is_none()
            && self.flight.is_none()
            && self.downs.is_empty()
            && !self.globe.hand.busy()
            && self.t - self.last_touch > CALM_AFTER
    }

    fn take_share(&mut self) -> Option<toy_kit::gift::Share> {
        self.inside()
            .then(|| self.room.as_mut()?.take_share())
            .flatten()
    }

    fn received(&mut self, ctx: &mut Ctx, gift: toy_kit::gift::Gift) -> bool {
        self.open_gift(ctx, gift)
    }

    fn senses(&self) -> toy_kit::Senses {
        // the held toy's, while its card is up (live) or it is open; on the bare Earth none (a shake there is
        // nobody's)
        match &self.room {
            Some(r) => r.senses(),
            None => toy_kit::Senses {
                shake: false,
                ..Default::default()
            },
        }
    }

    fn style(&self) -> Option<toy_kit::info::Style> {
        self.inside()
            .then(|| self.room.as_ref().and_then(|r| r.style()))
            .flatten()
    }

    fn notice(&self) -> Option<String> {
        self.refusal()
    }

    fn title(&self) -> Option<String> {
        // the open toy's quiet line (The Quake's quake, Screw's song); on the Earth left alone, a tagline
        if matches!(self.state, State::Atlas) {
            return self.earth_line().map(str::to_owned);
        }
        self.inside()
            .then(|| self.room.as_ref().and_then(|r| r.title()))
            .flatten()
    }

    fn switches(&self) -> Vec<toy_kit::switches::Switch> {
        self.held_switches()
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        self.set_held_switch(i, on);
    }

    fn info_at_start(&self) -> bool {
        // the Earth's demo, by itself, on a first launch (no save, or one from before the first touch)
        !self.introduced
    }

    fn card_at_top(&self, _ctx: &Ctx) -> bool {
        if !self.inside() {
            // a toy's card up over the Earth: the sheet hangs from the top, clear of it, not over it
            return self.card.is_some_and(|c| c.gone.is_none());
        }
        self.room.as_ref().is_some_and(|r| r.card_at_top())
    }

    fn rules(&self) -> Option<Rules> {
        // the open toy's; on the Earth, with or without a card up, none
        self.inside()
            .then(|| self.room.as_ref().and_then(|r| r.rules()))
            .flatten()
    }
}

impl Terra {
    fn globe_points(&self) -> [f64; 2] {
        let d = self.globe.view();
        [d.width as f64 / d.ppp, d.height as f64 / d.ppp]
    }
}

toy_kit::ios_shell!(host Terra);
