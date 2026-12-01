//! The headless check: `cargo run -p pillars --bin pillars-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<pillars::LightPillars>("pillars")
}
