//! Giraffes (a working title): two giraffe bulls necking on the Maasai Mara, a duel for two people on one
//! phone. Each player has an end of the board and a bull standing on it, its long neck reaching over the
//! middle where the two necks meet (`duel.rs`). A swipe toward the other bull swings the neck, away leans
//! it back to dodge and wind up; a blow lands when the ossicones hit the other's neck, as hard as the skull
//! is heavy and the arc fast. Three good blows and a bull walks away; first to three rounds (`toy_kit::rounds`).
//! Alone, the other bull fights for itself, and before the first touch both do.
//!
//! Painted as Tingatinga painted (Dar es Salaam, from 1968): gloss bicycle enamel on hardboard, flat unmixed
//! tins laid one over another, black outlines, dots last (`enamel.wgsl`); its sound a Dar es Salaam dance
//! band of those years on tape (`sound.rs`).

pub mod bull;
pub mod canvas;
pub mod duel;
pub mod game;
mod pack;
pub mod sound;
mod words;
pub use words::museum;

use canvas::Canvas;
use game::Game;
use sound::Sound;
use toy_kit::rounds::Match;
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, PointerEvent, Synth, Toy};

/// Where it is: the Maasai Mara National Reserve, Kenya (lon, lat).
pub const PLACE: (f64, f64) = (35.1, -1.5);

pub struct Giraffes {
    pub game: Game,
    canvas: Canvas,
    sound: Sound,
    motion: bool,
    size: [u32; 2],
    ppp: f64,
}

impl Giraffes {
    pub fn anchors_named(&self) -> Vec<(String, [f64; 2])> {
        self.game.anchors_named()
    }

    /// What the game has to be heard and felt, played.
    fn hand_on(&mut self, ctx: &mut Ctx) {
        for c in self.game.cues.drain(..) {
            self.sound.cue(c);
        }
        for h in self.game.feels.drain(..) {
            ctx.feel(h);
        }
        self.game.log.clear();
    }
}

impl Toy for Giraffes {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        Ok(Giraffes {
            game: Game::new(ctx.points(), 0),
            canvas: Canvas::new(
                &ctx.gpu,
                "giraffes-enamel",
                concat!(include_str!("enamel.wgsl"), include_str!("board.wgsl")),
            ),
            sound: Sound::default(),
            motion: !ctx.reduce_motion,
            size: [ctx.width, ctx.height],
            ppp: ctx.ppp,
        })
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.canvas.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.game.resize(ctx.points());
        self.size = [ctx.width, ctx.height];
        self.ppp = ctx.ppp;
    }

    fn settings(&mut self, ctx: &mut Ctx) {
        self.motion = !ctx.reduce_motion;
    }

    fn pointer(&mut self, ctx: &mut Ctx, e: PointerEvent) {
        self.game.pointer(&e);
        self.hand_on(ctx);
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.game.update(t, dt);
        self.hand_on(ctx);
        self.sound.set(self.game.band());
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let data = pack::pack(self, ctx);
        let mut enc = ctx.gpu.device.create_command_encoder(&Default::default());
        self.canvas.render(&ctx.gpu, &mut enc, target, &data);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        let on: String = self
            .game
            .duel
            .on
            .iter()
            .map(|&o| if o { '1' } else { '0' })
            .collect();
        Some(format!("g1|{on}|{}", self.game.m.save()))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        let mut parts = saved.splitn(3, '|');
        if parts.next() != Some("g1") {
            return;
        }
        if let Some(on) = parts.next() {
            if on.len() == self.game.duel.on.len() && on.chars().all(|c| c == '0' || c == '1') {
                for (r, c) in self.game.duel.on.iter_mut().zip(on.chars()) {
                    *r = c == '1';
                }
            }
        }
        if let Some(m) = parts.next().and_then(Match::restored) {
            if m.players() == 2 {
                self.game.m = m;
                for (i, sc) in self.game.scores.iter_mut().enumerate() {
                    *sc = self.game.m.scores().get(i).copied().unwrap_or(0);
                }
            }
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        self.anchors_named()
    }

    fn buttons(&self, _ctx: &Ctx) -> Vec<(String, [f64; 2])> {
        let mid = self
            .game
            .seat(0)
            .to_screen([self.game.duel.geom.across * 0.5, self.game.duel.geom.deep]);
        vec![(format!("Giraffes necking, {}", self.game.m.say()), mid)]
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        words::demo(self)
    }

    fn style(&self) -> Option<info::Style> {
        Some(words::style())
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(words::rules())
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        words::museum()
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&duel::RULES, &self.game.duel.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(r) = self.game.duel.on.get_mut(i) {
            *r = on;
        }
    }
}

toy_kit::ios_shell!(Giraffes);
