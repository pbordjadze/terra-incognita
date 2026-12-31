//! The headless check: `cargo run -p termites --bin termites-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<termites::Termites>("termites")
}
