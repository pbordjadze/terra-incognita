//! Spawning (a working title): the reef flat at Heron Island, on the southern Great Barrier Reef, on a night a
//! few nights after the November full moon, seen from under the water. At dusk the corals' polyps set (their
//! bundles of eggs and sperm show in their mouths), and in the dark, before the late moon rises, every colony
//! lets go at once: the bundles float up, open at the surface, and an egg is fertilised only where it meets
//! another colony's sperm; the fish eat what they can see until they are full. A held finger sets the
//! reader's own colony and letting go releases it: with the reef, the bundles meet; alone, the fish have
//! them. A round is a night, its larvae counted at dawn. Friends play by link, a colony each (`friends.rs`).
//!
//! Shown as Bill Ham's light paintings were made (San Francisco, 1965–67): coloured liquids in a dish on an
//! overhead projector, thrown onto a wall (`dye.rs`, `water.wgsl`, `projector.wgsl`), the reef's ink, the
//! oil-drop bundles and the cut-out fish laid on the stage glass (`draw.rs`).

mod dish;
pub mod draw;
pub mod dye;
pub mod friends;
mod linked;
pub mod night;
pub mod oil;
pub mod reef;
pub mod rng;
mod share;
pub mod sound;
mod steps;
pub mod water;
pub mod words;

use dye::{Dye, Light, NX, NY};
use friends::Word;
use night::Night;
use reef::{Colony, SEATS};
use sound::Sound;
use toy_kit::backdrop::{Backdrop, BackdropParams};
use toy_kit::field::Field;
use toy_kit::paint::Painter;
use toy_kit::switches::Switch;
use toy_kit::together::Together;
use toy_kit::{info, Ctx, Phase, PointerEvent, Synth, Toy};
use water::Water;

/// Heron Island (lon, lat).
pub const PLACE: (f64, f64) = (151.914, -23.443);
/// The most who can play together: a colony each.
pub const MOST: u8 = 4;
/// A touch held less than this (seconds) is a tap: the dish ripples, nothing is let go.
const TAP_S: f32 = 0.35;
/// A finger that moves more than this (points) blows the slick.
const DRAG_PT: f64 = 12.0;
/// How often the keeper sends the night (seconds), and a holder their setting.
const SEND_NIGHT_S: f32 = 0.33;
const SEND_HOLD_S: f32 = 0.5;
/// The dish, the water and the reef step this many times a second of the night's clock, whatever the
/// frame rate, so two phones on one clock step alike.
pub const STEP_HZ: f32 = 30.0;
/// The most steps one frame catches up (past it, the dish skips ahead).
const CATCH_UP: u32 = 4;

/// A number, or 0 if it stopped being one.
pub fn fin(x: f32) -> f32 {
    if x.is_finite() {
        x
    } else {
        0.0
    }
}

struct Finger {
    id: u64,
    start: [f64; 2],
    at: [f64; 2],
    held: f32,
    moved: bool,
    /// when it last moved (the shell's clock), and its speed across since (widths a second)
    last_t: f64,
    speed: f32,
    /// whether this touch sets the colony (it came down before the colony spawned)
    sets: bool,
}

/// The rules (`words::SWITCHES`), in order.
#[derive(Clone, Copy)]
struct Rules {
    together: bool,
    dark: bool,
    cross: bool,
    fill: bool,
}

pub struct Spawning {
    night: Night,
    reef: Vec<Colony>,
    water: Water,
    dye: Dye,
    field: Field,
    stack: wgpu::TextureView,
    projector: Backdrop,
    painter: Painter,
    sound: Sound,
    fingers: Vec<Finger>,
    presses: Vec<([f32; 2], f32, u8)>,
    /// rings when a friend comes (spreading) or goes (closing): where (pixels), age, seat, inward
    calls: Vec<([f32; 2], f32, u8, bool)>,
    flares: Vec<draw::Flare>,
    blooms: Vec<draw::Bloom>,
    /// hands' touches waiting for their moment (`dish::HAND_DELAY`)
    pending: Vec<(f32, dish::Hand)>,
    /// steps taken of tonight's clock (`STEP_HZ`), the light shown (eased toward the night's), the
    /// next rock of the hand
    stepped: u32,
    shown: Light,
    next_rock: f32,
    /// how far behind the keeper a word takes to come (seconds, one way), as last measured
    lag: f32,
    since_echo: f32,
    /// a follower's question to answer (its seat and its seconds), the keeper's
    echo: Option<[f32; 2]>,
    since_stir: f32,
    rules: Rules,
    /// seconds into the dawn, while it lasts
    dawn: Option<f32>,
    /// the dawn's line, the best night's larvae, and the keeper's count for this round (with friends)
    line: Option<String>,
    best: u32,
    heard_larvae: Option<(u32, Vec<u32>)>,
    /// my seat (0 alone)
    seat: u8,
    since_night: f32,
    since_hold: f32,
    /// the wind my finger gave since the last word of it
    blown: f32,
    since_blow: f32,
    /// the keeper's dish: seconds since it was last sent, and (a follower's) one being heard
    since_share: f32,
    shared: Option<share::Shared>,
    /// how far each fish has still to slide to the keeper's places (a follower's)
    nudge: [[f32; 2]; water::FISH],
    /// the next drop of clear oil the hand adds to the dish
    next_drop: f32,
    motion: bool,
    size: [u32; 2],
    ppp: f64,
    t: f32,
}

fn stack_texture(ctx: &Ctx) -> wgpu::TextureView {
    ctx.gpu
        .texture(&wgpu::TextureDescriptor {
            label: Some("spawning-stage"),
            size: wgpu::Extent3d {
                width: ctx.width.max(1),
                height: ctx.height.max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: ctx.gpu.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
        .create_view(&Default::default())
}

impl Spawning {
    fn points(&self) -> [f32; 2] {
        [
            (self.size[0] as f64 / self.ppp) as f32,
            (self.size[1] as f64 / self.ppp) as f32,
        ]
    }

    /// The colony I keep.
    fn mine(&self) -> usize {
        SEATS[self.seat as usize % SEATS.len()]
    }

    /// The reef's own colonies' times tonight, for those not yet spawned.
    fn retime(&mut self) {
        let latest = (self.night.moonrise() - 2.0).max(self.night.t + 3.0);
        let mut fresh: Vec<Colony> = Vec::new();
        std::mem::swap(&mut fresh, &mut self.reef);
        let mut reef = fresh;
        let old: Vec<f32> = reef.iter().map(|c| c.due).collect();
        reef::times(
            &mut reef,
            self.night.seed,
            self.night.spawn_at,
            self.rules.together,
            self.rules.dark,
            latest,
        );
        for (c, was) in reef.iter_mut().zip(old) {
            if c.spawned {
                c.due = was;
            }
        }
        self.reef = reef;
    }

    /// A new night: the reef unset, the water cleared, the reef's times drawn.
    fn begin(&mut self, night: Night) {
        self.night = night;
        for c in self.reef.iter_mut() {
            c.set = 0.0;
            c.spawned = false;
            c.to_emit = 0.0;
            c.emitting = 0.0;
            c.holding = false;
        }
        self.water
            .clear(night.seed as u64 ^ (night.round as u64) << 32);
        self.dawn = None;
        self.line = None;
        self.heard_larvae = None;
        for f in self.fingers.iter_mut() {
            f.sets = false;
        }
        self.retime();
        self.open_dish();
    }

    /// When tonight ends: the slick's time after the last colony, or the moon well up, whichever is later.
    fn ends(&self) -> f32 {
        let last = self
            .reef
            .iter()
            .filter(|c| c.seat.is_none() || c.spawned)
            .map(|c| c.due)
            .fold(0.0f32, f32::max);
        (last + night::AFTER_S)
            .max(self.night.moonrise() + 6.0)
            .min(night::LONGEST_S)
    }

    /// The reef's own colonies set and spawn on their time; the readers' as they hold and let go.
    fn tend(&mut self, dt: f32) {
        let t = self.night.t;
        let moonlit = self.rules.dark && self.night.moon() > 0.3;
        for (i, c) in self.reef.iter_mut().enumerate() {
            c.glow = (c.glow - dt * 0.6).max(0.0);
            if c.spawned {
                if c.to_emit <= 0.0 {
                    c.set = (c.set - dt * 0.8).max(0.0);
                }
                continue;
            }
            if c.seat.is_some() {
                if c.holding {
                    c.set = (c.set + dt / reef::HOLD_S).min(1.0);
                } else {
                    c.set = (c.set - dt * 0.5).max(0.0);
                }
                continue;
            }
            c.set = ((t - (c.due - reef::SET_S)) / reef::SET_S).clamp(0.0, 1.0);
            if t >= c.due && !moonlit {
                c.spawn(1.0);
                self.sound.pluck(i);
            }
        }
    }

    fn let_go(&mut self, ctx: &mut Ctx) {
        let i = self.mine();
        let c = &mut self.reef[i];
        if c.spawned || self.dawn.is_some() {
            c.holding = false;
            return;
        }
        let amount = c.set.clamp(0.0, 1.0);
        c.holding = false;
        // (heard and felt at once; let go a moment later, at the same step on every phone)
        let at = self.clock() + dish::HAND_DELAY;
        self.later(at, dish::Hand::LetGo(i, amount));
        self.sound.pluck(i);
        ctx.feel(toy_kit::Haptic::Thud);
        ctx.together.send(
            Word {
                g: Some(amount),
                t: Some(at),
                ..Word::default()
            }
            .text(),
        );
    }

    fn dawn_line(&mut self, ctx: &Ctx) {
        let larvae: Vec<u32> = match &self.heard_larvae {
            Some((z, l)) if *z == self.night.round => l.clone(),
            _ => self.water.larvae.to_vec(),
        };
        let reef: u32 = larvae.iter().sum();
        let me = self.mine();
        let mine = self.reef[me].spawned.then(|| larvae[me]);
        let friends: Vec<usize> = self
            .reef
            .iter()
            .enumerate()
            .filter(|(i, c)| *i != me && c.seat.is_some())
            .map(|(i, _)| i)
            .collect();
        let theirs = (ctx.together.with_friends() && !friends.is_empty())
            .then(|| (friends.iter().map(|i| larvae[*i]).sum(), friends.len()));
        if let (Some(n), None) = (mine, theirs) {
            self.best = self.best.max(n);
        }
        self.line = Some(words::dawn(mine, theirs, reef, self.best));
    }

    fn update_night(&mut self, ctx: &mut Ctx, dt: f32) {
        match self.dawn {
            None => {
                self.night.t += dt;
                if self.night.t >= self.ends() {
                    if ctx.together.keeper() && ctx.together.with_friends() {
                        let w = Word {
                            l: Some(self.water.larvae.to_vec()),
                            z: Some(self.night.round),
                            ..Word::default()
                        };
                        ctx.together.send(w.text());
                    }
                    self.dawn = Some(0.0);
                }
            }
            Some(d) => {
                let d = d + dt;
                self.dawn = Some(d);
                if d > night::COUNT_AT && self.line.is_none() {
                    self.dawn_line(ctx);
                }
                if d >= night::DAWN_S {
                    let next = self.night.next();
                    self.begin(next);
                }
            }
        }
    }

    /// The light the water is going to: the twilight's, or at dawn the day's, pale.
    fn light(&self) -> Light {
        Light {
            sun: self.sun(),
            dawn: if self.dawn.is_some() { 1.0 } else { 0.0 },
        }
    }

    /// The light the scene is lit by: the twilight, or at dawn the day coming back.
    fn sun(&self) -> f32 {
        match self.dawn {
            Some(d) => (d / night::DAWN_S).clamp(0.0, 1.0) * 0.7,
            None => self.night.sun(),
        }
    }

    fn moon(&self) -> f32 {
        match self.dawn {
            Some(d) => self.night.moon() * (1.0 - d / night::DAWN_S).clamp(0.0, 1.0),
            None => self.night.moon(),
        }
    }

    fn listen(&self, mine_set: f32, heard: &water::Heard) {
        let e = &self.sound.0;
        e.mine.set(mine_set);
        let reef = self
            .reef
            .iter()
            .filter(|c| !c.spawned)
            .map(|c| c.set)
            .fold(0.0f32, f32::max);
        e.reef.set(reef);
        e.dark.set(1.0 - self.sun());
        e.dusk.set(self.sun());
        e.moon.set(self.moon());
        e.rising.set((self.water.rising() as f32 / 200.0).min(1.0));
        if heard.fertilised > 0 {
            e.pings.add(heard.fertilised as f32);
            e.ping_at.set(heard.at);
        }
        if heard.bites > 0 {
            e.bites.add(heard.bites as f32);
        }
    }

    /// A finger moving on the dish: past a little way it blows the slick and swirls the dish as hard as it
    /// moves (told to the friends as a place and a spin).
    fn drag(&mut self, ctx: &mut Ctx, id: u64, p: [f64; 2], t: f64) {
        let pts = self.points();
        let w = pts[0] as f64;
        let mut swirl = None;
        if let Some(f) = self.fingers.iter_mut().find(|f| f.id == id) {
            let dx = p[0] - f.at[0];
            let gap = (t - f.last_t).clamp(1.0 / 120.0, 0.25);
            f.at = p;
            f.last_t = t;
            if (p[0] - f.start[0]).hypot(p[1] - f.start[1]) > DRAG_PT {
                f.moved = true;
            }
            if f.moved && !f.sets && dx.is_finite() && w > 0.0 {
                let v = (dx / w) as f32 * 0.9;
                let speed = fin((dx / w / gap) as f32);
                f.speed += (speed - f.speed) * 0.5;
                self.blown += v;
                swirl = Some(f.speed);
            }
        }
        if let Some(v) = swirl.filter(|_| self.since_stir >= 0.06) {
            self.since_stir = 0.0;
            let (x, y) = (p[0] as f32 / pts[0], p[1] as f32 / pts[1]);
            if x.is_finite() && y.is_finite() {
                let (x, y) = (x.clamp(0.0, 1.0), y.clamp(0.0, 1.0));
                let spin = (v * 40.0).clamp(-30.0, 30.0);
                let at = self.clock() + dish::HAND_DELAY;
                self.later(at, dish::Hand::Stir(x, y, spin, self.seat));
                ctx.together.send(
                    Word {
                        s: Some([x, y, spin]),
                        t: Some(at),
                        ..Word::default()
                    }
                    .text(),
                );
            }
        }
    }

    fn anchor(&self, name: &str) -> [f64; 2] {
        let p = self.points();
        let c = &self.reef[self.mine()];
        let foot = c.foot(p);
        let u = c.unit(p[0]);
        match name {
            "surface" => [p[0] as f64 * 0.3, (p[1] * water::SURFACE) as f64 + 20.0],
            "water" => [p[0] as f64 * 0.5, p[1] as f64 * 0.45],
            _ => [foot[0] as f64, (foot[1] + c.top() * u * 0.6) as f64],
        }
    }
}

impl Toy for Spawning {
    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.field.ready() & self.projector.ready()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let field = Field::new(
            &ctx.gpu,
            "spawning-water",
            [3 * NX as u32, NY as u32],
            include_str!("water.wgsl"),
            None,
        );
        let stack = stack_texture(ctx);
        let projector = Backdrop::textured(
            &ctx.gpu,
            "spawning-projector",
            include_str!("projector.wgsl"),
            &stack,
        );
        let night = Night::new(0, 0x0C0_FA1);
        let mut toy = Spawning {
            night,
            reef: reef::grow(),
            water: Water::new(0x4E20),
            dye: Dye::new(),
            field,
            stack,
            projector,
            painter: Painter::new(&ctx.gpu),
            sound: Sound::default(),
            fingers: Vec::new(),
            presses: Vec::new(),
            calls: Vec::with_capacity(8),
            flares: Vec::with_capacity(90),
            blooms: Vec::with_capacity(8),
            pending: Vec::with_capacity(32),
            stepped: 0,
            since_share: 0.0,
            shared: None,
            nudge: [[0.0; 2]; water::FISH],
            shown: Light {
                sun: 1.0,
                dawn: 0.0,
            },
            next_rock: 1.5,
            lag: 0.0,
            since_echo: 0.0,
            echo: None,
            since_stir: 0.0,
            rules: Rules {
                together: true,
                dark: true,
                cross: true,
                fill: true,
            },
            dawn: None,
            line: None,
            best: 0,
            heard_larvae: None,
            seat: 0,
            since_night: 0.0,
            since_hold: 0.0,
            blown: 0.0,
            since_blow: 0.0,
            next_drop: 3.0,
            motion: !ctx.reduce_motion,
            size: [ctx.width, ctx.height],
            ppp: ctx.ppp,
            t: 0.0,
        };
        toy.begin(night);
        Ok(toy)
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.size = [ctx.width, ctx.height];
        self.ppp = ctx.ppp;
        self.stack = stack_texture(ctx);
        self.projector = Backdrop::textured(
            &ctx.gpu,
            "spawning-projector",
            include_str!("projector.wgsl"),
            &self.stack,
        );
        self.fingers.clear();
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.motion = !ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        let p = [e.x, e.y];
        match e.phase {
            Phase::Down => {
                self.fingers.retain(|f| f.id != e.id);
                if self.fingers.len() >= 5 {
                    return;
                }
                let i = self.mine();
                let sets = self.dawn.is_none()
                    && !self.reef[i].spawned
                    && !self.fingers.iter().any(|f| f.sets);
                if sets {
                    self.reef[i].holding = true;
                    ctx.together.send(
                        Word {
                            h: Some(self.reef[i].set),
                            ..Word::default()
                        }
                        .text(),
                    );
                    self.since_hold = 0.0;
                }
                self.fingers.push(Finger {
                    id: e.id,
                    start: p,
                    at: p,
                    held: 0.0,
                    moved: false,
                    last_t: e.t,
                    speed: 0.0,
                    sets,
                });
                let k = self.ppp as f32;
                self.press_at([p[0] as f32 * k, p[1] as f32 * k], self.seat);
                self.sound.0.touch.add(1.0);
                let pts = self.points();
                let at = [
                    (p[0] as f32 / pts[0]).clamp(0.0, 1.0),
                    (p[1] as f32 / pts[1]).clamp(0.0, 1.0),
                ];
                let when = self.clock() + dish::HAND_DELAY;
                self.later(when, dish::Hand::Press(at[0], at[1]));
                ctx.together.send(
                    Word {
                        p: Some(at),
                        t: Some(when),
                        ..Word::default()
                    }
                    .text(),
                );
                ctx.haptic();
            }
            Phase::Move => {
                self.drag(ctx, e.id, p, e.t);
            }
            _ => {
                let Some(at) = self.fingers.iter().position(|f| f.id == e.id) else {
                    return;
                };
                let f = self.fingers.remove(at);
                if f.sets {
                    if f.held >= TAP_S && e.phase == Phase::Up {
                        self.let_go(ctx);
                    } else {
                        let i = self.mine();
                        self.reef[i].holding = false;
                        ctx.together.send(
                            Word {
                                h: Some(0.0),
                                ..Word::default()
                            }
                            .text(),
                        );
                    }
                }
            }
        }
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        let dt = (dt as f32).clamp(0.0, 0.1);
        self.t = (t % 10_000.0) as f32;
        self.seat_colonies(ctx);
        self.hear(ctx);
        for f in self.fingers.iter_mut() {
            f.held += dt;
        }
        self.update_night(ctx, dt);
        self.since_stir += dt;
        let mut heard = water::Heard::default();
        let goal = (self.clock() * STEP_HZ) as u32;
        let mut n = 0;
        while self.stepped < goal && n < CATCH_UP {
            self.stepped += 1;
            n += 1;
            let h = self.step_world(1.0 / STEP_HZ);
            heard.fertilised += h.fertilised;
            heard.bites += h.bites;
            if h.fertilised > 0 {
                heard.at = h.at;
            }
        }
        self.stepped = self.stepped.max(goal.saturating_sub(CATCH_UP));
        self.tell(ctx, dt);
        self.share(ctx, dt);
        let mine = self.reef[self.mine()].set;
        let holding = self.reef[self.mine()].holding;
        self.listen(if holding { mine } else { 0.0 }, &heard);
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.field.upload(&ctx.gpu, self.dye.cells());
        let m = if self.motion { 1.0 } else { 0.0 };
        let moon_x = 0.82 - 0.25 * ((self.night.t - self.night.moonrise()) / 30.0).clamp(0.0, 1.0);
        let params = BackdropParams {
            time: self.t,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [
                self.shown.sun,
                self.moon(),
                moon_x,
                self.ppp as f32,
                self.t * m,
                m,
                water::SURFACE,
                self.shown.dawn,
            ],
        };
        self.field
            .render(&ctx.gpu, &mut enc, &self.stack, self.size, &params, true);
        self.paint();
        self.painter
            .render(&ctx.gpu, &mut enc, &self.stack, self.size, None);
        let params = BackdropParams {
            time: self.t,
            scale: 1.0,
            center: [0.0, 0.0],
            p: [self.ppp as f32, m, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        };
        self.projector
            .render(&ctx.gpu, &mut enc, target, self.size, &params);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        Some(format!("{}", self.best))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        if let Ok(b) = saved.trim().parse::<u32>() {
            self.best = b.min(1_000_000);
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        ["mine", "surface", "water"]
            .iter()
            .map(|n| (n.to_string(), self.anchor(n)))
            .collect()
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let at = self.anchor("mine");
        Some(info::Demo::new(
            words::DEMO,
            vec![info::Stroke::hold(0.4, 3.2, at)],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(words::STYLE)
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::lines(&words::RULES))
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        words::museum()
    }

    fn switches(&self) -> Vec<Switch> {
        let r = self.rules;
        Switch::all(&words::SWITCHES, &[r.together, r.dark, r.cross, r.fill])
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        match i {
            0 => self.rules.together = on,
            1 => self.rules.dark = on,
            2 => self.rules.cross = on,
            3 => self.rules.fill = on,
            _ => return,
        }
        if i < 2 {
            self.retime();
        }
    }

    fn title(&self) -> Option<String> {
        self.line.clone()
    }

    fn together(&self) -> Option<Together> {
        Some(Together::new("spawning", MOST))
    }
}

toy_kit::ios_shell!(Spawning);
