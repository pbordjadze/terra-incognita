//! The Line (a working title): the Chappe telegraph from Lille to Paris in August 1794. Stations on the
//! hills, each a mast with a beam and two wings, copy the finished signal of the station before by telescope
//! and pass it on; Lille's director sends a dispatch signal by signal, Paris's writes it down (`line.rs`,
//! `ai.rs`). Mist drifting along the line and the night stop it (`sky.rs`).
//!
//! The reader keeps one station: they turn its wings to match the station before it (large in the middle,
//! towards Lille) and tap its beam to finish the signal, which the station on the left then copies. A
//! dispatch that reaches Paris as Lille sent it is saluted down the line, the light warms on the cloth and the
//! serinette plays it; a pennant goes up on the reader's line for each one brought whole in the day.
//! Alone, the other stations are kept by their stationnaires; friends on their own phones keep the stations
//! beside the reader's (`play.rs`, `net.rs`).
//!
//! Painted on both faces of a calico cloth and lit from before and behind, as Daguerre and Bouton's Diorama
//! was (`paint.wgsl`, `show.wgsl`, `cloth.rs`, `hall.rs`); its sound a serinette's pipes and the machine's
//! wood (`sound.rs`, `score.rs`).

pub mod ai;
pub mod cloth;
pub mod hall;
pub mod line;
pub mod museum;
pub mod net;
mod play;
pub mod scene;
pub mod score;
pub mod sig;
pub mod sky;
pub mod sound;
mod touch;

use cloth::Cloth;
use line::{Event, Keep, World, TICK, TOWERS};
use scene::Layout;
use toy_kit::chrome::Haptic;
use toy_kit::info::{Demo, Exhibit, Rules, Stroke, Style};
use toy_kit::switches::Switch;
use toy_kit::together::Together;
use toy_kit::{Ctx, PointerEvent, Synth, Toy};

/// The Saint-Pierre de Montmartre's tower, the line's first station out of Paris (lon, lat).
pub const PLACE: (f64, f64) = (2.3429, 48.8865);
pub const SEED: u32 = 0x1794_0815;
/// The reader's station when alone: the middle of the line.
pub const ALONE: usize = net::SEATS[0];
/// Seconds without a touch before the reader's own stationnaire takes up their station.
const IDLE: f64 = 8.0;
/// A finger that moves less than this (points) is a tap.
pub(crate) const TAP_PT: f32 = 9.0;
pub(crate) const FINGERS: usize = 4;
pub struct Chappe {
    world: World,
    cloth: Cloth,
    sound: sound::Sound,
    at: Layout,
    ppp: f64,
    fingers: Vec<touch::Finger>,
    /// The manipulator's pieces as drawn (radians), and the angle a finger holds each at, if one does.
    hand: [f32; 3],
    held: [Option<f32>; 3],
    /// When the reader last touched their station (the shell's seconds), and the shell's time now.
    touched: f64,
    now: f64,
    time: f32,
    /// The arms the reader had set when the line's salute took them, to give back after.
    before_salute: Option<sig::Arms>,
    /// The reader's seat in a room (None alone), the last seat to keep each station, when each station's
    /// keeper was last heard directly (the line's clock), and whether this phone has taken its own station's
    /// state from the keeper since joining.
    seat: Option<u8>,
    was_seat: u8,
    /// When this phone left its room (the line's clock), its own pennant lowered then as its friends see it.
    left: f64,
    last: [u8; TOWERS],
    heard: [f64; TOWERS],
    adopted: bool,
    sent: Option<play::Said>,
    sent_t: f64,
    snap_t: f64,
    /// The hall turning between tableaux when this phone's station changes (its start, the shell's seconds).
    turning: f64,
    cues: Vec<sound::Cue>,
    /// Time not yet run as a whole step.
    ticker: line::Ticker,
    frame_events: Vec<Event>,
}

impl Chappe {
    fn layout(ctx: &Ctx) -> Layout {
        Layout::of(ctx.width as f32, ctx.height as f32)
    }

    fn mine(&self) -> usize {
        self.world.mine
    }

    /// The reader's station while the line salutes: it salutes with the others, and is given back after.
    fn salute_mine(&mut self) {
        let t = self.mine();
        match self.world.salute_for(t) {
            Some(s) => {
                if self.before_salute.is_none() {
                    self.before_salute = Some(self.world.towers[t].want);
                }
                self.world.towers[t].want = s;
            }
            None => {
                if let Some(b) = self.before_salute.take() {
                    self.world.towers[t].want = b.working();
                }
            }
        }
    }

    fn feel(&self, ctx: &mut Ctx, events: &[Event]) {
        let mine = self.mine();
        let mut best: Option<Haptic> = None;
        for e in events {
            let h = match e {
                Event::Finished { tower, .. } if *tower == mine => Haptic::Firm,
                Event::Notch { tower } if *tower == mine => Haptic::Tick,
                Event::Arrived { whole: true } => Haptic::Soft,
                _ => continue,
            };
            if best.is_none_or(|b| (h as u8) > (b as u8)) {
                best = Some(h);
            }
        }
        if let Some(h) = best {
            if self.now - self.touched < IDLE || matches!(h, Haptic::Soft) {
                ctx.feel(h);
            }
        }
    }

    fn hear(&mut self, events: &[Event]) {
        let ear = score::Ear {
            mine: self.mine(),
            seat: self.seat,
        };
        self.cues.clear();
        ear.hear(&self.world, events, &mut self.cues);
        let t = &self.world.towers[self.mine()];
        let rope = if t.settled() { 0.0 } else { 1.0 };
        let light = self.world.light();
        let mist = self.world.mist(self.mine().saturating_sub(1));
        self.sound.tell(&self.cues, 0.35 + 0.35 * light, mist, rope);
        // the night's air plays while the line rests, from the last signal read to the stationnaires' return
        self.sound.night(crate::sky::resting(self.world.clock));
    }

    /// One step of the line: the reader's stationnaire if they have left it alone, then the line.
    fn tick(&mut self, t: f64) {
        let mine = self.mine();
        if t - self.touched > IDLE && self.fingers.is_empty() {
            ai::keep(&mut self.world, mine, TICK);
        }
        self.salute_mine();
        if self.world.keeper {
            self.world.step(TICK);
        } else {
            self.world.follow(TICK);
        }
    }

    fn turn(&self) -> f32 {
        let s = (self.now - self.turning) as f32;
        if !(0.0..1.6).contains(&s) {
            return 0.0;
        }
        (1.0 - ((s - 0.6) / 0.6).abs()).clamp(0.0, 1.0)
    }
}

impl Toy for Chappe {
    fn new(ctx: &mut Ctx) -> anyhow::Result<Self> {
        let mut world = World::new(SEED, ALONE);
        world.events.clear();
        let hand = world.towers[ALONE].ang;
        Ok(Chappe {
            world,
            cloth: Cloth::new(&ctx.gpu),
            sound: sound::Sound::default(),
            at: Self::layout(ctx),
            ppp: ctx.ppp,
            fingers: Vec::with_capacity(FINGERS),
            hand,
            held: [None; 3],
            touched: 0.0,
            now: 0.0,
            time: 0.0,
            before_salute: None,
            seat: None,
            was_seat: 0,
            left: -1e9,
            last: [0; TOWERS],
            heard: [-1e9; TOWERS],
            adopted: false,
            sent: None,
            sent_t: -1e9,
            snap_t: -1e9,
            turning: -1e9,
            cues: Vec::with_capacity(64),
            ticker: line::Ticker::default(),
            frame_events: Vec::with_capacity(line::MAX_EVENTS),
        })
    }

    fn warm(&mut self, _ctx: &mut Ctx) -> bool {
        self.cloth.ready()
    }

    fn resize(&mut self, ctx: &mut Ctx) {
        self.at = Self::layout(ctx);
        self.ppp = ctx.ppp;
    }

    fn pointer(&mut self, _ctx: &mut Ctx, e: PointerEvent) {
        self.press(e);
    }

    fn update(&mut self, ctx: &mut Ctx, t: f64, dt: f64) {
        let dt = dt.clamp(0.0, 0.1);
        self.now = t;
        self.time = (self.time + dt as f32) % 3600.0;
        self.at = Self::layout(ctx);
        self.together(ctx);
        let mut events = std::mem::take(&mut self.frame_events);
        events.clear();
        for _ in 0..self.ticker.ticks(dt) {
            self.tick(t);
            for e in self.world.events.drain(..) {
                if events.len() < line::MAX_EVENTS {
                    events.push(e);
                }
            }
        }
        self.move_hand(dt as f32);
        self.send_mine(ctx);
        self.feel(ctx, &events);
        self.hear(&events);
        self.frame_events = events;
    }

    fn draw(&mut self, ctx: &mut Ctx, target: &wgpu::TextureView) {
        let mut enc = ctx
            .gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("chappe"),
            });
        let mut slots = [([0.0f32; 2], 0.0f32, false); 5];
        for (i, s) in slots.iter_mut().enumerate() {
            let (p, k) = self.at.slot(i);
            *s = (p, k, false);
        }
        for seen in self.at.seen(self.mine()) {
            slots[seen.slot].2 = true;
        }
        self.cloth.paint(&ctx.gpu, &mut enc, &self.at, &slots, SEED);
        let look = hall::Look {
            world: &self.world,
            at: &self.at,
            mine: self.mine(),
            seat: self.seat,
            last: &self.last,
            time: if ctx.reduce_motion { 0.0 } else { self.time },
            ppp: self.ppp as f32,
            turn: self.turn(),
            hand: self.hand,
            was_seat: self.was_seat,
            left: self.left,
        };
        let h = hall::hall(&look);
        self.cloth.show(&ctx.gpu, &mut enc, target, &self.at, &h);
        ctx.gpu.queue.submit([enc.finish()]);
    }

    fn synth(&mut self) -> Option<Box<dyn Synth>> {
        Some(self.sound.synth())
    }

    fn save(&self) -> Option<String> {
        Some(format!(
            "{{\"best\":{}}}",
            self.world.best.max(self.world.today)
        ))
    }

    fn restore(&mut self, _ctx: &mut Ctx, saved: &str) {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(saved) {
            if let Some(b) = v.get("best").and_then(|b| b.as_u64()) {
                self.world.best = b.min(99) as u32;
            }
        }
    }

    fn anchors(&self) -> Vec<(String, [f64; 2])> {
        let k = self.ppp;
        if k <= 0.0 {
            return Vec::new();
        }
        let pt = |q: [f32; 2]| [q[0] as f64 / k, q[1] as f64 / k];
        let mid = |a: [f32; 2], b: [f32; 2]| pt([(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5]);
        // the manipulator's pieces, where a finger works them
        let s = self.at.hand(self.mine());
        let t = &self.world.towers[self.mine()];
        let now = scene::pieces(&s, self.hand);
        // where the wings' tips go to copy the station before (the beam at work, as it is while forming)
        let copy = self
            .world
            .towers
            .get(self.mine().wrapping_sub(1))
            .map(|u| u.want)
            .unwrap_or(t.want);
        let aim = scene::pieces(&s, copy.working().angles());
        let along =
            |a: [f32; 2], b: [f32; 2]| pt([a[0] + (b[0] - a[0]) * 0.8, a[1] + (b[1] - a[1]) * 0.8]);
        let mut out = vec![
            (
                "beam".into(),
                pt([
                    s.pivot[0] + (now.right[0] - s.pivot[0]) * 0.4,
                    s.pivot[1] + (now.right[1] - s.pivot[1]) * 0.4,
                ]),
            ),
            ("left wing".into(), mid(now.left, now.left_tip)),
            ("right wing".into(), mid(now.right, now.right_tip)),
            ("left copy".into(), along(aim.left, aim.left_tip)),
            ("right copy".into(), along(aim.right, aim.right_tip)),
        ];
        for seen in self.at.seen(self.mine()) {
            if seen.slot == 1 {
                out.push(("before".into(), pt(seen.pivot)));
            }
            if seen.slot == 0 {
                out.push(("machine".into(), pt(seen.pivot)));
            }
        }
        out
    }

    fn demo(&self, _ctx: &Ctx) -> Option<Demo> {
        let a = self.anchors();
        let get = |n: &str| a.iter().find(|(k, _)| k == n).map(|(_, p)| *p);
        Some(Demo::new(
            "Copy the tower before you, then tap the beam.",
            vec![
                Stroke::drag(0.4, 0.9, get("left wing")?, get("left copy")?),
                Stroke::drag(1.7, 0.9, get("right wing")?, get("right copy")?),
                Stroke::tap(3.1, get("beam")?),
            ],
        ))
    }

    fn rules(&self) -> Option<Rules> {
        Some(Rules::lines(museum::RULES))
    }

    fn style(&self) -> Option<Style> {
        Some(Style {
            name: "the Diorama",
            maker: "Louis Daguerre and Charles-Marie Bouton",
            place: "Paris",
            year: 1822,
        })
    }

    fn museum(&self) -> Vec<Exhibit> {
        museum::museum()
    }

    fn switches(&self) -> Vec<Switch> {
        Switch::all(&line::RULES, &self.world.on)
    }

    fn set_switch(&mut self, ctx: &mut Ctx, i: usize, on: bool) {
        if i < self.world.on.len() {
            self.world.on[i] = on;
            ctx.together.send(net::rule(i, on));
        }
    }

    fn together(&self) -> Option<Together> {
        Some(Together::new("chappe", net::MOST))
    }
}

/// Who keeps each station, from the seats in the room (alone: the reader keeps `mine`).
pub fn keeps(here: &[u8], alone: Option<usize>) -> [Keep; TOWERS] {
    let mut k = [Keep::Itself; TOWERS];
    if let Some(m) = alone {
        k[m] = Keep::Seat(0);
        return k;
    }
    for &s in here {
        if let Some(t) = net::tower_of(s) {
            k[t] = Keep::Seat(s);
        }
    }
    k
}

toy_kit::ios_shell!(Chappe);
