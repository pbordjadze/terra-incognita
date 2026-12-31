//! The headless check: `cargo run -p bottle --bin bottle-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<bottle::Bottle>("bottle")
}
