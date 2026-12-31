//! The headless check: `cargo run -p gamelan --bin gamelan-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<gamelan::Gamelan>("gamelan")
}
