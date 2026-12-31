//! A crowd for the harness (`chorus-crowd`, tools/toys/chorus/crowd.sh): a stand-in for the world's line with
//! `n` strangers on it, so the toy can be filmed as it looks with a crowd. Each stranger arrives in the first
//! seconds, puts a bird on some land, asks it to sing now and then, moves it once in a while, and a few leave;
//! one sends junk. It speaks the same messages as the real line would carry (world.rs), to a toy that is the
//! keeper (seat 0). Never used by the toy on a phone: only when the harness sets [`CROWD`] before it opens.

use crate::world::{encode, Msg, Net};

use std::sync::atomic::{AtomicU32, Ordering};

/// How many strangers the harness asks for (0: none, the real line or no one).
pub static CROWD: AtomicU32 = AtomicU32::new(0);

pub fn wanted() -> u32 {
    CROWD.load(Ordering::Relaxed)
}

struct Stranger {
    seat: u32,
    arrive: f64,
    leave: f64,
    lon: f64,
    lat: f64,
    next_call: f64,
    next_still: f64,
    moved: bool,
    /// its last sequence number
    q: u32,
}

pub struct Crowd {
    strangers: Vec<Stranger>,
    rng: u32,
    t: f64,
    inbox: Vec<(u32, String)>,
}

impl Crowd {
    /// `sites` are land places (lon, lat) for their birds (the harness gives those on the side of the Earth in
    /// view, so the film shows the crowd).
    pub fn new(n: u32, sites: &[(f64, f64)]) -> Crowd {
        let mut rng = 0x00C2_0D05u32;
        let mut next = move || {
            rng ^= rng << 13;
            rng ^= rng >> 17;
            rng ^= rng << 5;
            (rng >> 8) as f64 / (1u32 << 24) as f64
        };
        let strangers = (0..n)
            .map(|i| {
                let k = (next() * sites.len().max(1) as f64) as usize;
                let (lon, lat) = sites.get(k).copied().unwrap_or((0.0, 0.0));
                Stranger {
                    seat: 1 + i,
                    arrive: 0.3 + next() * 5.0,
                    leave: if i % 9 == 4 {
                        8.0 + next() * 6.0
                    } else {
                        f64::INFINITY
                    },
                    lon,
                    lat,
                    next_call: 2.0 + next() * 12.0,
                    next_still: 0.0,
                    moved: i % 7 != 3,
                    q: 0,
                }
            })
            .collect();
        Crowd {
            strangers,
            rng: 0x5EED_0007,
            t: 0.0,
            inbox: Vec::new(),
        }
    }

    fn roll(&mut self) -> f64 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        (self.rng >> 8) as f64 / (1u32 << 24) as f64
    }

    /// The crowd's clock moves (the toy tells it its seconds).
    pub fn tick(&mut self, t: f64) {
        self.t = t;
        let mut out = Vec::new();
        let mut rolls = Vec::new();
        for _ in 0..self.strangers.len() * 2 {
            rolls.push(self.roll());
        }
        for (i, s) in self.strangers.iter_mut().enumerate() {
            if t < s.arrive || t >= s.leave {
                continue;
            }
            if !s.moved && t > s.arrive + 9.0 {
                s.moved = true;
                s.lon = (s.lon + 6.0).min(180.0);
                s.next_still = t;
            }
            if t >= s.next_still {
                s.q += 1;
                let m = Msg::Bird {
                    x: (s.lon * 100.0).round() as i32,
                    y: (s.lat * 100.0).round() as i32,
                    s: crate::birds::kind_at(s.lon, s.lat) as u8,
                    q: s.q,
                };
                out.push((s.seat, encode(&m)));
                s.next_still = t + 5.0;
            }
            if t >= s.next_call {
                s.q += 1;
                out.push((
                    s.seat,
                    encode(&Msg::Call {
                        n: (rolls[2 * i] * 1e9) as u32,
                        q: s.q,
                    }),
                ));
                s.next_call = t + 6.0 + rolls[2 * i + 1] * 14.0;
            }
        }
        // one stranger who sends nothing a toy should take
        if rolls.first().is_some_and(|r| *r < 0.05) {
            out.push((
                1,
                "{\"k\":\"b\",\"x\":1e400,\"y\":0,\"s\":99,\"q\":1}".to_string(),
            ));
        }
        self.inbox.extend(out);
    }
}

/// The crowd as the toy's line, shared with the harness that moves its clock.
pub struct CrowdNet(pub std::sync::Arc<std::sync::Mutex<Crowd>>);

impl Net for CrowdNet {
    fn me(&self) -> u32 {
        0
    }
    fn here(&self) -> Vec<u32> {
        self.0.lock().map(|c| c.here()).unwrap_or_default()
    }
    fn keeper(&self) -> bool {
        true
    }
    fn send(&mut self, _text: String) {}
    fn take(&mut self) -> Vec<(u32, String)> {
        self.0
            .lock()
            .map(|mut c| std::mem::take(&mut c.inbox))
            .unwrap_or_default()
    }
}

impl Crowd {
    fn here(&self) -> Vec<u32> {
        let t = self.t;
        let mut h = vec![0];
        h.extend(
            self.strangers
                .iter()
                .filter(|s| t >= s.arrive && t < s.leave)
                .map(|s| s.seat),
        );
        h
    }
}
