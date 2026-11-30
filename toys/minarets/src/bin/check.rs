//! The headless check: `cargo run -p minarets --bin minarets-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<minarets::Minarets>("minarets")
}
