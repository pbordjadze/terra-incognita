//! Following the keeper (`net.rs`): its numbered inputs played where they fall, its whole river taken in
//! pieces, and this river held to its fingerprint.

use super::*;

impl Net {
    /// After the river is played on: held to the keeper's fingerprint, where it can be.
    pub fn after(&mut self, world: &World) {
        let Some((h, x)) = self.check else {
            return;
        };
        if world.tick < h {
            if h > world.tick.saturating_add(240) {
                self.check = None;
            }
            return;
        }
        self.check = None;
        if world.guesses().any(|g| g.tick <= h) {
            return;
        }
        if let Some(mine) = world.hash_at(h) {
            if mine != x {
                self.want = true;
            }
        }
    }

    #[allow(clippy::too_many_arguments)] // a numbered message's whole context
    pub(super) fn ordered(
        &mut self,
        from: u8,
        e: u32,
        n: u32,
        ins: &[Wire],
        line: &Line,
        world: &mut World,
        t: f64,
        heard: &mut Heard,
    ) {
        if ins.len() > IN_A_MESSAGE * 2 {
            return;
        }
        let me = line.me();
        for (k, w) in ins.iter().enumerate() {
            let Some(inp) = input(w, n.wrapping_add(k as u32), world.tick) else {
                continue;
            };
            if Some(inp.seat) == me {
                world.forget(w.6, inp.seat);
            } else if inp.seat == from {
                // the keeper's own tap: its firefly flies here, as at its tick
                if let What::Tap { x, y, .. } = inp.what {
                    self.flown(from, What::point(x, y), inp.tick as f64 / HZ, t, heard);
                }
            }
            let Key::Seq(seq) = inp.key else { continue };
            if self.stream != Some((from, e)) {
                if self.held.len() >= HELD {
                    self.held.remove(0);
                }
                self.held.push(((from, e), seq, inp));
                self.want = true;
            } else if seq == self.expect {
                self.expect = seq.wrapping_add(1);
                if !world.add(inp) {
                    self.lost();
                }
            } else if seq > self.expect {
                self.lost();
            }
        }
    }

    /// A number missed, or an input too old to play: this river waits for the keeper's whole one.
    pub(super) fn lost(&mut self) {
        self.stream = None;
        self.held.clear();
        self.want = true;
    }

    /// A piece of the keeper's river; `target` is this phone's tick on the shared clock.
    #[allow(clippy::too_many_arguments)] // one piece's whole header
    pub(super) fn piece(
        &mut self,
        from: (u8, u32, u32),
        (tk, target): (u64, u64),
        n: u32,
        i: u8,
        of: u8,
        d: String,
        world: &mut World,
    ) {
        let (i, of) = (i as usize, of as usize);
        if of == 0 || of > MOST_PIECES || i >= of || d.len() > PIECE || !near(tk, target) {
            return;
        }
        let p = &mut self.pieces;
        if p.from != from || p.tick != tk || p.n != n || p.got.len() != of {
            *p = Pieces {
                from,
                tick: tk,
                n,
                got: vec![None; of],
            };
        }
        p.got[i] = Some(d);
        if p.got.iter().any(Option::is_none) {
            return;
        }
        let all: String = p.got.iter().flatten().map(String::as_str).collect();
        self.pieces = Pieces::default();
        let Some(snap) = unb64(&all).and_then(|b| Snap::from_bytes(tk, &b)) else {
            return;
        };
        self.join(from.0, from.1, snap, n, world);
    }

    /// The keeper's whole river taken, and the inputs it numbered after it played on.
    pub(super) fn join(&mut self, seat: u8, e: u32, snap: Snap, n: u32, world: &mut World) {
        let mut after: Vec<(u32, Input)> = self
            .held
            .iter()
            .filter(|(s, seq, _)| *s == (seat, e) && *seq >= n)
            .map(|(_, seq, i)| (*seq, *i))
            .collect();
        after.sort_by_key(|a| a.0);
        after.dedup_by_key(|a| a.0);
        let mut expect = n;
        let mut keep = Vec::with_capacity(after.len());
        for (seq, i) in after {
            if seq != expect {
                break;
            }
            expect += 1;
            keep.push(i);
        }
        if world.install(snap, &keep) {
            self.stream = Some((seat, e));
            self.expect = expect;
            self.held.clear();
            self.want = false;
            self.check = None;
        }
    }

    /// Guesses the keeper never numbered (it left, or the tap was lost) are taken back.
    pub(super) fn guesses_expire(&mut self, world: &mut World) {
        if self.stream.is_none() {
            return;
        }
        let old: Vec<(u32, u8)> = world
            .guesses()
            .filter(|g| g.tick + GUESS_TICKS < world.tick)
            .filter_map(|g| match g.key {
                Key::Mine(m) => Some((m, g.seat)),
                Key::Seq(_) => None,
            })
            .collect();
        for (m, seat) in old {
            world.forget(m, seat);
        }
    }
}
