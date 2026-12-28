//! The headless check: `cargo run -p ringing --bin ringing-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<ringing::Ringing>("ringing")
}
