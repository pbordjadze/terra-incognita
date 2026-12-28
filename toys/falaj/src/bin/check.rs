//! The headless check: `cargo run -p falaj --bin falaj-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<falaj::Falaj>("falaj")
}
