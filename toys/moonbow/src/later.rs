//! Work `Toy::new` leaves for later, so the toy opens at once: the print's pipelines take a few hundred
//! milliseconds to compile on a slow GPU driver. On a phone or a desktop the work runs on its own thread
//! from `new`; WebAssembly has no threads, so there it runs at the first `ready` or `get` (in a warming
//! slice, before the first frame).

pub struct Later<T> {
    #[cfg(not(target_arch = "wasm32"))]
    job: Option<std::thread::JoinHandle<T>>,
    #[cfg(target_arch = "wasm32")]
    job: Option<Box<dyn FnOnce() -> T>>,
    done: Option<T>,
}

/// `Send` where the work runs on a thread; nothing on WebAssembly, where it runs on the one thread and the
/// WebGPU types it holds aren't `Send`.
#[cfg(not(target_arch = "wasm32"))]
pub trait MaybeSend: Send {}
#[cfg(not(target_arch = "wasm32"))]
impl<T: Send> MaybeSend for T {}
#[cfg(target_arch = "wasm32")]
pub trait MaybeSend {}
#[cfg(target_arch = "wasm32")]
impl<T> MaybeSend for T {}

impl<T: MaybeSend + 'static> Later<T> {
    pub fn new(f: impl FnOnce() -> T + MaybeSend + 'static) -> Later<T> {
        Later {
            #[cfg(not(target_arch = "wasm32"))]
            job: Some(std::thread::spawn(f)),
            #[cfg(target_arch = "wasm32")]
            job: Some(Box::new(f)),
            done: None,
        }
    }

    /// Whether the work is done (never waited for here beyond a 2 ms pause, except on WebAssembly, where it
    /// runs now).
    pub fn ready(&mut self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        if self.job.as_ref().is_some_and(|j| !j.is_finished()) {
            // a warming slice that finds it still going gives the thread a moment rather than spinning
            std::thread::sleep(std::time::Duration::from_millis(2));
            return false;
        }
        self.get();
        true
    }

    /// The result, waiting for it if it isn't done.
    pub fn get(&mut self) -> &mut T {
        if let Some(job) = self.job.take() {
            #[cfg(not(target_arch = "wasm32"))]
            let v = job.join().expect("the print's setup");
            #[cfg(target_arch = "wasm32")]
            let v = job();
            self.done = Some(v);
        }
        self.done.as_mut().expect("done once its job is taken")
    }
}
