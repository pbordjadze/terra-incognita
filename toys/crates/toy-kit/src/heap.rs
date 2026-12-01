//! The Rust heap's live bytes, counted: every allocation the toys and the kit make through Rust, and none
//! of a driver's (Mesa's lavapipe keeps the pages it touched, so a process's resident memory on Linux grows
//! with screen-sized targets made and let go, and says little about a toy's own memory). The monkey
//! (check_chaos.rs) holds a toy's heap to a budget with it.
//!
//! Counted on Linux and macOS only, where the checks run: the phone's, Android's and the web's builds keep
//! the system's allocator untouched.

/// How many times anything has asked the heap for memory (an allocation, a grown or shrunk one, a free),
/// where it is counted: `check listen` looks for the sound asking (an audio thread that allocates or frees can
/// wait on the allocator's lock, and the phone's audio drops out).
pub fn calls() -> Option<u64> {
    #[cfg(all(
        any(target_os = "linux", target_os = "macos"),
        not(target_os = "android")
    ))]
    {
        Some(counting::CALLS.load(std::sync::atomic::Ordering::Relaxed))
    }
    #[cfg(not(all(
        any(target_os = "linux", target_os = "macos"),
        not(target_os = "android")
    )))]
    {
        None
    }
}

/// The Rust heap's live bytes, where it is counted.
pub fn live_bytes() -> Option<u64> {
    #[cfg(all(
        any(target_os = "linux", target_os = "macos"),
        not(target_os = "android")
    ))]
    {
        Some(
            counting::LIVE
                .load(std::sync::atomic::Ordering::Relaxed)
                .max(0) as u64,
        )
    }
    #[cfg(not(all(
        any(target_os = "linux", target_os = "macos"),
        not(target_os = "android")
    )))]
    {
        None
    }
}

#[cfg(all(
    any(target_os = "linux", target_os = "macos"),
    not(target_os = "android")
))]
mod counting {
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::sync::atomic::{AtomicI64, AtomicU64, Ordering};

    pub static LIVE: AtomicI64 = AtomicI64::new(0);
    pub static CALLS: AtomicU64 = AtomicU64::new(0);

    /// The system's allocator, its live bytes counted (one relaxed add a call).
    struct Counting;

    // SAFETY: every call is the system allocator's own, with the same layout; only a counter is added.
    unsafe impl GlobalAlloc for Counting {
        unsafe fn alloc(&self, l: Layout) -> *mut u8 {
            CALLS.fetch_add(1, Ordering::Relaxed);
            // SAFETY: the caller's layout, passed on unchanged
            let p = unsafe { System.alloc(l) };
            if !p.is_null() {
                LIVE.fetch_add(l.size() as i64, Ordering::Relaxed);
            }
            p
        }
        unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
            CALLS.fetch_add(1, Ordering::Relaxed);
            // SAFETY: as alloc
            let p = unsafe { System.alloc_zeroed(l) };
            if !p.is_null() {
                LIVE.fetch_add(l.size() as i64, Ordering::Relaxed);
            }
            p
        }
        unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
            CALLS.fetch_add(1, Ordering::Relaxed);
            // SAFETY: a pointer this allocator gave, with its layout
            unsafe { System.dealloc(p, l) };
            LIVE.fetch_sub(l.size() as i64, Ordering::Relaxed);
        }
        unsafe fn realloc(&self, p: *mut u8, l: Layout, new: usize) -> *mut u8 {
            CALLS.fetch_add(1, Ordering::Relaxed);
            // SAFETY: a pointer this allocator gave, with its layout, and the caller's new size
            let q = unsafe { System.realloc(p, l, new) };
            if !q.is_null() {
                LIVE.fetch_add(new as i64 - l.size() as i64, Ordering::Relaxed);
            }
            q
        }
    }

    #[global_allocator]
    static ALLOCATOR: Counting = Counting;
}
