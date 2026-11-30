//! What's heard: the pianist in the hall, playing to the film as it runs (`pianist.rs`), on the hall's
//! tired upright (`piano.rs`), with the projector clattering behind. The simulation tells the pianist
//! what is on the screen through `Ears`, lock-free.

use crate::pianist::Pianist;
use crate::piano::Piano;
use std::sync::Arc;
use toy_kit::voice::{soft, Ear};
use toy_kit::Synth;

/// What the pianist watches.
#[derive(Default)]
pub struct Ears {
    /// Flies in the air, 0..1 of a thick swarm; and of those, the females high over the river.
    pub swarm: Ear,
    pub high: Ear,
    /// The river's skin of the dead, 0..1.
    pub spent: Ear,
    /// The evening's hour (CEST).
    pub hour: Ear,
    /// How fast a finger drags the evening (hours a second, + later), 0 when no finger drags.
    pub drag: Ear,
    /// The finger's shade on the water, 0..1.
    pub shade: Ear,
    /// Events since the pianist last looked: nymphs splitting, flowers, fish, gulls, flies taken, lays.
    pub splits: Ear,
    pub flowers: Ear,
    pub fish: Ear,
    pub gulls: Ear,
    pub taken: Ear,
    pub lays: Ear,
    /// Where the last fish or gull was, left to right (-1..1).
    pub at: Ear,
    /// The film running (1) or the hall dark between evenings (0).
    pub running: Ear,
}

pub fn synth(ears: Arc<Ears>) -> Box<dyn Synth> {
    Box::new(Hall {
        pianist: Pianist::new(ears.clone()),
        piano: Piano::new(),
        ears,
        k: 0,
    })
}

struct Hall {
    pianist: Pianist,
    piano: Piano,
    ears: Arc<Ears>,
    k: u32,
}

impl Synth for Hall {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let ch = channels.max(1);
        let sr = rate as f32;
        self.piano.rate(sr);
        let projector = 0.035 * self.ears.running.get().clamp(0.0, 1.0);
        for frame in out.chunks_mut(ch) {
            // the pianist thinks every 64 samples (about a millisecond)
            if self.k.is_multiple_of(64) {
                self.pianist.think(&mut self.piano, 64.0 / sr);
            }
            self.k = self.k.wrapping_add(1);
            let (l, r) = self.piano.tick(projector);
            let (l, r) = (soft(l * 0.9), soft(r * 0.9));
            if ch >= 2 {
                frame[0] = l;
                frame[1] = r;
                for c in frame.iter_mut().skip(2) {
                    *c = 0.0;
                }
            } else {
                frame[0] = 0.5 * (l + r);
            }
        }
    }
}
