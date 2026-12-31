//! The headless check: `cargo run -p sheepdogs --bin sheepdogs-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<sheepdogs::Sheepdogs>("sheepdogs")
}
