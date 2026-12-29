//! The headless check: `cargo run -p atacama --bin atacama-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<atacama::Atacama>("atacama")
}
