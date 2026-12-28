//! What a check sees of a game (`check playtest`, check_playtest.rs): nothing unless a check turns it on, and
//! on the check's own thread only, so a toy on a phone pays one flag read for it.
//!
//! A game says what happened with [`note`], a short word and a number: `watch::note("start", 0.0)` as a run
//! or a round begins, `watch::note("near", 1.0)`, `watch::note("hit", metres)` or `watch::note("end", score)`
//! as it ends, `watch::note("solved", moves)`. The playtest counts and times them (a run is from its `"start"`
//! to its `"hit"`, `"end"`, `"won"` or `"lost"`: send one of those per go, not two). A game on
//! [`crate::rounds::Match`] needs none: its match is watched by itself
//! (`rounds::watch`).

use std::cell::{Cell, RefCell};

thread_local! {
    static ON: Cell<bool> = const { Cell::new(false) };
    static NOTES: RefCell<Vec<(&'static str, f64)>> = const { RefCell::new(Vec::new()) };
}

/// Whether a check is watching.
pub fn on() -> bool {
    ON.get()
}

/// Watching starts or stops (the notes emptied as it starts).
pub fn set(on: bool) {
    ON.set(on);
    if on {
        NOTES.with_borrow_mut(|n| n.clear());
    }
}

/// Something a game did that a check may count (nothing happens unless one is watching). Timed by the check,
/// as it arrives.
pub fn note(what: &'static str, value: f64) {
    if ON.get() {
        NOTES.with_borrow_mut(|n| n.push((what, value)));
    }
}

/// The notes since the last call.
pub fn take_notes() -> Vec<(&'static str, f64)> {
    NOTES.with_borrow_mut(std::mem::take)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_are_kept_only_while_watched() {
        note("hit", 1.0);
        set(true);
        note("start", 0.0);
        note("hit", 3.0);
        assert_eq!(take_notes(), [("start", 0.0), ("hit", 3.0)]);
        set(false);
        note("hit", 2.0);
        assert!(take_notes().is_empty());
    }
}
