//! The headless check: `cargo run -p floods --bin floods-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<floods::Floods>("floods")
}
