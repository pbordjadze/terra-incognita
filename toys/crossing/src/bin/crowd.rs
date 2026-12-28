//! The crowd harness: the toy's headless check with forty made-up strangers in its world (`crowd.rs`), so the
//! herd can be seen as it is with a crowd of people's animals in it. Run from `toys/`:
//! `cargo run --release -p crossing --bin crossing-crowd -- play crossing/plans/crowd.json <out-dir>`
//! (`CROSSING_CROWD=<n>` for another number of strangers).
fn main() {
    let n = std::env::var("CROSSING_CROWD")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(40);
    crossing::CROWD.store(n, std::sync::atomic::Ordering::Relaxed);
    toy_kit::check::main::<crossing::Crossing>("crossing")
}
