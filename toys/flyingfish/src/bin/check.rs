//! The headless check: `cargo run -p flyingfish --bin flyingfish-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<flyingfish::FlyingFish>("flyingfish")
}
