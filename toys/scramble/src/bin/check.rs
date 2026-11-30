//! The headless check: `cargo run -p scramble --bin scramble-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<scramble::Scramble>("scramble")
}
