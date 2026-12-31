//! The headless check: `cargo run -p otters --bin otters-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<otters::Otters>("otters")
}
