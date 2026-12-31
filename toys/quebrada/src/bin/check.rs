//! The headless check: `cargo run -p quebrada --bin quebrada-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<quebrada::Quebrada>("quebrada")
}
