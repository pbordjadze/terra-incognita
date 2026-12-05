//! What's heard: a pianist in the hall playing to the film as it runs (`pianist.rs`) on an upright tuned to
//! Buganda's five equal steps (`piano.rs`), and under it the lake itself, as if the hall's doors were open
//! onto the shore (`shore.rs`): the swarm's whine, the water at the sand, a boat's outboard out on the lake,
//! the wind. The simulation tells them what is on the screen through `Ears`, lock-free.

use crate::pianist::Pianist;
use crate::piano::Piano;
use crate::shore::Shore;
use std::sync::Arc;
use toy_kit::voice::{soft, Ear};
use toy_kit::Synth;

/// What the pianist and the shore hear of the simulation.
#[derive(Default)]
pub struct Ears {
    /// How thick the swarm is over the lake, 0..1.
    pub thick: Ear,
    /// A finger stirring: how many flies it moves (0..1), where across (-1..1), how far out (m).
    pub stir: Ear,
    pub stir_pan: Ear,
    pub stir_z: Ear,
    /// The basket sweeping: how fast (0..1) and where across.
    pub sweep: Ear,
    pub sweep_pan: Ear,
    /// A finger come down (count) and where across.
    pub touches: Ear,
    pub touch_pan: Ear,
    /// Counts since last heard: puffs caught, cakes pressed, gusts, columns come up.
    pub caught: Ear,
    pub cakes: Ear,
    pub gusts: Ear,
    pub rises: Ear,
    pub rise_z: Ear,
    pub rise_pan: Ear,
    /// The outboard: how loud (nearness) and where across; the gust's strength now, 0..1.
    pub boat: Ear,
    pub boat_pan: Ear,
    pub wind: Ear,
}

pub fn synth(ears: Arc<Ears>) -> Box<dyn Synth> {
    Box::new(Hall {
        pianist: Pianist::new(ears.clone()),
        piano: Piano::new(),
        shore: Shore::new(),
        ears,
        k: 0,
    })
}

struct Hall {
    pianist: Pianist,
    piano: Piano,
    shore: Shore,
    ears: Arc<Ears>,
    k: u32,
}

impl Synth for Hall {
    fn render(&mut self, out: &mut [f32], channels: usize, rate: f64) {
        let ch = channels.max(1);
        let sr = rate as f32;
        self.piano.rate(sr);
        for frame in out.chunks_mut(ch) {
            // the pianist and the shore look at the screen every 64 samples (about a millisecond)
            if self.k.is_multiple_of(64) {
                self.pianist.think(&mut self.piano, 64.0 / sr);
                self.shore.look(&self.ears);
            }
            self.k = self.k.wrapping_add(1);
            let (pl, pr) = self.piano.tick(0.025);
            let (sl, sr2) = self.shore.tick(sr);
            let (l, r) = (soft((pl + sl) * 1.25), soft((pr + sr2) * 1.25));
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
