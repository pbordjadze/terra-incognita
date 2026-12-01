//! The headless check: `cargo run -p leafcutters --bin leafcutters-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<leafcutters::Leafcutters>("leafcutters")
}
