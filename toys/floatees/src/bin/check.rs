//! The headless check: `cargo run -p floatees --bin floatees-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<floatees::Floatees>("floatees")
}
