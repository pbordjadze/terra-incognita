//! The headless check: `cargo run -p mudskippers --bin mudskippers-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<mudskippers::Mudskippers>("mudskippers")
}
