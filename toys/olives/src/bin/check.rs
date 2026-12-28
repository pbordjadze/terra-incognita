//! The headless check: `cargo run -p olives --bin olives-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<olives::Olives>("olives")
}
