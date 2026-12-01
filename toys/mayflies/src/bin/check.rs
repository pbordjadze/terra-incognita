//! The headless check: `cargo run -p mayflies --bin mayflies-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<mayflies::Mayflies>("mayflies")
}
