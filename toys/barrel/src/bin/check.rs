//! The headless check: `cargo run -p barrel --bin barrel-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<barrel::Barrel>("barrel")
}
