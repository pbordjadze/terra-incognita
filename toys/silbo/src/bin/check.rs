//! The headless check: `cargo run -p silbo --bin silbo-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<silbo::Silbo>("silbo")
}
