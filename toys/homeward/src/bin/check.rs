//! The headless check: `cargo run -p homeward --bin homeward-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<homeward::Homeward>("homeward")
}
