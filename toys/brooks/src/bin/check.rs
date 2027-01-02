//! The headless check: `cargo run -p brooks --bin brooks-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<brooks::Brooks>("brooks")
}
