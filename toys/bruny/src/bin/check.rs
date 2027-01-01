//! The headless check: `cargo run -p bruny --bin bruny-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<bruny::Bruny>("bruny")
}
