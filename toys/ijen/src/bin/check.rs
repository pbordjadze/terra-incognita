//! The headless check: `cargo run -p ijen --bin ijen-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<ijen::Ijen>("ijen")
}
