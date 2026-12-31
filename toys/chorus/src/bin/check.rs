//! The headless check: `cargo run -p chorus --bin chorus-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<chorus::Chorus>("chorus")
}
