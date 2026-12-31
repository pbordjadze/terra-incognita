//! The headless check: `cargo run -p nyunga --bin nyunga-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<nyunga::Nyunga>("nyunga")
}
