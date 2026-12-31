//! The passage played by itself (`TERRA_PASSAGE=<toy id>`, the Simulator's check; a web link's `#<toy id>`).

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
                if atlas && self.card.is_none() {
                    self.tally.notes.found = toy_kit::play::Found::Link;
                    self.raise_card(ctx, i, t);
                    11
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
}
