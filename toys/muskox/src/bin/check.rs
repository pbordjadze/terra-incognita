//! The headless check: `cargo run -p muskox --bin muskox-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<muskox::Muskox>("muskox")
}
