//! The headless check: `cargo run -p sardines --bin sardines-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<sardines::Sardines>("sardines")
}
