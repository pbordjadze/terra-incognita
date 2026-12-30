//! Duffer's Fortnight (a working title): the mayfly hatch on the River Test at Stockbridge, Hampshire,
//! where the dry fly was fished upstream to rising trout (`river.rs`, `trout.rs`). Flick the phone back and
//! the line goes back over the meadow; wait for it to straighten, flick forward, and it unrolls over the
//! water and lays the fly (`cast.rs`): the harder the flick, the farther. A trout takes a fly that drifts
//! down over its nose as the duns do, not one the line drags; strike a breath after it takes, and it is
//! played to the net, lifted for all to see, and laid in its angler's row on the bank (`round.rs`,
//! `show.rs`). Passed between players, up to four rows. Left alone, the angler fishes by itself. Painted
//! in oil on lit glass, frame by frame, as Aleksandr Petrov painted (`glass.rs`), heard on the musical
//! glasses over the river (`sound.rs`).

pub mod cast;
pub mod glass;
mod ground;
pub mod river;
pub mod round;
pub mod scene;
pub mod show;
mod sound;
pub mod trout;
mod words;

use round::{Game, Phase, RULES};
use std::sync::Arc;
use toy_kit::chrome::Haptic;
use toy_kit::switches::Switch;
use toy_kit::{info, Ctx, Phase as Touch, PointerEvent, Toy};

/// Where it is: the Test at Stockbridge, Hampshire (lon, lat).
pub const PLACE: (f64, f64) = (-1.4930, 51.1145);
pub const SEED: u64 = 0xF1CA_5701;
/// A shake's level (g) a flick must rise past, and what counts as a flick of no power and of full.
const FLICK: f64 = 0.6;
const FULL: f64 = 3.5;
/// A finger's flick speeds (points a second) of no power and full.
const SLOW_FINGER: f64 = 250.0;
const FAST_FINGER: f64 = 3000.0;

/// A flick told from the shake's level: a rise past `FLICK`, its peak a moment later its power.
#[derive(Default)]
struct Flick {
    floor: f64,
    peak: f64,
    since: Option<f64>,
    quiet: f64,
}

impl Flick {
    fn feed(&mut self, level: f64, t: f64) -> Option<f64> {
        if !level.is_finite() {
            return None;
        }
        if t < self.quiet {
            self.floor = level;
            return None;
        }
        match self.since {
            None => {
                self.floor = self.floor.min(level);
                if level > FLICK.max(self.floor + 0.35) {
                    self.since = Some(t);
                    self.peak = level;
                }
                None
            }
            Some(s) => {
                self.peak = self.peak.max(level);
                if t - s < 0.05 {
                    return None;
                }
                self.since = None;
                // one flick's push and stop are one stroke
                self.quiet = t + 0.3;
                self.floor = level;
                Some(((self.peak / FLICK).ln() / (FULL / FLICK).ln()).clamp(0.0, 1.0))
            }
        }
    }
}

/// A finger down: its id and its last few places and times.
struct Finger {
    id: u64,
    trail: [(f64, f64, f64); 6],
    n: usize,
}

impl Finger {
    fn push(&mut self, e: &PointerEvent) {
        self.trail[self.n % 6] = (e.t, e.x, e.y);
        self.n += 1;
    }
    /// How fast it moved at the end (points a second).
    fn speed(&self) -> f64 {
        if self.n < 2 {
            return 0.0;
        }
        let last = self.trail[(self.n - 1) % 6];
        let k = self.n.min(6);
        let mut first = last;
        for j in 1..k {
            let p = self.trail[(self.n - 1 - j) % 6];
            first = p;
            if last.0 - p.0 > 0.08 {
                break;
            }
        }
        let dt = (last.0 - first.0).max(1.0 / 120.0);
        let v = (last.1 - first.1).hypot(last.2 - first.2) / dt;
        if v.is_finite() {
            v
        } else {
            0.0
        }
    }
}

pub struct Flycast {
    game: Game,
    glass: glass::Glass,
    view: river::View,
    flick: Flick,
    finger: Option<Finger>,
    ears: Arc<sound::Ears>,
    seen: round::Counts,
    t: f64,
    origin: Option<f64>,
}

impl Flycast {
    fn stroke(&mut self, power: f64) {
        self.game.stroke(power, true);
    }

    /// The feel of what happened, for an angler's round only: the line turning over behind, the hook set,
    /// the trout in the net.
    fn feel(&mut self, ctx: &mut Ctx) {
        let c = self.game.counts;
        if self.game.player.is_some() || matches!(self.game.phase, Phase::Ended { .. }) {
            if c.turned != self.seen.turned && self.game.cast.last == cast::Kind::Back {
                ctx.feel(Haptic::Tick);
            }
            if c.hooked != self.seen.hooked {
                ctx.feel(Haptic::Thud);
            }
            if c.netted != self.seen.netted && self.game.player.is_some() {
                ctx.feel(Haptic::Soft);
            }
        }
        self.seen = c;
    }

    fn hear(&self) {
        let g = &self.game;
        let e = &self.ears;
        let c = &g.counts;
        e.speed.set(g.cast.speed as f32);
        e.drag.set(if g.cast.fishing() {
            g.cast.skate as f32
        } else {
            0.0
        });
        let reel = match g.phase {
            Phase::Playing { fish, at } => {
                let k = g.t - at;
                let a = g.played(fish, k);
                let b = g.played(fish, k + 0.1);
                let r = |p: [f64; 2]| (p[0] - river::HAND[0]).hypot(p[1] - river::HAND[1]);
                let away = (r(b) - r(a)) / 0.1;
                if away > 0.0 {
                    25.0 + 30.0 * away
                } else {
                    10.0 + 6.0 * (-away)
                }
            }
            _ => 0.0,
        };
        e.reel.set(reel.min(80.0) as f32);
        e.hatch.set(g.hatch() as f32);
        e.power.set(g.stroke_power as f32);
        let target = &g.fish[g.target];
        e.size.set(target.size as f32);
        e.pan.set(((g.rise_at[0] - 3.5) / 5.0) as f32);
        let counts = [
            (&e.strokes, c.strokes),
            (&e.turned, c.turned),
            (&e.cracked, c.cracked),
            (&e.landed, c.landed),
            (&e.rises, c.rises),
            (&e.takes, c.takes),
            (&e.netted, c.netted),
            (&e.blank, c.blank),
        ];
        for (ear, n) in counts {
            ear.set((n % 100_000) as f32);
        }
    }
}

impl Toy for Flycast {
    fn senses(&self) -> toy_kit::Senses {
        // the phone's own motion, flicked, is the cast (`Sensors::shaking`); nothing else is read
        toy_kit::Senses {
            shake: true,
            gravity: false,
            field: false,
            heading: false,
        }
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.glass.ready()
    }

    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let mut game = Game::new(SEED);
        // the river runs on before the first frame, so it opens on a cast unrolling over rising trout
        let dt = 1.0 / 30.0;
        for _ in 0..(40.0 / dt) as usize {
            game.step(dt);
            let unrolling = game.cast.unrolling();
            if game.t > 8.0
                && matches!(unrolling, Some((cast::Kind::Forward, k)) if (0.35..0.6).contains(&k))
            {
                break;
            }
        }
        let seen = game.counts;
        Ok(Flycast {
            game,
            glass: glass::Glass::new(&ctx.gpu),
            view: river::View::new(ctx.points()),
            flick: Flick::default(),
            finger: None,
            ears: Default::default(),
            seen,
            t: 0.0,
            origin: None,
        })
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.view = river::View::new(ctx.points());
    }

    fn pointer(&mut self, _ctx: &mut Ctx, e: PointerEvent) {
        match e.phase {
            Touch::Down => {
                if self.finger.is_none() {
                    let mut f = Finger {
                        id: e.id,
                        trail: [(0.0, 0.0, 0.0); 6],
                        n: 0,
                    };
                    f.push(&e);
                    self.finger = Some(f);
                }
            }
            Touch::Move => {
                if let Some(f) = self.finger.as_mut().filter(|f| f.id == e.id) {
                    f.push(&e);
                }
            }
            Touch::Up => {
                if let Some(mut f) = self.finger.take() {
                    if f.id != e.id {
                        self.finger = Some(f);
                        return;
                    }
                    f.push(&e);
                    let v = f.speed();
                    let p = ((v.max(1.0) / SLOW_FINGER).ln() / (FAST_FINGER / SLOW_FINGER).ln())
                        .clamp(0.0, 1.0);
                    self.stroke(p);
                }
            }
            _ => {
                if self.finger.as_ref().is_some_and(|f| f.id == e.id) {
                    self.finger = None;
                }
            }
        }
    }

    fn synth(&mut self) -> Option<Box<dyn toy_kit::Synth>> {
        Some(Box::new(sound::Sound::new(self.ears.clone())))
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        self.t = t - *self.origin.get_or_insert(t);
        // a finger down always wins over the phone's motion
        if let Some(level) = ctx.sensors.shaking {
            if let Some(p) = self.flick.feed(level, self.t) {
                if self.finger.is_none() {
                    self.stroke(p);
                }
            }
        }
        self.game.step(dt);
        self.feel(ctx);
        self.hear();
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let pts = ctx.points();
        let frame = (self.t * glass::WORKED_HZ).floor() as i64;
        if self.glass.due(frame) {
            let pen = scene::Pen {
                view: self.view,
                k: glass::Glass::scale(pts),
                dim: (1.0 - 0.5 * self.game.dusk) as f32,
            };
            scene::draw(&mut self.glass.painter, &pen, &self.game);
            show::draw(&mut self.glass.painter, &pen, &self.game);
        }
        let v = &self.view;
        let sc = glass::Scene {
            cx: v.cx,
            y0: v.y0,
            s: v.s,
            horizon: v.horizon,
            t: self.game.t,
            light: (0.75 + 0.25 * self.game.hatch()) * (1.0 - 0.6 * self.game.dusk),
            thread: self.game.on[0],
            dusk: self.game.dusk,
        };
        self.glass
            .draw(&ctx.gpu, target, [ctx.width, ctx.height], pts, frame, &sc);
    }

    fn demo(&self, _ctx: &Ctx) -> Option<info::Demo> {
        let v = &self.view;
        let x = v.size[0] * 0.5;
        let y = v.size[1] * 0.55;
        let reach = v.size[1] * 0.12;
        Some(info::Demo::new(
            words::DEMO,
            vec![
                info::Stroke::drag(0.4, 0.14, [x, y], [x, y + reach]),
                info::Stroke::drag(1.35, 0.14, [x, y + reach], [x, y - reach * 0.4]),
            ],
        ))
    }

    fn style(&self) -> Option<info::Style> {
        Some(words::style())
    }

    fn museum(&self) -> Vec<info::Exhibit> {
        words::museum()
    }

    fn rules(&self) -> Option<info::Rules> {
        Some(info::Rules::new(&words::RULES_TEXT, ""))
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&RULES, &self.game.on)
    }

    fn set_switch(&mut self, _ctx: &mut Ctx, i: usize, on: bool) {
        if let Some(o) = self.game.on.get_mut(i) {
            *o = on;
        }
    }

    fn save(&self) -> Option<String> {
        Some(words::save(&self.game))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        words::restore(&mut self.game, saved);
    }
}

toy_kit::ios_shell!(Flycast);

#[cfg(test)]
mod tests {
    use super::*;

    /// A plan's helper: `FLYCAST_STROKES="1.0:0.3,1.8:0.5" cargo test --release -p flycast timeline --
    /// --ignored --nocapture` plays strokes (seconds after the opening: power) on the opening's river and
    /// prints what happens, to time a plan's flicks. `FLYCAST_BOT=1` plays the reader's round after the
    /// first stroke as the angler would, printing each stroke as a plan's event.
    #[test]
    #[ignore]
    fn timeline() {
        let mut game = Game::new(SEED);
        let dt = 1.0 / 30.0;
        for _ in 0..(40.0 / dt) as usize {
            game.step(dt);
            if game.t > 8.0
                && matches!(game.cast.unrolling(), Some((cast::Kind::Forward, k)) if (0.35..0.6).contains(&k))
            {
                break;
            }
        }
        let t0 = game.t;
        let spec = std::env::var("FLYCAST_STROKES").unwrap_or_default();
        let mut strokes: Vec<(f64, f64)> = spec
            .split(',')
            .filter_map(|s| {
                let (a, b) = s.split_once(':')?;
                Some((a.parse().ok()?, b.parse().ok()?))
            })
            .collect();
        let seconds: f64 = std::env::var("FLYCAST_SECONDS")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(30.0);
        let bot = std::env::var("FLYCAST_BOT").is_ok();
        let mut last = String::new();
        for k in 0..(seconds / dt) as usize {
            let t = k as f64 * dt;
            if bot && game.player.is_some() {
                let before = game.counts.strokes;
                let power = |g: &Game| g.stroke_power;
                game.ghost(true);
                if game.counts.strokes != before {
                    let p = power(&game);
                    // a plan's hand stroke is told three frames after it starts, at its peak, 0.891 of its level
                    let level = FLICK * (FULL / FLICK).powf(p) / 0.891;
                    let at = ((t - 0.1) * 30.0).round() / 30.0 - 0.002;
                    println!("{t:6.2} BOT {p:.2} plan {{\"t\": {at:.4}, \"shaking\": {level:.4}, \"for\": 0.25}},");
                }
            }
            while let Some(&(at, p)) = strokes.first() {
                if at > t {
                    break;
                }
                strokes.remove(0);
                game.stroke(p, true);
                println!(
                    "{t:6.2} STROKE {p:.2} -> next {:?} at {:.4}",
                    game.cast.next(),
                    game.t
                );
            }
            // the toy's first frame steps no time (the kit's first dt is 0)
            game.step(if k == 0 { 0.0 } else { dt });
            let f = game.cast.fly();
            let fish: Vec<String> = game
                .fish
                .iter()
                .map(|f| format!("{:?}", f.state).chars().take(9).collect())
                .collect();
            let line = format!(
                "{:?} tgt {}/{} due {:?} fly [{:.1},{:.1},{:.1}] drag {:.2} fish {:?} {:?}",
                game.phase,
                game.target,
                game.aimed(),
                game.cast.back_due().map(|d| (d * 10.0).round() / 10.0),
                f[0],
                f[1],
                f[2],
                game.cast.dragging,
                fish,
                game.cast.events
            );
            if line != last && (k % 6 == 0 || !game.cast.events.is_empty()) {
                println!("{t:6.2} {line}");
                last = line;
            }
        }
        let _ = t0;
    }

    #[test]
    fn a_flick_is_one_stroke_and_stillness_none() {
        let mut f = Flick::default();
        let mut strokes = 0;
        for k in 0..240 {
            let t = k as f64 / 60.0;
            // a stroke at 1 s: the level jumps, then lets go over a third of a second
            let level = if t >= 1.0 {
                2.4 * (-(t - 1.0) / 0.27).exp()
            } else {
                0.05
            };
            if f.feed(level, t).is_some() {
                strokes += 1;
            }
        }
        assert_eq!(strokes, 1);
        let mut still = Flick::default();
        assert!((0..600).all(|k| still.feed(0.2, k as f64 / 60.0).is_none()));
    }
}
