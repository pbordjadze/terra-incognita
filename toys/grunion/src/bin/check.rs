//! The headless check: `cargo run -p grunion --bin grunion-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<grunion::Grunion>("grunion")
}
