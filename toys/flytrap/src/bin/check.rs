//! The headless check: `cargo run -p flytrap --bin flytrap-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<flytrap::Flytrap>("flytrap")
}
