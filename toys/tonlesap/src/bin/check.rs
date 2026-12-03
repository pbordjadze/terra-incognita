//! The headless check: `cargo run -p tonlesap --bin tonlesap-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<tonlesap::TonleSap>("tonlesap")
}
