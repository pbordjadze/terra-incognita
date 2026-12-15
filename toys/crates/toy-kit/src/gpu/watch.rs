//! A toy being made is watched for GPU validation errors (`Gpu::checked`), and so is the work it leaves to a
//! `Later`: wgpu's error scopes belong to the thread that pushed them (its `std` feature, on in the
//! workspace), so a pipeline a `Later` thread compiles after `checked` has returned would raise its error
//! outside every scope and only reach the log, and Terra would open the toy black instead of refusing it. A
//! `Later` made while a toy is watched takes the watch with it (`watching`) and runs its work inside a scope
//! of its own thread (`within`); the work's first error goes to the [`Late`] `checked` gave back.

use std::cell::RefCell;
use std::sync::{Arc, Mutex};

use super::Gpu;

/// The first validation error a watched toy's `Later` work raised, once it has (`take`). Shared by the
/// caller of `Gpu::checked` and every `Later` the toy made, on whatever thread it runs.
#[derive(Clone, Default)]
pub struct Late(Arc<Mutex<Option<String>>>);

impl Late {
    /// The error, if one was raised since the last take.
    pub fn take(&self) -> Option<String> {
        self.0.lock().ok()?.take()
    }

    fn keep(&self, e: String) {
        if let Ok(mut l) = self.0.lock() {
            l.get_or_insert(e);
        }
    }
}

/// What a `Later` made while a toy was watched watches its work with.
#[derive(Clone)]
pub(crate) struct Watch {
    pub gpu: Gpu,
    pub late: Late,
}

thread_local! {
    static WATCHING: RefCell<Option<Watch>> = const { RefCell::new(None) };
}

/// The watch on this thread now, for a `Later` being made here to take along.
pub(crate) fn watching() -> Option<Watch> {
    WATCHING.with(|w| w.borrow().clone())
}

/// Runs `f` with `watch` on this thread (a `Later` made inside takes it too), putting back what was there
/// after, even if `f` panics.
pub(crate) fn within<R>(watch: &Option<Watch>, f: impl FnOnce() -> R) -> R {
    struct Back(Option<Watch>);
    impl Drop for Back {
        fn drop(&mut self) {
            let was = self.0.take();
            WATCHING.with(|w| *w.borrow_mut() = was);
        }
    }
    let _back = Back(WATCHING.with(|w| w.replace(watch.clone())));
    f()
}

/// A `Later`'s work, run where it runs: inside its own scope when made under a watch, its error kept for the
/// watcher (in the headless check, as in `checked`, the error is fatal: the `Later`'s poll panics with it).
pub(crate) fn later<R>(watch: Option<Watch>, make: impl FnOnce() -> R) -> R {
    match &watch {
        None => make(),
        Some(w) => {
            let (made, error) = within(&watch, || w.gpu.scoped(make));
            if let Some(e) = error {
                crate::log(&format!("gpu: a toy's setup work: {e}"));
                w.late.keep(e);
            }
            made
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::later::Later;

    /// A shader that can't be made: a validation error on every backend.
    fn broken(gpu: &super::Gpu) -> wgpu::ShaderModule {
        gpu.device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("broken on purpose"),
                source: wgpu::ShaderSource::Wgsl("fn this is not wgsl".into()),
            })
    }

    #[test]
    fn a_later_made_while_watched_reports_its_error() {
        let Some(mut gpu) = super::super::shared() else {
            eprintln!("no GPU here: the watch was not checked");
            return;
        };
        gpu.strict = false; // a device's: the error is given back, not fatal
        let (mut work, error, late) = gpu.checked(|| {
            let gpu = gpu.clone();
            Later::new(move || {
                broken(&gpu);
            })
        });
        assert!(error.is_none(), "the work was left to the Later");
        while !work.ready() {
            std::thread::yield_now();
        }
        let e = late.take().expect("the Later's error reaches the watcher");
        assert!(!e.is_empty());
        assert!(late.take().is_none(), "taken once");
    }

    /// The toy's scope is popped while its `Later` thread's is still open, and the Later's error is raised
    /// meanwhile: with one stack for every thread (wgpu without `std`) the pop panics out of order, and the
    /// toy's scope catches the Later's error as its own.
    #[test]
    fn a_later_threads_scope_is_its_own() {
        use std::sync::mpsc::channel;
        use std::time::Duration;
        let Some(mut gpu) = super::super::shared() else {
            return;
        };
        gpu.strict = false;
        // (channels with a timeout, not barriers: a Later thread that panics fails the test, never hangs it)
        let (pushed, opened) = channel();
        let (popped, closed) = channel::<()>();
        let (mut work, error, late) = gpu.checked(|| {
            let gpu = gpu.clone();
            let work = Later::new(move || {
                broken(&gpu);
                let _ = pushed.send(());
                let _ = closed.recv_timeout(Duration::from_secs(10));
            });
            // the Later's scope is open and holds its error
            opened
                .recv_timeout(Duration::from_secs(10))
                .expect("the Later's work began");
            work
        });
        let _ = popped.send(());
        while !work.ready() {
            std::thread::yield_now();
        }
        assert!(error.is_none(), "the toy's scope caught its Later's error");
        assert!(late.take().is_some(), "the Later's error went missing");
    }

    #[test]
    fn a_later_made_unwatched_is_not_watched_by_the_last_toy() {
        let Some(mut gpu) = super::super::shared() else {
            return;
        };
        gpu.strict = false;
        let (_, _, late) = gpu.checked(|| ());
        assert!(super::watching().is_none(), "the watch ends with checked");
        let mut work = Later::new(|| 1);
        while !work.ready() {
            std::thread::yield_now();
        }
        assert!(late.take().is_none());
    }
}
