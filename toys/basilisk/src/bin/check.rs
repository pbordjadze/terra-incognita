//! The headless check: `cargo run -p basilisk --bin basilisk-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<basilisk::Basilisk>("basilisk")
}
