//! The two players and the cycle. Each seat is one mbira and one part (the near one kushaura, the far one
//! kutsinhira). Left alone, a part is played by a pair of junk hands. A person who touches a seat's keys
//! hears every key at once, as touched; while they play, the hands give the part over to them: the more of
//! its notes they find on its pulses, the quieter the hands, until the part is theirs alone. A key that will
//! be the part's next note catches the lamp, for anyone who wants to follow.

use crate::music::{self, CYCLE, PULSE};
use crate::scene;
use crate::sound::{Pluck, Sound};

/// How far ahead (s) a pulse's notes go to the synth, which plays them at their exact sample.
const LEAD: f64 = 0.06;
/// A note found within this of its pulse is the part's (s).
const WINDOW: f64 = 0.13;
/// A seat no one has touched for this long is the hands' again (s).
const IDLE: f64 = 5.0;

/// One key's last pluck, for the picture.
#[derive(Clone, Copy, Debug)]
pub struct Struck {
    pub at: f64,
    pub vel: f32,
}

impl Default for Struck {
    fn default() -> Self {
        Struck {
            at: -100.0,
            vel: 0.0,
        }
    }
}

/// A seat's player.
#[derive(Clone, Copy, Debug)]
pub struct Player {
    /// when a person last touched this seat's keys
    pub touched: f64,
    /// how much of the part is theirs (0 the hands', 1 theirs)
    pub engage: f64,
    /// when each key was last plucked by the person
    pub mine: [f64; 15],
    /// the hands: how much they are there (0..1)
    pub hands: f64,
    /// the part's next note and its time, for the lamp's glint
    pub cue: Option<(usize, f64)>,
}

impl Default for Player {
    fn default() -> Self {
        Player {
            touched: -100.0,
            engage: 0.0,
            mine: [-100.0; 15],
            hands: 1.0,
            cue: None,
        }
    }
}

impl Player {
    pub fn active(&self, t: f64) -> bool {
        t - self.touched < IDLE
    }
}

/// A part's note that was due, for matching a person's late notes to it.
#[derive(Clone, Copy, Debug)]
struct Due {
    at: f64,
    key: usize,
    found: bool,
}

pub struct Band {
    /// the cycle's start (s) and the next pulse to send
    pub t0: f64,
    pub next: i64,
    pub players: [Player; 2],
    pub struck: [[Struck; 15]; 2],
    due: [[Due; 6]; 2],
    /// the switches: the answer a pulse behind (else in unison with the lead)
    pub interlock: bool,
    /// the last knock on each instrument, the last shake of each hosho, and when a person last shook one
    pub knocked: [Struck; 2],
    pub shaken: [Struck; 2],
    pub shook: f64,
}

impl Band {
    pub fn new(t0: f64) -> Band {
        Band {
            t0,
            next: 0,
            players: [Player::default(); 2],
            struck: [[Struck::default(); 15]; 2],
            due: [[Due {
                at: -100.0,
                key: 0,
                found: true,
            }; 6]; 2],
            interlock: true,
            knocked: [Struck::default(); 2],
            shaken: [Struck::default(); 2],
            shook: -100.0,
        }
    }

    /// A knuckle knocks instrument `m`'s wood.
    pub fn knock(&mut self, sound: &Sound, m: usize, at: f64) {
        self.players[m].touched = at;
        self.knocked[m] = Struck { at, vel: 0.8 };
        sound.pluck(Pluck {
            m: m as u8,
            k: crate::sound::KNOCK,
            vel: 0.8,
            at,
        });
    }

    /// A person shakes the hosho (the one on the side they touched).
    pub fn shake(&mut self, sound: &Sound, h: usize, at: f64) {
        self.shook = at;
        self.shake_at(sound, h, 0.9, at);
    }

    fn shake_at(&mut self, sound: &Sound, h: usize, vel: f32, at: f64) {
        self.shaken[h] = Struck { at, vel };
        sound.pluck(Pluck {
            m: h as u8,
            k: crate::sound::SHAKE,
            vel,
            at,
        });
    }

    pub fn pulse_at(&self, p: i64) -> f64 {
        self.t0 + p as f64 * PULSE
    }

    /// Whether the answer plays its high line: when the hands play alone, or a person has found the part.
    fn full(&self, t: f64) -> bool {
        self.players.iter().all(|p| !p.active(t) || p.engage > 0.45)
    }

    /// A person plucked key `k` on seat `m` at `at`: it sounds now.
    pub fn touch(&mut self, sound: &Sound, m: usize, k: usize, vel: f32, at: f64) {
        let pl = &mut self.players[m];
        pl.touched = at;
        pl.mine[k] = at;
        self.struck[m][k] = Struck { at, vel };
        sound.pluck(Pluck {
            m: m as u8,
            k: k as u8,
            vel,
            at,
        });
        // a late note of the part: found
        for d in &mut self.due[m] {
            if !d.found && d.key == k && (at - d.at).abs() < WINDOW {
                d.found = true;
                self.players[m].engage = (self.players[m].engage + 0.2).min(1.0);
                return;
            }
        }
    }

    /// The pulses up to now (and a little ahead) to the synth; the hands' parts and the people's.
    pub fn run(&mut self, sound: &Sound, t: f64, dt: f64) {
        // a clock jump (a restore, a long pause): the cycle starts again from here
        if self.pulse_at(self.next) < t - 1.0 || self.pulse_at(self.next) > t + 2.0 {
            self.t0 = t;
            self.next = 0;
        }
        while self.pulse_at(self.next) <= t + LEAD {
            let p = self.next;
            self.next += 1;
            let at = self.pulse_at(p);
            let full = self.full(t);
            // the hosho keep the beat (three pulses), the second hand just before it, unless a person has them
            if t - self.shook > IDLE {
                match p.rem_euclid(3) {
                    0 => self.shake_at(sound, 0, 0.75, at),
                    2 => self.shake_at(sound, 1, 0.3, at),
                    _ => {}
                }
            }
            for m in 0..2 {
                if let Some(n) =
                    music::part(m, p.rem_euclid(CYCLE as i64) as usize, self.interlock, full)
                {
                    self.play_due(sound, m, n, at, t);
                }
            }
        }
        for m in 0..2 {
            let pl = &mut self.players[m];
            let active = pl.active(t);
            // a part given back: the hands come back; a person playing: they lift off the keys at once and
            // draw back as the part becomes the person's, gone when it is all theirs
            let want = if active {
                0.7 * (1.0 - pl.engage / 0.75).clamp(0.0, 1.0)
            } else {
                1.0
            };
            let tau = if want < pl.hands { 0.25 } else { 0.8 };
            pl.hands += (want - pl.hands) * (1.0 - (-dt / tau).exp());
            if !active {
                pl.engage *= (-dt / 3.0).exp();
            }
            // the misses: a due note of the part that passed while the person played
            for d in &mut self.due[m] {
                if !d.found && t - d.at > WINDOW {
                    d.found = true;
                    if active {
                        pl.engage = (pl.engage - 0.05).max(0.0);
                    }
                }
            }
            let cue = self.next_note(m, t);
            self.players[m].cue = cue;
        }
    }

    /// The part's note on its pulse: the hands play it (as loudly as the part is still theirs), unless the
    /// person just played it themselves.
    fn play_due(&mut self, sound: &Sound, m: usize, n: music::Note, at: f64, t: f64) {
        let pl = &mut self.players[m];
        let early = at - pl.mine[n.key];
        let active = pl.active(t);
        if active {
            if let Some(d) = self.due[m].iter_mut().min_by(|a, b| a.at.total_cmp(&b.at)) {
                *d = Due {
                    at,
                    key: n.key,
                    found: false,
                };
            }
            if (0.0..WINDOW).contains(&early) {
                // played a little before its pulse: the part's, and the hands keep out of it
                pl.engage = (pl.engage + 0.2).min(1.0);
                if let Some(d) = self.due[m].iter_mut().find(|d| d.at == at) {
                    d.found = true;
                }
                return;
            }
        }
        let gain = if active {
            0.5 * (1.0 - pl.engage).powi(2)
        } else {
            1.0
        };
        if gain < 0.04 {
            return;
        }
        // a hand is never quite on the pulse (a few ms either way, the same each cycle)
        let h = ((n.key * 31 + m * 17) as f64 * 1.37).sin() * 0.004;
        let vel = n.vel * gain as f32;
        sound.pluck(Pluck {
            m: m as u8,
            k: n.key as u8,
            vel,
            at: at + h,
        });
        self.struck[m][n.key] = Struck { at: at + h, vel };
    }

    /// The part's next note on seat `m` from `t`, within a second.
    pub fn next_note(&self, m: usize, t: f64) -> Option<(usize, f64)> {
        let first = ((t - self.t0) / PULSE).ceil() as i64;
        (first..first + 8).find_map(|p| {
            let at = self.pulse_at(p);
            music::part(m, p.rem_euclid(CYCLE as i64) as usize, self.interlock, true)
                .map(|n| (n.key, at))
        })
    }

    /// Where finger `f` of seat `m`'s hands is (the key it last played and the one it plays next, with their
    /// times), for the picture.
    pub fn finger(&self, m: usize, f: usize, t: f64) -> ((usize, f64), (usize, f64)) {
        let now = ((t - self.t0) / PULSE).floor() as i64;
        let find = |from: i64, step: i64| {
            (0..25).find_map(|i| {
                let p = from + i * step;
                music::part(m, p.rem_euclid(CYCLE as i64) as usize, self.interlock, true)
                    .filter(|n| scene::finger_of(n.key) == f)
                    .map(|n| (n.key, self.pulse_at(p)))
            })
        };
        let last =
            find(now, -1).unwrap_or(([music::key(5), music::key(11), music::key(8)][f], t - 1.0));
        let next = find(now + 1, 1).unwrap_or((last.0, t + 1.0));
        (last, next)
    }
}
