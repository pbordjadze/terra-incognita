//! The headless check: `cargo run -p tungara --bin tungara-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<tungara::Tungara>("tungara")
}
