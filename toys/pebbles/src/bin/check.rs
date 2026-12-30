//! The headless check: `cargo run -p pebbles --bin pebbles-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<pebbles::Pebbles>("pebbles")
}
