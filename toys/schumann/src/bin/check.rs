//! The headless check: `cargo run -p schumann --bin schumann-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<schumann::Schumann>("schumann")
}
