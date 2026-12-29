//! The headless check: `cargo run -p taiko --bin taiko-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<taiko::Taiko>("taiko")
}
