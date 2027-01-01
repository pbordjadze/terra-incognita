//! The headless check: `cargo run -p tides --bin tides-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<tides::Tides>("tides")
}
