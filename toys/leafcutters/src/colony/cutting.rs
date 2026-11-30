//! The cutting: finding a leaf on the plant or one dropped on the trail, the cut itself, and the call
//! a cutter sends through the leaf.

use super::*;

impl Colony {
    /// A dropped leaf lying where the ant is, that it hasn't passed yet.
    pub(super) fn dropped_here(&self, a: &Ant, leaves: &Leaves) -> Option<usize> {
        leaves.leaves.iter().enumerate().find_map(|(k, l)| {
            let s = l.on_trail?;
            let near = (s - a.s).abs() < 36.0;
            (near && l.fall.is_none() && l.gone.is_none() && a.passed != Some(k)).then_some(k)
        })
    }

    /// A sapling leaf to cut: one with paper left, the ant's own choice among them.
    pub(super) fn plant_leaf(&mut self, leaves: &Leaves, id: u32) -> Option<usize> {
        let ok: Vec<usize> = (0..leaves.leaves.len())
            .filter(|&k| {
                let l = &leaves.leaves[k];
                l.on_trail.is_none()
                    && l.gone.is_none()
                    && l.left > crate::leaf::SPENT
                    && l.grow >= 1.0
                    && l.cutters < 6
            })
            .collect();
        if ok.is_empty() {
            return None;
        }
        let r = (self.rng.bits() ^ id) as usize;
        Some(ok[r % ok.len()])
    }

    pub(super) fn go_cut(
        &mut self,
        a: &mut Ant,
        world: &World,
        leaves: &mut Leaves,
        atlas: &crate::cut::Atlas,
        l: usize,
        from_s: f32,
    ) -> bool {
        let from = world.at(from_s).p;
        if let Some(sp) = leaves.spot(atlas, l, from) {
            a.spot = Some(sp);
            a.job = Job::ToSpot { from_s, u: 0.0 };
            leaves.leaves[l].cutters += 1;
        } else if from_s >= world.len() - 1.0 {
            a.dir = -1.0;
        }
        false
    }

    #[allow(clippy::too_many_arguments)] // as walk
    pub(super) fn go_to_spot(
        &mut self,
        a: &mut Ant,
        world: &World,
        leaves: &mut Leaves,
        from_s: f32,
        u: f32,
        base: f32,
        dt: f32,
    ) {
        let Some(sp) = a.spot else {
            a.job = Job::Walk;
            return;
        };
        let leaf_ok = leaves.leaves.get(sp.leaf).is_some_and(|l| l.gone.is_none());
        if !leaf_ok {
            self.unclaim(a, leaves);
            a.job = Job::Back {
                to_s: from_s,
                u: 0.0,
            };
            return;
        }
        let from = world.at(from_s).p;
        let d = dist(from, sp.at).max(1.0);
        let u = u + dt * base * 0.8 / d;
        a.v = base * 0.8;
        a.job = if u >= 1.0 {
            let len = self.rng.range(CUT_S[0], CUT_S[1]);
            a.chop = self.rng.f();
            Job::Cut {
                t: 0.0,
                len,
                tries: 0,
            }
        } else {
            Job::ToSpot { from_s, u }
        };
    }

    pub(super) fn unclaim(&mut self, a: &Ant, leaves: &mut Leaves) {
        if let Some(sp) = a.spot {
            if let Some(l) = leaves.leaves.get_mut(sp.leaf) {
                l.cutters = l.cutters.saturating_sub(1);
            }
        }
    }

    #[allow(clippy::too_many_arguments)] // as walk
    pub(super) fn cut(
        &mut self,
        a: &mut Ant,
        world: &World,
        leaves: &mut Leaves,
        atlas: &mut crate::cut::Atlas,
        t: f32,
        len: f32,
        tries: u8,
        dt: f32,
    ) {
        a.v = 0.0;
        let Some(sp) = a.spot else {
            a.job = Job::Walk;
            return;
        };
        let back_s = leaves
            .leaves
            .get(sp.leaf)
            .and_then(|l| l.on_trail)
            .unwrap_or(world.len());
        let before = a.chop;
        a.chop = (a.chop + dt * CHOP_HZ).fract();
        if a.chop < before && a.flail <= 0.0 {
            self.events.push(Event::Click {
                x: sp.at[0] / world.w,
                big: a.caste == Caste::Major,
            });
        }
        let t = t + dt;
        if t < len {
            a.job = Job::Cut { t, len, tries };
            return;
        }
        // the piece comes free: a disc ahead of the ant, into the leaf
        // pivoting on its hind legs at the edge, the ant has cut round a half disc: the piece's
        // middle is on the edge where it stood, and it holds the piece where the cut ended
        let c = sp.at;
        let grip = [
            sp.at[0] + sp.along[0] * BITE * 0.95,
            sp.at[1] + sp.along[1] * BITE * 0.95,
        ];
        match leaves.bite(atlas, sp.leaf, c, grip) {
            Some(f) => {
                self.events.push(Event::Bite {
                    x: sp.at[0] / world.w,
                });
                a.load = Some(f);
                if self.on[RIDE] && a.caste != Caste::Minim && self.rng.f() < 0.45 {
                    a.rider = Some(Rider { up: 0.5, snap: 0.0 });
                }
                self.unclaim(a, leaves);
                self.leaf_done(sp.leaf, world, leaves);
                a.job = Job::Back {
                    to_s: back_s,
                    u: 0.0,
                };
            }
            None if tries < 2 => {
                if let Some(next) = leaves.spot(atlas, sp.leaf, sp.at) {
                    a.spot = Some(Spot { ..next });
                    a.job = Job::Cut {
                        t: len * 0.5,
                        len,
                        tries: tries + 1,
                    };
                } else {
                    self.unclaim(a, leaves);
                    a.job = Job::Back {
                        to_s: back_s,
                        u: 0.0,
                    };
                }
            }
            None => {
                self.unclaim(a, leaves);
                a.job = Job::Back {
                    to_s: back_s,
                    u: 0.0,
                };
            }
        }
    }

    pub(super) fn leaf_done(&mut self, l: usize, world: &World, leaves: &Leaves) {
        let leaf = &leaves.leaves[l];
        if let Some(s) = leaf.on_trail {
            if leaf.left < crate::leaf::SPENT && leaf.cutters == 0 {
                self.events.push(Event::Gone {
                    x: world.at(s).p[0] / world.w,
                });
            }
        }
    }
}
