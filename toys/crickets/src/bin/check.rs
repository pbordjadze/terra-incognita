//! The headless check: `cargo run -p crickets --bin crickets-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<crickets::Crickets>("crickets")
}
