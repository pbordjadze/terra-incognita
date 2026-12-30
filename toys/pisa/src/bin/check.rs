//! The headless check: `cargo run -p pisa --bin pisa-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<pisa::Pisa>("pisa")
}
