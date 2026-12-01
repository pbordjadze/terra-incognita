//! A swell's solving off the frame: the opening's on a thread of its own (a `Later`) where there are
//! threads, and in a browser, which has none, a part at a time (`Staged`), as a new swell is there too.

#[cfg(target_arch = "wasm32")]
use crate::sea;
use crate::sea::Field;
#[cfg(target_arch = "wasm32")]
use crate::sea::Floor;
#[cfg(target_arch = "wasm32")]
use crate::texel_rows;

/// The opening's swell and its texels: solved on a thread of its own where there are threads (its
/// whole-grid steps took up to 30 ms, past a warming slice's budget), a part a slice in a browser.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type Opening = toy_kit::later::Later<(Field, Vec<u8>)>;
#[cfg(target_arch = "wasm32")]
pub(crate) type Opening = Staged;

/// A swell being solved on its own thread: its field and its texels.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type Solving = std::thread::JoinHandle<(Field, Vec<u8>)>;
/// A browser's WebAssembly has no threads: the swell is solved a part at a time, a few milliseconds of each
/// frame (`Solved::advance`), and taken up as late as on the phone.
#[cfg(target_arch = "wasm32")]
pub(crate) type Solving = Solved;
#[cfg(target_arch = "wasm32")]
pub(crate) struct Solved(pub(crate) Staged, pub(crate) std::sync::Arc<Floor>);
#[cfg(target_arch = "wasm32")]
impl Solved {
    pub(crate) fn join(mut self) -> Result<(Field, Vec<u8>), ()> {
        while !self.0.part(&self.1) {}
        Ok(self.0.take())
    }
    pub(crate) fn is_finished(&self) -> bool {
        self.0.done()
    }
    /// As many parts as fit in `ADVANCE_S` of this frame (all of them where there is no clock).
    pub(crate) fn advance(&mut self) {
        let start = toy_kit::work_clock();
        while !self.0.part(&self.1) {
            if let (Some(a), Some(b)) = (start, toy_kit::work_clock()) {
                if b - a >= ADVANCE_S {
                    return;
                }
            }
        }
    }
}
/// Seconds of a frame a swell's solving takes on the web.
#[cfg(target_arch = "wasm32")]
pub(crate) const ADVANCE_S: f64 = 0.006;

#[cfg(target_arch = "wasm32")]
/// Rows of texels a part turns out (48 took 11 to 15 ms a slice on a cloud machine, near the monkey's
/// 25 ms budget when the machine was busy).
const TEXEL_ROWS: usize = 16;

/// A swell solved and turned into texels a part at a time (`sea::Solve`; the opening's warming, and a new
/// swell on the web).
#[cfg(target_arch = "wasm32")]
pub(crate) struct Staged {
    solve: Option<sea::Solve>,
    field: Option<Field>,
    data: Vec<u8>,
    row: usize,
    /// the floor's rows
    h: usize,
}

#[cfg(target_arch = "wasm32")]
impl Staged {
    pub(crate) fn new(floor: &Floor, period: f64, from_deg: f64, rules: [bool; 2]) -> Staged {
        Staged {
            solve: Some(sea::Solve::new(floor, period, from_deg, rules)),
            field: None,
            data: vec![0u8; 3 * floor.w * floor.h * 4],
            row: 0,
            h: floor.h,
        }
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn done(&self) -> bool {
        self.field.is_some() && self.row == self.h
    }

    /// The next part; true once the field and its texels are done (`take`).
    pub(crate) fn part(&mut self, floor: &Floor) -> bool {
        if let Some(s) = self.solve.as_mut() {
            if s.part(floor) {
                self.field = self.solve.take().map(sea::Solve::field);
            }
            return false;
        }
        let Some(f) = &self.field else { return true };
        let end = (self.row + TEXEL_ROWS).min(floor.h);
        texel_rows(floor, f, &mut self.data, self.row..end);
        self.row = end;
        end == self.h
    }

    pub(crate) fn take(self) -> (Field, Vec<u8>) {
        (
            self.field.expect("a swell taken before it was solved"),
            self.data,
        )
    }
}
