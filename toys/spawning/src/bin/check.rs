//! The headless check: `cargo run -p spawning --bin spawning-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<spawning::Spawning>("spawning")
}
