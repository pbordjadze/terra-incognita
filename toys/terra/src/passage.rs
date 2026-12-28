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
            10 if t - t0 > 1.0 => {
                if atlas && self.card.is_none() {
                    self.tally.notes.found = toy_kit::play::Found::Link;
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
    }
}
