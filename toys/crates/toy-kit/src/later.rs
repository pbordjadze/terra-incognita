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
    /// Starts making the value.
    pub fn new(make: impl FnOnce() -> T + MaybeSend + 'static) -> Later<T> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            Later(State::Running(
                std::thread::Builder::new()
                    .name("toy-later".into())
                    .spawn(make)
                    .expect("a thread for the toy's setup"),
            ))
        }
        #[cfg(target_arch = "wasm32")]
        {
            Later(State::Waiting(Box::new(make)))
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
}
