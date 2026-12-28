//! The headless check: `cargo run -p sundarbans --bin sundarbans-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<sundarbans::Sundarbans>("sundarbans")
}
