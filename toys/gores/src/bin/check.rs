//! The headless check: `cargo run -p gores --bin gores-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<gores::Gores>("gores")
}
