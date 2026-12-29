//! The headless check: `cargo run -p dragonboats --bin dragonboats-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<dragonboats::Dragonboats>("dragonboats")
}
