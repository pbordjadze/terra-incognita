//! A crowd of strangers for the check (`floatees-crowd`, tools/toys/floatees/crowd.sh): a `Net` on which I am
//! the keeper and `n` others share the sea, each dropping its toy somewhere in the North Pacific and now and
//! then again, a few leaving and others arriving, as the monkey plays. Their messages go through the same
//! `decode` and keeper as real ones would.

use crate::drift::{hash, unit};
use crate::world::{encode, Msg, Net};

pub struct Crowd {
    here: Vec<u32>,
    next: u32,
    frame: u64,
    seed: u32,
}

impl Crowd {
    pub fn new(n: usize) -> Crowd {
        Crowd {
            here: (0..=n as u32).collect(),
            next: n as u32 + 1,
            frame: 0,
            seed: 0xC0D,
        }
    }

    fn place(&mut self) -> (f32, f32) {
        self.seed = hash(self.seed, 41);
        let lon = 150.0 + 80.0 * (0.5 + 0.5 * unit(self.seed, 1));
        let lat = 22.0 + 34.0 * (0.5 + 0.5 * unit(self.seed, 2));
        ((lon + 180.0) % 360.0 - 180.0, lat)
    }
}

impl Net for Crowd {
    fn me(&self) -> u32 {
        0
    }
    fn here(&self) -> Vec<u32> {
        self.here.clone()
    }
    fn keeper(&self) -> bool {
        true
    }
    fn send(&mut self, _text: String) {}
    fn take(&mut self) -> Vec<(u32, String)> {
        self.frame += 1;
        let mut out = Vec::new();
        // every few seconds someone leaves and someone else arrives
        if self.frame % 300 == 150 && self.here.len() > 2 {
            let i = 1 + (hash(self.frame as u32, 5) as usize % (self.here.len() - 1));
            self.here.remove(i);
            self.here.push(self.next);
            self.next += 1;
        }
        let seats: Vec<u32> = self.here.iter().copied().filter(|&s| s != 0).collect();
        for s in seats {
            // each drops its toy once soon after it comes, and again about once a minute
            let first = self.frame == 2 + (s as u64 % 40);
            if first || hash(s, self.frame as u32).is_multiple_of(3600) {
                let (x, y) = self.place();
                out.push((s, encode(&Msg::Drop { x, y })));
            }
        }
        out
    }
}
