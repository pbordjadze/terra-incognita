//! Work made ready off the frame: a toy's slow setup that is one call and can't be cut into `warm`'s
//! slices (a big shader's pipeline, compiled by the driver), run on a thread of its own where there are
//! threads, so a touch on the toy's light never waits for it. The toy starts it in `new` and polls it in
//! `warm`, which says not done until it is.
//!
//! In a browser there is no thread: the work runs at the first poll, a slice of its own (WebGPU compiles a
//! pipeline in the browser's own process, so making one there costs the page little).

/// Send where the work goes to a thread; anything in a browser, where it stays on the page's one thread
/// (and wgpu's WebGPU types are not Send).
#[cfg(not(target_arch = "wasm32"))]
pub trait MaybeSend: Send {}
#[cfg(not(target_arch = "wasm32"))]
impl<T: Send> MaybeSend for T {}
#[cfg(target_arch = "wasm32")]
pub trait MaybeSend {}
#[cfg(target_arch = "wasm32")]
impl<T> MaybeSend for T {}

/// A value being made (`Later::new`), then made (`get`).
pub struct Later<T: MaybeSend + 'static>(State<T>);

enum State<T: MaybeSend + 'static> {
    #[cfg(not(target_arch = "wasm32"))]
    Running(std::thread::JoinHandle<T>),
    #[cfg(target_arch = "wasm32")]
    Waiting(Box<dyn FnOnce() -> T>),
    Made(T),
    Taken,
}

impl<T: MaybeSend + 'static> Later<T> {
    /// Starts making the value. Made while a toy is being made under `Gpu::checked`, the work's GPU
    /// validation errors are watched as the toy's own were (`gpu::watch`).
    pub fn new(make: impl FnOnce() -> T + MaybeSend + 'static) -> Later<T> {
        let watch = crate::gpu::watch::watching();
        #[cfg(not(target_arch = "wasm32"))]
        {
            Later(State::Running(
                std::thread::Builder::new()
                    .name("toy-later".into())
                    .spawn(move || crate::gpu::watch::later(watch, make))
                    .expect("a thread for the toy's setup"),
            ))
        }
        #[cfg(target_arch = "wasm32")]
        {
            Later(State::Waiting(Box::new(move || {
                crate::gpu::watch::later(watch, make)
            })))
        }
    }

    /// Whether the value is made, taking it in if its thread has just finished (a thread that panicked
    /// panics here, as the work would have where it was called).
    pub fn ready(&mut self) -> bool {
        match std::mem::replace(&mut self.0, State::Taken) {
            #[cfg(not(target_arch = "wasm32"))]
            State::Running(h) if !h.is_finished() => {
                // (a warm loop polling it gives the thread making it the core meanwhile)
                std::thread::yield_now();
                self.0 = State::Running(h)
            }
            #[cfg(not(target_arch = "wasm32"))]
            State::Running(h) => match h.join() {
                Ok(v) => self.0 = State::Made(v),
                Err(e) => std::panic::resume_unwind(e),
            },
            #[cfg(target_arch = "wasm32")]
            State::Waiting(make) => self.0 = State::Made(make()),
            s => self.0 = s,
        }
        matches!(self.0, State::Made(_))
    }

    /// The value, once `ready` has said it is made.
    pub fn get(&self) -> Option<&T> {
        match &self.0 {
            State::Made(v) => Some(v),
            _ => None,
        }
    }

    pub fn get_mut(&mut self) -> Option<&mut T> {
        match &mut self.0 {
            State::Made(v) => Some(v),
            _ => None,
        }
    }

    /// The value, waiting here for it to be made if it is not yet (in a browser, making it now).
    pub fn wait(&mut self) -> &T {
        match std::mem::replace(&mut self.0, State::Taken) {
            #[cfg(not(target_arch = "wasm32"))]
            State::Running(h) => match h.join() {
                Ok(v) => self.0 = State::Made(v),
                Err(e) => std::panic::resume_unwind(e),
            },
            #[cfg(target_arch = "wasm32")]
            State::Waiting(make) => self.0 = State::Made(make()),
            s => self.0 = s,
        }
        self.get().expect("a value already taken")
    }

    /// The value, taken out, once `ready` has said it is made (and never again).
    pub fn take(&mut self) -> Option<T> {
        match std::mem::replace(&mut self.0, State::Taken) {
            State::Made(v) => Some(v),
            s => {
                self.0 = s;
                None
            }
        }
    }
}

/// A value still being made when it is dropped (a toy closed, or a test ended, before its `warm` finished):
/// on a device its thread is let go, to finish and drop the value by itself, so closing a toy never waits for
/// a compile. In the headless check its thread is waited for, as the process may end next: a test that
/// opens a toy and returns at once left Mesa's compiler running on a thread nobody waited for while the
/// process exited, and lavapipe crashed in it (SIGSEGV after every test passed; Huddle's tests on CI). The
/// monkey and the listening run on the device's clock, so they let it go too, but keep it, and wait for
/// every kept thread before they return (`wait_for_let_go`).
impl<T: MaybeSend + 'static> Drop for Later<T> {
    fn drop(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        self.let_go(crate::clock::is_headless());
    }
}

impl<T: MaybeSend + 'static> Later<T> {
    /// Drop's work: waits for a running thread if `wait`, else lets it go.
    #[cfg(not(target_arch = "wasm32"))]
    fn let_go(&mut self, wait: bool) {
        if let State::Running(h) = std::mem::replace(&mut self.0, State::Taken) {
            if wait {
                let _ = h.join(); // (a panic there was the dropped work's, not the caller's)
            } else if crate::clock::is_check() {
                let mut kept = KEPT.lock().unwrap_or_else(|e| e.into_inner());
                kept.retain(|k| !k.done()); // (a long run lets many go: keep only what still runs)
                kept.push(Box::new(h));
            }
        }
    }
}

/// A thread let go in a check run on the device's clock, kept to be waited for (`wait_for_let_go`).
#[cfg(not(target_arch = "wasm32"))]
trait Kept: Send {
    fn done(&self) -> bool;
    fn wait(self: Box<Self>);
}

#[cfg(not(target_arch = "wasm32"))]
impl<T: Send> Kept for std::thread::JoinHandle<T> {
    fn done(&self) -> bool {
        self.is_finished()
    }
    fn wait(self: Box<Self>) {
        let _ = self.join(); // (a panic there was the dropped work's, not the check's)
    }
}

#[cfg(not(target_arch = "wasm32"))]
static KEPT: std::sync::Mutex<Vec<Box<dyn Kept>>> = std::sync::Mutex::new(Vec::new());

/// Waits for every thread a check let go on the device's clock (a toy closed mid-warm near a run's end),
/// so none is still in the driver's compiler as the process exits. The monkey and the listening hold a
/// `WaitForLetGo`, which calls it as they return, an error or a panic's unwinding included.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn wait_for_let_go() {
    let kept = std::mem::take(&mut *KEPT.lock().unwrap_or_else(|e| e.into_inner()));
    for k in kept {
        k.wait();
    }
}

/// Held for a check's run: `wait_for_let_go` as it ends, however it ends.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) struct WaitForLetGo;

#[cfg(not(target_arch = "wasm32"))]
impl Drop for WaitForLetGo {
    fn drop(&mut self) {
        wait_for_let_go();
    }
}

#[cfg(test)]
mod tests {
    use super::Later;

    #[test]
    fn makes_its_value_once() {
        let mut l = Later::new(|| 6 * 7);
        while !l.ready() {
            std::thread::yield_now();
        }
        assert!(l.ready());
        assert_eq!(l.get(), Some(&42));
        assert_eq!(l.take(), Some(42));
        assert_eq!(l.take(), None);
    }

    #[test]
    fn the_headless_check_waits_for_work_dropped_unmade() {
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::Arc;
        let done = Arc::new(AtomicBool::new(false));
        let d = done.clone();
        let mut l = Later::new(move || {
            std::thread::sleep(std::time::Duration::from_millis(200));
            d.store(true, Ordering::SeqCst);
        });
        l.let_go(true);
        assert!(
            done.load(Ordering::SeqCst),
            "dropped before its work was done"
        );
    }

    #[test]
    fn the_monkey_waits_for_work_it_let_go_before_it_returns() {
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::Arc;
        // a check (as `check::gpu` makes it) whose clock is the device's, as the monkey's is
        crate::clock::CHECK.store(true, Ordering::Relaxed);
        let done = Arc::new(AtomicBool::new(false));
        let d = done.clone();
        let mut l = Later::new(move || {
            std::thread::sleep(std::time::Duration::from_millis(200));
            d.store(true, Ordering::SeqCst);
        });
        l.let_go(false);
        super::wait_for_let_go();
        assert!(
            done.load(Ordering::SeqCst),
            "the check returned while work it let go still ran"
        );
    }

    #[test]
    fn a_device_lets_work_dropped_unmade_go() {
        let gate = std::sync::Arc::new(std::sync::Barrier::new(2));
        let g = gate.clone();
        let mut l = Later::new(move || {
            g.wait();
        });
        l.let_go(false); // returns at once: the thread is still waiting at the gate
        gate.wait();
    }
}
