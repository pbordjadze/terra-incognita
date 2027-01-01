//! Flying Fish (a working title): off Speightstown, Barbados, a flying fish runs from a dolphinfish under
//! the sea and a frigatebird over it. Hold and its tail sculls on the surface (it taxis); let go and it
//! glides; hold again as it comes down and its tail drops in and it flies on, faster from a crest (a hit:
//! the world holds a beat, `marks.rs`); hold while the frigatebird stoops and the fish drops to the water.
//! The run is counted by the fishermen's floats it passes and a string of pennants across the card; a day
//! boat rides at the best run's distance. Before a touch the fish plays by itself (`pilot.rs`).
//!
//! It is painted as the first films of ICAIC's animation department were (Havana, 1960; Jesús de Armas'
//! *El Maná*, in the manner of UPA's flat graphic design): flat gouache on cels over a painted card,
//! the colour laid a little off the ink as on a poster, the cels redrawn twelve times a second while the
//! card slides under them on every frame (`paint.rs`, `figures.rs`), shot on a rostrum and printed on 1960
//! colour stock (`camera.wgsl`). The sound is a small son band on the optical track (`sound.rs`).

pub mod cel;
pub mod crests;
pub mod figures;
pub mod game;
pub mod marks;
pub mod paint;
pub mod palette;
pub mod pilot;
pub mod sea;
pub mod sound;
pub mod town;
mod words;
pub use words::museum;

use figures::{FishPose, Hold};
use game::{By, Event, Game, State, Wing};
use paint::{Cast, Picture, View};
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::layer::Layer;
use toy_kit::{Ctx, Haptic, Phase, PointerEvent, Synth, Toy};

/// Where it is: the sea off Speightstown, Barbados (lon, lat).
pub const PLACE: (f64, f64) = (-59.65, 13.25);

/// Frames a second the camera shoots, and drawings a second (on twos).
const FRAMES: f64 = 24.0;
const DRAWINGS: f64 = 12.0;

/// Seconds after the catch: the pull back to show the run begins, and ends; then, untouched, it plays itself.
const PULL_FROM: f64 = 1.1;
const PULL_TO: f64 = 2.8;
const IDLE: f64 = 7.5;

/// The held beat after a crest's touch and after a catch (seconds): the world stops, so it lands.
const HOLD_CREST: f64 = 0.13;
const HOLD_CATCH: f64 = 0.45;

const CAMERA: &str = include_str!("camera.wgsl");
const MAX_WAKE: usize = 48;
/// The most fingers held at once that are kept track of (a hand and a half).
const MAX_FINGERS: usize = 8;

/// The fingers down now, by id: the fish is held while any is, so a second thumb put down and the first
/// lifted keeps it held.
#[derive(Default)]
struct Fingers(Vec<u64>);

impl Fingers {
    /// A finger comes down: true if it is new and the only one.
    fn down(&mut self, id: u64) -> bool {
        if self.0.contains(&id) || self.0.len() >= MAX_FINGERS {
            return false;
        }
        self.0.push(id);
        self.0.len() == 1
    }
    fn up(&mut self, id: u64) {
        self.0.retain(|&f| f != id);
    }
    fn any(&self) -> bool {
        !self.0.is_empty()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Mode {
    /// the fish plays by itself
    Show,
    /// a reader plays
    Play,
}

pub struct FlyingFish {
    game: Game,
    pilot: pilot::Pilot,
    mode: Mode,
    fingers: Fingers,
    sound: sound::Sound,
    cels: cel::Cels,
    sheet: cel::Sheet,
    layer: Layer,
    camera: Backdrop,
    buf: Vec<[f32; 2]>,
    wake: Vec<(f64, f64)>,
    cast: Cast,
    /// the camera's x (m), where across the picture the fish sits (0..1), and how far it has pulled back
    /// (1: in close)
    cam: f64,
    anchor: f64,
    zoom: f64,
    /// the frame and drawing on the sheet now
    frame: i64,
    drawn: Option<i64>,
    drawing: i64,
    t: f64,
    size: [u32; 2],
    ppp: f64,
    still: bool,
    /// the catch's moment, for the mouth's snap
    took: f64,
    /// the held beat left (s), when the tail last touched (and how hard: 1 on a crest) and when a float
    /// was last passed
    freeze: f64,
    touched: f64,
    touch_k: f32,
    float_at: f64,
    /// the rostrum knocked by a hit: the stack's jolt, dying away
    jolt: f64,
    /// a hit since the last drawing: draw it now, not at the next twelfth
    fresh: bool,
    log_events: bool,
}

impl FlyingFish {
    /// Pixels a metre in close, for this screen.
    fn base_scale(&self) -> f64 {
        let (w, h) = (self.size[0] as f64, self.size[1] as f64);
        (w / 10.0).min(h / 19.5)
    }

    fn view(&self) -> View {
        let (w, h) = (self.size[0] as f32, self.size[1] as f32);
        let s0 = self.base_scale() as f32;
        // the sea's line a little above the middle, the horizon a third of the way down: the sky holds the
        // pennants, the sun and the bird; the deep holds the dolphinfish following below
        let y0 = h * 0.49;
        View {
            cam: self.cam,
            anchor: w * self.anchor as f32,
            s: s0 * self.zoom as f32,
            y0,
            horizon: y0 - 2.9 * s0,
            deep: y0 + 3.3 * s0,
            w,
            h,
            ppp: self.ppp as f32,
            off: [2.4 * self.ppp as f32, 1.8 * self.ppp as f32],
        }
    }

    /// Where the camera wants to be: on the fish, or pulled back over the whole run once it is over.
    fn aim_camera(&mut self, dt: f64) {
        let g = &self.game;
        let over = g.over.unwrap_or(0.0);
        let u = ((over - PULL_FROM) / (PULL_TO - PULL_FROM)).clamp(0.0, 1.0);
        let u = u * u * (3.0 - 2.0 * u);
        let w_m = self.size[0] as f64 / self.base_scale();
        let near = g.fish.x;
        let run = (g.fish.x - g.start).max(1.0) + 16.0;
        let zoom_end = (w_m / run).min(1.0);
        self.zoom = 1.0 + (zoom_end - 1.0) * u;
        // the fish sits further right while the dolphinfish is close behind it, so both are in the picture
        let gap = (g.fish.x - g.mahi.x).max(0.0);
        // (but never so far that the crests coming can't be seen ahead of it)
        let room = (0.1 + (gap + 1.0) * w_m.recip()).clamp(0.42, 0.6);
        let room = if g.on[game::MAHI] { room } else { 0.42 };
        self.anchor += (room - self.anchor) * (dt * 1.5).min(1.0);
        // pulled back, the run's middle sits in the picture's middle
        let mid = g.start - 6.0 + run * 0.5;
        let s = self.base_scale() * self.zoom;
        let anchor = self.size[0] as f64 * self.anchor;
        let far = mid - (self.size[0] as f64 * 0.5 - anchor) / s;
        let want = near + (far - near) * u;
        if g.over.is_some() && u <= 0.0 {
            // the catch: the camera eases after it
            self.cam += (want - self.cam) * (dt * 4.0).min(1.0);
        } else {
            self.cam = want;
        }
    }

    /// The animals as the next drawing shows them.
    fn cast_now(&self) -> Cast {
        let g = &self.game;
        let f = &g.fish;
        let flip = if self.drawing % 2 == 0 { 1.0 } else { -1.0 };
        let (spread, pitch, beat) = match f.state {
            State::Swim => (
                0.0,
                0.06 * (f.beat * 1.3).sin() as f32,
                (f.beat * 2.0).sin() as f32,
            ),
            State::Taxi { .. } => (0.7, 0.2, flip),
            State::Glide => (1.0, (f.vy.atan2(f.vx) as f32).clamp(-0.45, 0.45), 0.0),
            State::Caught(By::Bird) => (0.3, -1.2, flip),
            State::Caught(By::Mahi) => (0.2, 0.4, flip),
        };
        let swallowed =
            matches!(f.state, State::Caught(By::Mahi)) && self.t - self.took > HOLD_CATCH + 0.25;
        // a touch squashes it flat for the held beat, then it springs off stretched
        let since = self.t - self.touched;
        let squash = if since < HOLD_CREST {
            0.32 * self.touch_k
        } else if since < HOLD_CREST + 0.3 {
            let u = ((since - HOLD_CREST) / 0.3) as f32;
            -0.18 * self.touch_k * (1.0 - u)
        } else {
            0.0
        };
        let m = &g.mahi;
        let lunging = m.lunge.is_some();
        let open = if lunging {
            1.0
        } else if matches!(f.state, State::Caught(By::Mahi)) {
            (1.0 - (self.t - self.took - HOLD_CATCH) / 0.25).clamp(0.0, 1.0) as f32
        } else {
            0.15
        };
        let mahi_pitch = if matches!(f.state, State::Caught(By::Mahi)) {
            let o = g.over.unwrap_or(0.0);
            (0.9 * (o * 3.0).min(std::f64::consts::PI).cos()) as f32 * 0.6
        } else if lunging {
            0.25
        } else {
            0.0
        };
        let b = &g.bird;
        let (hold, bird_pitch) = match b.wing {
            _ if !g.on[game::BIRD] && b.wing == Wing::Soar => (None, 0.0),
            Wing::Soar | Wing::Climb { .. } => (
                Some(Hold::Spread((b.beat * std::f64::consts::TAU).sin() as f32)),
                0.0,
            ),
            Wing::Fold { t } => (Some(Hold::Folding((t / 0.5) as f32)), -0.2),
            Wing::Stoop { from, to, .. } => (
                Some(Hold::Swept),
                ((to[1] - from[1]).atan2(to[0] - from[0]) as f32).clamp(-1.3, 0.0),
            ),
        };
        let murk = ((g.sea.height(m.x, g.t) - 1.3 - m.y) / game::MAHI_DEEP).clamp(0.0, 1.0) as f32;
        Cast {
            fish: [f.x - self.cam, f.y],
            fish_pitch: pitch,
            fish_pose: FishPose {
                spread,
                beat,
                tip: f.tip as f32,
            },
            fish_shown: !swallowed,
            fish_squash: squash,
            mahi: [m.x - self.cam, m.y],
            mahi_pitch,
            mahi_open: open,
            mahi_beat: (m.beat * std::f64::consts::TAU).sin() as f32,
            mahi_murk: murk,
            bird: [b.x - self.cam, b.y],
            bird_pitch,
            bird_hold: hold,
        }
    }

    fn draw_sheet(&mut self, ctx: &mut Ctx) {
        let view = self.view();
        let mut cast = self.cast;
        // the cels were placed against the camera of their drawing: the pan moves on under them
        for p in [&mut cast.fish, &mut cast.mahi, &mut cast.bird] {
            p[0] += self.cam;
        }
        let pic = Picture {
            view,
            cast,
            sea: &self.game.sea,
            t: self.game.t,
            start: self.game.start,
            best: self.game.mark,
            floats: self.game.floats,
            float_age: self.t - self.float_at,
            passed_best: self.game.passed_best,
            splashes: &self.game.splashes,
            wake: &self.wake,
            drawing: self.drawing as u64,
        };
        paint::draw(&mut self.sheet, &pic, &mut self.buf);
        self.cels.upload(&ctx.gpu, &self.sheet.v);
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        let c = palette::CARD;
        self.cels.render(
            &ctx.gpu,
            &mut enc,
            &self.layer.view,
            self.layer.size,
            [c[0] as f64, c[1] as f64, c[2] as f64],
        );
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn start_round(&mut self) {
        self.game.counts = self.mode == Mode::Play;
        self.game.reset();
        self.freeze = 0.0;
        self.cam = self.game.fish.x;
        self.zoom = 1.0;
        self.wake.clear();
        self.drawn = None;
        self.sound.hit(sound::Hit::Start);
    }

    /// What one event sounds and feels like, and what it does to the picture.
    fn answer(&mut self, e: Event) -> (Option<sound::Hit>, Option<Haptic>) {
        match e {
            Event::Again { crest, .. } => {
                self.touched = self.t;
                self.touch_k = if crest { 1.0 } else { 0.4 };
                self.fresh = true;
                if crest {
                    self.freeze = HOLD_CREST;
                    self.jolt = 1.0;
                }
                (
                    Some(sound::Hit::Again { crest }),
                    Some(if crest { Haptic::Firm } else { Haptic::Tick }),
                )
            }
            Event::Splash { v } => {
                self.fresh = true;
                (Some(sound::Hit::Splash { v: v as f32 }), Some(Haptic::Soft))
            }
            Event::Tired => (Some(sound::Hit::Splash { v: 6.0 }), Some(Haptic::Soft)),
            // (the band stops: the round is over)
            Event::Dived => (None, Some(Haptic::Soft)),
            Event::Launch { .. } => (Some(sound::Hit::Launch), None),
            Event::Float { n } => {
                self.float_at = self.t;
                (Some(sound::Hit::Float { n }), Some(Haptic::Tick))
            }
            Event::Best => (Some(sound::Hit::Best), Some(Haptic::Firm)),
            Event::Fold => (Some(sound::Hit::Fold), None),
            Event::Missed => (Some(sound::Hit::Missed), None),
            Event::Lunge => (Some(sound::Hit::Lunge), Some(Haptic::Soft)),
            Event::Caught(by) => {
                self.took = self.t;
                self.freeze = HOLD_CATCH;
                self.jolt = 1.6;
                self.fresh = true;
                let h = match by {
                    By::Mahi => sound::Hit::TakenBelow,
                    By::Bird => sound::Hit::TakenAbove,
                };
                (Some(h), Some(Haptic::Thud))
            }
            Event::Taxi => (None, None),
        }
    }

    /// The step's events: heard at once, and felt when a reader plays.
    fn events(&mut self, ctx: &mut Ctx) {
        let play = self.mode == Mode::Play;
        let events = std::mem::take(&mut self.game.events);
        if self.log_events {
            // (for timing a plan's touches: FLYINGFISH_EVENTS=1 prints each event with its time)
            for e in &events {
                eprintln!("{:7.2} {:?} {e:?}", self.t, self.mode);
            }
        }
        for e in &events {
            let (hit, feel) = self.answer(*e);
            if let Some(h) = hit {
                self.sound.hit(h);
            }
            if let (true, Some(f)) = (play, feel) {
                ctx.feel(f);
            }
        }
        self.game.events = events;
        self.game.events.clear();
    }

    fn hear(&self) {
        let f = &self.game.fish;
        let taxi = if matches!(f.state, State::Taxi { .. }) {
            (50.0 + f.vx) as f32
        } else {
            0.0
        };
        let glide = if f.state == State::Glide {
            self.game.above() as f32
        } else {
            -1.0
        };
        self.sound
            .hear(taxi, glide, self.game.chain, self.game.over.is_none());
    }

    /// The next drawing when its twelfth comes (or at once after a hit), and the next frame.
    fn redraw(&mut self, t: f64) {
        let rate = if self.still { DRAWINGS / 2.0 } else { DRAWINGS };
        let d = (t * rate).floor() as i64;
        if d != self.drawing || self.fresh {
            self.drawing = d;
            self.cast = self.cast_now();
        }
        let fr = (t * if self.still { DRAWINGS / 2.0 } else { FRAMES }).floor() as i64;
        if fr != self.frame || self.fresh {
            self.frame = fr;
            self.drawn = None;
        }
        self.fresh = false;
    }

    fn center_pt(&self) -> [f64; 2] {
        [
            self.size[0] as f64 * 0.5 / self.ppp,
            self.size[1] as f64 * 0.55 / self.ppp,
        ]
    }
}

impl Toy for FlyingFish {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let size = [ctx.width.max(1), ctx.height.max(1)];
        let layer = Layer::new(&ctx.gpu, size);
        let camera = Backdrop::textured(&ctx.gpu, "flyingfish camera", CAMERA, &layer.view);
        let mut game = Game::new(7);
        let mut pilot = pilot::Pilot::new(7);
        // it opens with the chase already under way: the fish up and flying
        for _ in 0..90 {
            let h = pilot.held(&game, 1.0 / 60.0);
            game.step(1.0 / 60.0, h);
        }
        game.events.clear();
        let cam = game.fish.x;
        Ok(FlyingFish {
            game,
            pilot,
            mode: Mode::Show,
            fingers: Fingers::default(),
            sound: sound::Sound::default(),
            cels: cel::Cels::new(&ctx.gpu),
            sheet: cel::Sheet::default(),
            layer,
            camera,
            buf: Vec::with_capacity(64),
            wake: Vec::with_capacity(MAX_WAKE),
            cast: Cast::default(),
            cam,
            anchor: 0.5,
            zoom: 1.0,
            frame: -1,
            drawn: None,
            drawing: -1,
            t: 0.0,
            size,
            ppp: ctx.ppp,
            still: ctx.reduce_motion,
            took: -10.0,
            freeze: 0.0,
            touched: -10.0,
            touch_k: 0.0,
            float_at: -10.0,
            jolt: 0.0,
            fresh: false,
            log_events: cfg!(not(target_arch = "wasm32"))
                && std::env::var_os("FLYINGFISH_EVENTS").is_some(),
        })
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.camera.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width.max(1), ctx.height.max(1)];
        self.ppp = ctx.ppp;
        self.layer = Layer::new(&ctx.gpu, self.size);
        self.camera = Backdrop::textured(&ctx.gpu, "flyingfish camera", CAMERA, &self.layer.view);
        self.drawn = None;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.still = ctx.reduce_motion;
    }

    fn pointer(&mut self, _ctx: &mut Ctx, e: PointerEvent) {
        match e.phase {
            Phase::Down => {
                if !self.fingers.down(e.id) {
                    // another thumb on the glass holds it too, and the fish stays held till the last lifts
                    return;
                }
                let over = self.game.over;
                // a touch while it plays itself takes the fish over as it is (the count starts from
                // here); once a round is over, a touch starts a new one at once
                if self.mode == Mode::Show && over.is_none() {
                    self.mode = Mode::Play;
                    self.game.take_over();
                    self.sound.hit(sound::Hit::Start);
                } else if self.mode == Mode::Show || over.is_some_and(|o| o > 0.5) {
                    self.mode = Mode::Play;
                    self.start_round();
                }
            }
            Phase::Move => {}
            Phase::Up | Phase::Cancel => {
                self.fingers.up(e.id);
            }
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        let dt = dt.clamp(0.0, 0.1);
        self.t = t;
        let held = match self.mode {
            Mode::Show => self.pilot.held(&self.game, dt),
            Mode::Play => self.fingers.any(),
        };
        self.jolt *= (-dt * 10.0).exp();
        if self.freeze > 0.0 {
            // the held beat: the world stops while the hit lands
            self.freeze -= dt;
            self.hear();
            self.redraw(t);
            return;
        }
        self.game.step(dt, held);
        if let State::Taxi { .. } = self.game.fish.state {
            let x = self.game.fish.x - 0.45;
            if self.wake.last().is_none_or(|w| x - w.0 > 0.35) {
                if self.wake.len() >= MAX_WAKE {
                    self.wake.remove(0);
                }
                self.wake.push((x, 0.0));
            }
        }
        for w in &mut self.wake {
            w.1 += dt;
        }
        self.wake.retain(|w| w.1 < 1.2);
        self.events(ctx);
        self.hear();
        let over = self.game.over;
        match (self.mode, over) {
            (Mode::Show, Some(o)) if o > PULL_TO + 1.2 => self.start_round(),
            (Mode::Play, Some(o)) if o > PULL_TO + IDLE && !self.fingers.any() => {
                self.mode = Mode::Show;
                self.start_round();
            }
            _ => {}
        }
        self.aim_camera(dt);
        self.redraw(t);
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        if self.drawn.is_none() {
            self.draw_sheet(ctx);
            self.drawn = Some(self.frame);
        }
        let e = self.frame as f64;
        let k = if self.still { 0.0 } else { 1.0 };
        let r = |n: f64| {
            let x = (n * 12.9898).sin() * 43758.5453;
            (x - x.floor()) * 2.0 - 1.0
        };
        // the stack's weave on the stand, and the knock of a hit
        let knock = 4.0 * self.jolt;
        let weave = [
            r(e) * (0.7 + knock) * self.ppp * k,
            r(e + 0.5) * (0.5 + knock) * self.ppp * k,
        ];
        let flicker = 1.0 + 0.025 * r(e * 1.7 + 3.0) * k;
        let params = BackdropParams {
            time: self.t as f32,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                weave[0] as f32,
                weave[1] as f32,
                flicker as f32,
                (e % 100_000.0) as f32,
                (self.drawing.rem_euclid(997)) as f32 * 0.37,
                self.ppp as f32,
                if self.still { 1.0 } else { 0.0 },
                0.0,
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
        Some(format!("best {:.1}", self.game.best))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let mut it = saved.split_whitespace();
        if it.next() == Some("best") {
            if let Some(b) = it.next().and_then(|s| s.parse::<f64>().ok()) {
                if b.is_finite() {
                    self.game.best = b.clamp(0.0, 20_000.0);
                }
            }
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        vec![("sea".to_string(), self.center_pt())]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<toy_kit::info::Demo> {
        words::demo(self.center_pt())
    }

    fn rules(&self) -> Option<toy_kit::info::Rules> {
        Some(words::rules())
    }

    fn style(&self) -> Option<toy_kit::info::Style> {
        Some(words::style())
    }

    fn museum(&self) -> Vec<toy_kit::info::Exhibit> {
        words::museum()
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

toy_kit::ios_shell!(FlyingFish);

#[cfg(test)]
mod tests {
    use super::Fingers;

    /// A second thumb holds it too: the first lifted, it is still held, till the last lifts.
    #[test]
    fn held_till_the_last_finger_lifts() {
        let mut f = Fingers::default();
        assert!(f.down(1));
        assert!(!f.down(1));
        assert!(!f.down(2));
        f.up(1);
        assert!(f.any());
        assert!(!f.down(2));
        f.up(2);
        assert!(!f.any());
        f.up(3);
        assert!(f.down(3) && f.any());
    }
}
