//! The headless check: `cargo run -p swarm --bin swarm-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<swarm::Swarm>("swarm")
}
