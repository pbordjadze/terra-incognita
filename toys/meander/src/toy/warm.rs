//! The toy's opening, a slice a frame (`Toy::warm`): the floodplain's photograph decoded and sent, then
//! the river run on a while, then the sand poured on the glass.

use toy_kit::Ctx;

/// Years the river has run when the toy opens, and how many a slice of `warm` runs.
pub(super) const RUN_AHEAD: u32 = 60;
const RUN_AHEAD_SLICE: u32 = 10;

impl super::Meander {
    /// One slice of the opening; true once it is done.
    pub(super) fn warm_some(&mut self, ctx: &mut Ctx) -> bool {
        if self.pixels.is_none() {
            if !self.photo.ready() {
                return false;
            }
            match self.photo.take() {
                Some(Ok(p)) => self.pixels = Some(p),
                // (the picture is the toy's own, checked by its plans: a broken one is a broken build)
                Some(Err(e)) => panic!("meander: plain.jpg: {e}"),
                None => return false,
            }
            return false;
        }
        // the river has been running a while when the toy opens: its bends are already growing
        // (a few years a slice)
        // (a slice of its own, apart from the first drawing, which is a slice's worth alone)
        if self.run_ahead > 0 {
            for _ in 0..RUN_AHEAD_SLICE.min(self.run_ahead) {
                self.river.advance(1.0);
                self.stamp();
                self.run_ahead -= 1;
            }
            return false;
        }
        self.cuts_seen = self.river.cuts.len();
        // the sand poured before the camera rolls (the first drawing)
        self.drawing_due(ctx);
        true
    }
}
