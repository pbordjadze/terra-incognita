//! The headless check: `cargo run -p kecak --bin kecak-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<kecak::Kecak>("kecak")
}
