//! The headless check: `cargo run -p bridge --bin bridge-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<bridge::Bridge>("bridge")
}
