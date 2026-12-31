//! The headless check: `cargo run -p tinikling --bin tinikling-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<tinikling::Tinikling>("tinikling")
}
