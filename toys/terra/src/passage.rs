//! The passage played by itself (`TERRA_PASSAGE=<toy id>`, the Simulator's check; a web link's `#<toy id>`), and a
//! friend's gift opened from a link (`#<toy id>/~<gift>`: toy-kit's gift.rs), handed to its toy once that is open.

use toy_kit::Ctx;

use crate::State;

impl crate::Terra {
    /// The Simulator's passage (`auto`): the toy's card four seconds in, in two seconds later, out at 45.
    pub(crate) fn auto_step(&mut self, ctx: &mut Ctx, t: f64) {
        let Some((i, t0, step)) = self.auto else {
            return;
        };
        let t0 = if t0.is_nan() { t } else { t0 };
        self.auto = Some((i, t0, step));
        let atlas = matches!(self.state, State::Atlas);
        // (`TERRA_PASSAGE`: steps 0 to 2, the card at 4 s, in at 6 s, out at 45 s; a web link's: 10 and 11,
        // the card at 1 s and in at 1.6 s, staying; a reader who went elsewhere first is not taken anywhere)
        let next = match step {
            0 if t - t0 > 4.0 && atlas => {
                self.raise_card(ctx, i, t);
                1
            }
            1 if t - t0 > 6.0 && atlas => {
                self.open_card(t);
                2
            }
            2 if t - t0 > 45.0 && matches!(self.state, State::Inside) => {
                self.leave(ctx, t);
                3
            }
            10 | 11 => self.link_step(ctx, i, step, t - t0, t),
            _ => step,
        };
        self.auto = Some((i, t0, next));
    }

    /// A web link's steps (10 and 11) at `since` seconds in: the card at 1 s, in at 1.6 s once it has risen.
    fn link_step(&mut self, ctx: &mut Ctx, i: usize, step: u8, since: f64, t: f64) -> u8 {
        let atlas = matches!(self.state, State::Atlas);
        match step {
            10 if since > 1.0 => {
                // (a friend's gift is opened even over another card, the card changing in place, and waits for
                // the toy it left to close)
                let gift = self.gift_for(i);
                if atlas && (self.card.is_none() || gift) {
                    self.tally.notes.found = toy_kit::play::Found::Link;
                    self.raise_card(ctx, i, t);
                    11
                } else if gift && matches!(self.state, State::Closing { .. }) && since < 10.0 {
                    10
                } else {
                    3
                }
            }
            // (its card held back, on the web its data still coming: it opens once the card has risen)
            11 if since > 1.6 && self.card.is_none() && self.raised.1 == Some(i) => 11,
            11 if since > 1.6 => {
                if atlas && self.door == i {
                    self.open_card(t);
                }
                3
            }
            _ => step,
        }
    }

    /// A friend's gift (`Toy::received`): its toy opened as a link's `#<toy id>` opens it (leaving another toy
    /// first), the gift kept for it. False if no light has that toy.
    pub(crate) fn open_gift(&mut self, ctx: &mut Ctx, gift: toy_kit::gift::Gift) -> bool {
        let Some(i) = crate::rooms::life_index(&gift.toy) else {
            return false;
        };
        // (already in that toy: handed over once it is ready; else the way in, as a link's)
        if !(self.inside() && self.door == i) {
            if matches!(self.state, State::Inside) {
                self.leave(ctx, self.t);
            }
            self.auto = Some((i, f64::NAN, 10));
        }
        self.gift = Some(gift);
        true
    }

    /// Whether the kept gift is for light `i`.
    fn gift_for(&self, i: usize) -> bool {
        self.gift
            .as_ref()
            .is_some_and(|g| crate::rooms::life_index(&g.toy) == Some(i))
    }

    /// Each frame: the kept gift, once its toy is open and ready; dropped once the way to it has ended elsewhere
    /// (the reader went to another toy meanwhile).
    pub(crate) fn hand_gift(&mut self) {
        let Some(g) = self.gift.as_ref() else {
            return;
        };
        let here = crate::rooms::life_index(&g.toy) == Some(self.door);
        let open = matches!(self.state, State::Inside | State::Opening { .. });
        if open && here && self.room.as_ref().is_some_and(|r| r.ready()) {
            let g = self.gift.take().unwrap();
            let toy = g.toy.clone();
            if !self.room.as_mut().is_some_and(|r| r.received(g)) {
                toy_kit::log(&format!("{toy}: a gift it couldn't read"));
            }
        } else if !(open && here) && self.auto.is_none_or(|(_, _, step)| step == 3) {
            self.gift = None;
        }
    }
}
