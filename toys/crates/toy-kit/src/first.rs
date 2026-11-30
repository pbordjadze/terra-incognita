//! The demo opening by itself on a first visit (`First`), re-exported by `info`; the host's side of it is
//! `info.rs`'s `first_info_step`.

use crate::{Phase, PointerEvent};

/// The demo opening by itself on a first visit (Paul, Nov 13: "The info should pop up when you first
/// open an experience"): a toy's own a moment after it starts (`Toy::info_at_start`), unless a finger
/// came down first; and whenever the toy asks (`Ctx::show_info`: Terra, as each toy it holds first
/// opens). Off (`on: false`) in the headless check unless a plan says `"first_info": true`, so a plan's
/// fingers stay its own.
pub struct First {
    pub on: bool,
    /// A real finger came down (the reader is already in: the start's demo stays shut).
    pub touched: bool,
    /// The real fingers down now (a demo waits for them to lift: its ghost would play among them).
    pub(crate) down: Vec<u64>,
    /// The toy's first frame, and whether the start's demo is done with.
    pub(crate) began: Option<f64>,
    pub(crate) done: bool,
    /// A toy's ask, waiting for the fingers to lift and any card to close (until `FIRST_WAIT` passes).
    pub(crate) asked: Option<f64>,
    /// The demo showing is one this opened by itself: when it ends, the mark glints.
    pub(crate) showing: bool,
}

impl Default for First {
    fn default() -> First {
        First {
            on: true,
            touched: false,
            down: Vec::new(),
            began: None,
            done: false,
            asked: None,
            showing: false,
        }
    }
}

impl First {
    /// A real finger, as the host is handed it (never the ghost's).
    pub fn finger(&mut self, e: &PointerEvent) {
        match e.phase {
            Phase::Down => {
                self.touched = true;
                self.down.push(e.id);
            }
            Phase::Up | Phase::Cancel => self.down.retain(|&i| i != e.id),
            Phase::Move => {}
        }
    }
}
