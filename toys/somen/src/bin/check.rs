//! The headless check: `cargo run -p somen --bin somen-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<somen::Somen>("somen")
}
