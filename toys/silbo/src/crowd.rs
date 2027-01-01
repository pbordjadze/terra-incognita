//! The people on the two sides of the ravine and what their bodies say, so that a friend on another phone
//! is someone you can watch: across the ravine they walk in along the ridge and wave, raise an arm to call
//! "listen" before they whistle, put two fingers in their mouth while they do, raise an arm again when they
//! have picked a card, wave or shrug at the answer, and wave goodbye before they walk off down the slope. On your ledge you
//! cup a hand to your ear while a whistle comes, and answer the same way.

use crate::cels::Pose;
use crate::game::{Phase, SHEPHERD};
use crate::play::{Ev, Play};
use crate::sound::{Hit, Sound};
use crate::view::{far_top, Lay, SLOTS};

/// How long a friend takes to walk in along the ridge, to wave hello, to wave goodbye and to walk off (s).
const WALK_IN: f64 = 1.8;
const HELLO: f64 = 1.8;
const BYE: f64 = 1.3;
const WALK_OFF: f64 = 2.2;
/// How long an arm stays up after its card is picked (s).
const PICKED: f64 = 1.5;

/// A whistler across the ravine: whose, where, when they came (and went), and how they stand (eased).
#[derive(Clone, Debug)]
pub struct Far {
    pub seat: u8,
    pub slot: usize,
    pub came: f64,
    pub went: Option<f64>,
    pub picked: Option<f64>,
    pub pose: Pose,
}

/// Where a far figure stands now: its feet (px), height (px), which way it faces, its step, its opacity.
#[derive(Clone, Copy, Debug)]
pub struct Stand {
    pub feet: [f32; 2],
    pub tall: f32,
    pub facing: f32,
    pub walk: Option<f32>,
    pub alpha: f32,
}

impl Far {
    pub fn gone(&self) -> bool {
        self.went.is_some()
    }

    pub fn stand(&self, lay: &Lay, t: f64) -> Stand {
        let home = SLOTS[self.slot.min(3)];
        let into = ((t - self.came) / WALK_IN).clamp(0.0, 1.0) as f32;
        let out = self
            .went
            .map(|w| ((t - w - BYE) / WALK_OFF).clamp(0.0, 1.0) as f32)
            .unwrap_or(0.0);
        let ease = |u: f32| u * u * (3.0 - 2.0 * u);
        let x = home + 0.16 * (1.0 - ease(into)) - 0.22 * ease(out);
        let walking = into < 1.0 || out > 0.0;
        let (_, tall) = lay.far(self.slot);
        Stand {
            feet: [x * lay.w, far_top(x) * lay.h],
            tall,
            facing: -1.0,
            walk: walking.then_some((t * 1.6).fract() as f32),
            alpha: (into * 4.0).min(1.0) * (1.0 - ((out - 0.75) * 4.0).clamp(0.0, 1.0)),
        }
    }

    /// The mouth (px), where a whistle leaves from.
    pub fn mouth(&self, lay: &Lay, t: f64) -> [f32; 2] {
        let s = self.stand(lay, t);
        [
            s.feet[0] + s.facing * 0.1 * s.tall,
            s.feet[1] - 0.86 * s.tall,
        ]
    }
}

/// Everyone across the ravine, and you.
pub struct Crowd {
    pub far: Vec<Far>,
    pub near: Pose,
    /// when I last picked a card, for my own raised arm
    my_pick: Option<f64>,
    turn: u32,
}

impl Default for Crowd {
    fn default() -> Crowd {
        Crowd {
            far: vec![Far {
                seat: SHEPHERD,
                slot: 0,
                came: -100.0,
                went: None,
                picked: None,
                pose: Pose::default(),
            }],
            near: Pose::default(),
            my_pick: None,
            turn: u32::MAX,
        }
    }
}

/// How a seat takes the answer while it shows: 1 a wave, -1 a shrug, 0 nothing to say.
fn answer(g: &crate::game::Game, seat: u8) -> f32 {
    if g.phase != Phase::Reveal {
        return 0.0;
    }
    if seat == g.who {
        return if g.got == Some(true) { 1.0 } else { -1.0 };
    }
    match g.guesses.iter().find(|(s, _)| *s == seat) {
        Some((_, c)) if *c == g.at => 1.0,
        Some(_) => -1.0,
        None => 0.0,
    }
}

fn ease(v: &mut f32, to: f32, k: f32) {
    *v += (to - *v) * k;
}

impl Crowd {
    /// A friend came or went, or we are alone again.
    pub fn news(&mut self, ev: &[Ev], play: &Play, t: f64, sound: &Sound) {
        for e in ev {
            match *e {
                Ev::Came(s) => self.arrive(s, t, sound),
                Ev::Went(s) => self.leave(|f| f.seat == s, t),
                Ev::Alone => self.leave(|f| f.seat != SHEPHERD, t),
                Ev::Joined => {}
            }
        }
        // a friend already here when we joined gets their figure too
        for s in play.here.clone() {
            if s != play.me {
                self.arrive(s, t, sound);
            }
        }
        // and a friend whose seat is now mine (a reconnect renumbered us) is no longer across
        let me = play.me;
        self.leave(|f| f.seat == me, t);
        self.far
            .retain(|f| f.went.is_none_or(|w| t - w < BYE + WALK_OFF + 0.2));
    }

    fn arrive(&mut self, s: u8, t: f64, sound: &Sound) {
        if s == SHEPHERD || self.far.iter().any(|f| f.seat == s && !f.gone()) {
            return;
        }
        let used: Vec<usize> = self.far.iter().map(|f| f.slot).collect();
        let slot = (1..4).find(|k| !used.contains(k)).unwrap_or(3);
        self.far.push(Far {
            seat: s,
            slot,
            came: t,
            went: None,
            picked: None,
            pose: Pose::default(),
        });
        sound.hit(Hit::Bell {
            pan: SLOTS[slot] * 2.0 - 1.0,
            vel: 0.7,
        });
    }

    fn leave(&mut self, which: impl Fn(&Far) -> bool, t: f64) {
        for f in self.far.iter_mut().filter(|f| which(f) && !f.gone()) {
            f.went = Some(t);
        }
    }

    /// I picked a card.
    pub fn picked(&mut self, t: f64) {
        self.my_pick = Some(t);
    }

    /// Everyone's poses, eased toward what the turn has them doing; a friend's new pick is knocked.
    pub fn update(&mut self, play: &Play, t: f64, dt: f32, sound: &Sound) {
        let g = &play.game;
        if self.turn != g.turn {
            self.turn = g.turn;
            self.my_pick = None;
            for f in &mut self.far {
                f.picked = None;
            }
        }
        let sounding = play.sounding();
        let k = (dt * 6.0).min(1.0);
        // my whistle on its way to whoever listens across, and just landed there
        let flying = play.flight().filter(|fl| fl.landed.is_none_or(|a| a < 0.7));
        let mine_flying = g.who == play.me && flying.is_some();
        let listener = self.listener().map(|f| f.seat);
        for f in &mut self.far {
            if f.picked.is_none() && g.guesses.iter().any(|(s, _)| *s == f.seat) {
                f.picked = Some(t);
                let x = f.stand(&Lay::unit(), t).feet[0];
                sound.hit(Hit::Tap { pan: x * 2.0 - 1.0 });
            }
            let mine = g.who == f.seat && g.phase == Phase::Listen;
            let calling = mine && !sounding && !g.done;
            let raised = f.picked.is_some_and(|p| t - p < PICKED);
            let hello = t - f.came > WALK_IN && t - f.came < WALK_IN + HELLO;
            let bye = f.went.is_some_and(|w| t - w < BYE);
            let a = answer(g, f.seat);
            let hearing = mine_flying && listener == Some(f.seat);
            // the whistler, understood, swings his hat
            let doff = a > 0.0 && f.seat == g.who && g.clock < 2.6;
            let p = &mut f.pose;
            p.t = t as f32;
            ease(&mut p.whistle, f32::from(u8::from(mine && sounding)), k);
            ease(&mut p.ear, f32::from(u8::from(hearing)), k);
            ease(&mut p.doff, f32::from(u8::from(doff)), k);
            ease(&mut p.hail, f32::from(u8::from(calling || raised)), k);
            ease(&mut p.nod, f32::from(u8::from(raised)), k);
            ease(
                &mut p.wave,
                f32::from(u8::from((hello || bye || a > 0.0) && !doff)),
                k,
            );
            ease(&mut p.shrug, f32::from(u8::from(a < 0.0)), k);
        }
        self.near_pose(play, t, k, sounding);
    }

    /// My own pose on the ledge.
    fn near_pose(&mut self, play: &Play, t: f64, k: f32, sounding: bool) {
        let g = &play.game;
        let me = play.me;
        let n = &mut self.near;
        n.t = t as f32;
        let whistling = play.finger.is_some();
        // a whistle from across: an ear cupped while it comes, and a start when it lands
        let fl = play.flight().filter(|_| g.who != me);
        let hearing =
            (sounding || fl.is_some_and(|f| f.landed.is_none_or(|a| a < 0.8))) && g.who != me;
        let landed = fl.and_then(|f| f.landed).is_some_and(|a| a < 0.5);
        let raised = self.my_pick.is_some_and(|p| t - p < PICKED);
        let a = answer(g, me);
        ease(&mut n.whistle, f32::from(u8::from(whistling)), k);
        ease(&mut n.ear, f32::from(u8::from(hearing && !whistling)), k);
        ease(&mut n.hail, f32::from(u8::from(raised)), k);
        ease(&mut n.nod, f32::from(u8::from(landed)), (k * 2.0).min(1.0));
        let doff = answer(g, me) > 0.0 && g.who == me && g.clock < 2.6;
        ease(&mut n.doff, f32::from(u8::from(doff)), k);
        ease(&mut n.wave, f32::from(u8::from(a > 0.0)), k);
        ease(&mut n.shrug, f32::from(u8::from(a < 0.0)), k);
    }

    /// The figure whistling this turn across the ravine, if any.
    pub fn whistler(&self, play: &Play) -> Option<&Far> {
        self.far
            .iter()
            .find(|f| f.seat == play.game.who && !f.gone())
    }

    /// Who my whistle flies to: the first friend across, else the shepherd.
    pub fn listener(&self) -> Option<&Far> {
        self.far
            .iter()
            .find(|f| f.seat != SHEPHERD && !f.gone())
            .or_else(|| self.far.iter().find(|f| f.seat == SHEPHERD))
    }
}
