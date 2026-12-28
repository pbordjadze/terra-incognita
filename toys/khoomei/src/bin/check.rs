//! The headless check: `cargo run -p khoomei --bin khoomei-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<khoomei::Khoomei>("khoomei")
}
