//! The headless check: `cargo run -p pahoehoe --bin pahoehoe-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<pahoehoe::Pahoehoe>("pahoehoe")
}
