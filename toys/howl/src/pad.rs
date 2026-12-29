//! A phone in the hand, round the big screen: its wolf's howl, made and heard here (the room's phones are
//! the chorus), and told to the screen. Its finger is the howl: down to howl, its height the note (higher
//! up, higher), up to stop. What the screen says comes back as the wolf's number, the round and the notes
//! of the others, so the phone can warn its wolf, at once, when it sits on another's note.

use crate::room::{Says, World};
use crate::voice::{self, Voice, UNISON};
use toy_kit::together::Line;

/// A word to the screen at most this often while the note moves (s), and at least this often while held.
const MOVE_EVERY: f64 = 0.15;
const HELD_EVERY: f64 = 0.5;
/// The screen counts as away after this long without its word (s).
const AWAY: f64 = 3.0;

pub struct Pad {
    pub voice: Voice,
    /// the finger: its id, and the pitch it asks
    pub finger: Option<u64>,
    pub aim: f32,
    sent_at: f64,
    sent_p: f32,
    sent_on: bool,
    /// the screen's last word and when
    pub world: Option<World>,
    pub heard_at: f64,
    /// on another wolf's note now (from the notes the screen last said), and since when
    pub near: bool,
    pub near_for: f32,
    /// the round when the last answer came, so it is told once
    pub told: Option<u32>,
    pub answered: Option<(u8, f64)>,
    /// how long this phone has howled in all (s), and for how long this howl: it is taught once, then
    /// the wolf and its ribbon teach
    pub held: f32,
    pub t: f64,
}

impl Default for Pad {
    fn default() -> Pad {
        Pad {
            voice: Voice::new(0.5),
            finger: None,
            aim: 0.5,
            sent_at: -9.0,
            sent_p: -1.0,
            sent_on: false,
            world: None,
            heard_at: -99.0,
            near: false,
            near_for: 0.0,
            told: None,
            answered: None,
            held: 0.0,
            t: 0.0,
        }
    }
}

impl Pad {
    /// The finger's height on the glass (0 the top) as a pitch: higher up, higher.
    pub fn pitch_at(y: f64, height: f64) -> f32 {
        let k = (y / height.max(1.0)) as f32;
        // the top and bottom tenth are the ends, so a thumb reaches both
        ((0.9 - k) / 0.8).clamp(0.0, 1.0)
    }

    pub fn down(&mut self, id: u64, p: f32) {
        self.finger = Some(id);
        self.aim = p;
        self.voice.hold(p);
    }

    pub fn moved(&mut self, id: u64, p: f32) {
        if self.finger == Some(id) {
            self.aim = p;
            self.voice.hold(p);
        }
    }

    pub fn up(&mut self, id: u64) {
        if self.finger == Some(id) {
            self.finger = None;
            self.voice.release();
        }
    }

    /// The screen is here and has spoken lately.
    pub fn screen_here(&self, line: &Line) -> bool {
        line.screen().is_some() && self.t - self.heard_at < AWAY && self.world.is_some()
    }

    /// This phone's wolf's number, once the screen has said it.
    pub fn number(&self, line: &Line) -> Option<u8> {
        self.world
            .as_ref()
            .and_then(|w| w.mine(line.me()))
            .map(|m| m.0)
    }

    pub fn update(&mut self, line: &mut Line, t: f64, dt: f32) -> Option<u8> {
        self.t = t;
        self.voice.step(dt);
        if self.finger.is_some() {
            self.held = (self.held + dt).min(1e6);
        }
        let screen = line.screen();
        let mut news = None;
        for m in line.take() {
            if Some(m.from) != screen {
                continue;
            }
            if let Some(w) = World::read(&m.text) {
                self.heard_at = t;
                if w.k == 4 && self.told != Some(w.r) {
                    self.told = Some(w.r);
                    self.answered = Some((w.a, t));
                    news = Some(w.a);
                }
                self.world = Some(w);
            }
        }
        let _ = line.take_news();
        self.warn(line, dt);
        self.tell(line, t);
        news
    }

    /// On another's note: any note the screen says that isn't this wolf's, within unison of this one's.
    fn warn(&mut self, line: &Line, dt: f32) {
        let me = self.number(line).unwrap_or(0) as u16;
        let p = self.voice.pitch;
        let near = self.voice.sounding()
            && self.world.as_ref().is_some_and(|w| {
                w.v.iter().any(|n| {
                    (n[0] != me || me == 0) && voice::cents(n[1] as f32 / 1000.0, p) < UNISON
                })
            });
        // (its own note comes back in the screen's list once it is heard there: a wolf with no number yet
        // could be warned of itself, so only one with a number is warned)
        let near = near && me != 0;
        if near {
            self.near_for += dt;
        } else {
            self.near_for = 0.0;
        }
        self.near = near;
    }

    fn tell(&mut self, line: &mut Line, t: f64) {
        if line.screen().is_none() {
            return;
        }
        let on = self.finger.is_some();
        let since = t - self.sent_at;
        let changed = on != self.sent_on;
        let moved = on && (self.aim - self.sent_p).abs() > 0.008 && since >= MOVE_EVERY;
        let keep = on && since >= HELD_EVERY;
        if changed || moved || keep || since < 0.0 {
            let s = Says {
                h: on as u8,
                p: (self.aim.clamp(0.0, 1.0) * 1000.0) as u16,
            };
            line.send(s.text());
            self.sent_at = t;
            self.sent_p = self.aim;
            self.sent_on = on;
        }
    }
}
