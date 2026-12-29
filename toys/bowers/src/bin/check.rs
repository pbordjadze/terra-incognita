//! The headless check: `cargo run -p bowers --bin bowers-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<bowers::Bowers>("bowers")
}
