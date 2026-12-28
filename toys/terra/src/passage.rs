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
            10 if t - t0 > 1.0 => {
                if atlas && self.card.is_none() {
                    self.raise_card(ctx, i, t);
                    11
                } else {
                    3
                }
            }
            11 if t - t0 > 1.6 => {
                if atlas && self.door == i {
                    self.open_card(t);
                }
                3
            }
            _ => step,
        };
        self.auto = Some((i, t0, next));
        self.hand_gift();
    }

    /// A friend's gift (`Toy::received`): its toy opened as a link's `#<toy id>` opens it, the gift kept for it.
    /// False if no light has that toy.
    pub(crate) fn open_gift(&mut self, gift: toy_kit::gift::Gift) -> bool {
        let Some(i) = crate::rooms::life_index(&gift.toy) else {
            return false;
        };
        // (already in that toy: handed over at once; else the way in, as a link's)
        if !(self.inside() && self.door == i) {
            self.auto = Some((i, f64::NAN, 10));
        }
        self.gift = Some(gift);
        true
    }

    /// The kept gift, once its toy is open and ready (a reader who went to another toy meanwhile loses it).
    fn hand_gift(&mut self) {
        let Some(g) = self.gift.as_ref() else {
            return;
        };
        let here = crate::rooms::life_index(&g.toy) == Some(self.door);
        let ready = self.inside() && self.room.as_ref().is_some_and(|r| r.ready());
        if ready && here {
            let g = self.gift.take().unwrap();
            if let Some(r) = self.room.as_mut() {
                r.received(g);
            }
        } else if self.inside() && !here {
            self.gift = None;
        }
    }
}
