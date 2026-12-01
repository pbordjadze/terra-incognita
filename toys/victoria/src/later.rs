//! Work too big for one slice of the warming and not divisible (a pipeline's compile): begun when the toy
//! is made, on a thread of its own, and collected when it is done. A browser's WebAssembly has no threads
//! (and its GPU handles can't cross them), so there it is done in place the first time it is asked after.

#[cfg(not(target_arch = "wasm32"))]
pub struct Later<T> {
    job: Option<std::thread::JoinHandle<T>>,
    value: Option<T>,
}

#[cfg(target_arch = "wasm32")]
pub struct Later<T> {
    job: Option<Box<dyn FnOnce() -> T>>,
    value: Option<T>,
}

#[cfg(not(target_arch = "wasm32"))]
impl<T: Send + 'static> Later<T> {
    pub fn new(f: impl FnOnce() -> T + Send + 'static) -> Later<T> {
        Later {
            job: Some(std::thread::spawn(f)),
            value: None,
        }
    }

    /// Whether it is done, without waiting.
    pub fn ready(&mut self) -> bool {
        if self.job.as_ref().is_some_and(|j| j.is_finished()) {
            self.take();
        }
        self.value.is_some()
    }

    fn take(&mut self) {
        if let Some(job) = self.job.take() {
            self.value = Some(job.join().expect("a Later's job panicked"));
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl<T: 'static> Later<T> {
    pub fn new(f: impl FnOnce() -> T + 'static) -> Later<T> {
        Later {
            job: Some(Box::new(f)),
            value: None,
        }
    }

    /// Whether it is done: here, done now.
    pub fn ready(&mut self) -> bool {
        self.take();
        true
    }

    fn take(&mut self) {
        if let Some(job) = self.job.take() {
            self.value = Some(job());
        }
    }
}

impl<T> Later<T>
where
    Later<T>: Take,
{
    /// The result, waiting for it if it isn't done.
    pub fn wait(&mut self) -> &T {
        Take::take(self);
        self.value
            .as_ref()
            .expect("a Later's job ended without its value")
    }
}

/// Collecting the job's result, on either kind of target.
pub trait Take {
    fn take(&mut self);
}

#[cfg(not(target_arch = "wasm32"))]
impl<T: Send + 'static> Take for Later<T> {
    fn take(&mut self) {
        Later::take(self);
    }
}

#[cfg(target_arch = "wasm32")]
impl<T: 'static> Take for Later<T> {
    fn take(&mut self) {
        Later::take(self);
    }
}
