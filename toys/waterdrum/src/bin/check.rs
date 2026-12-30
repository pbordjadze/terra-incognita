//! The headless check: `cargo run -p waterdrum --bin waterdrum-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<waterdrum::Waterdrum>("waterdrum")
}
