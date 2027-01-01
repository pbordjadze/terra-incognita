//! The headless check: `cargo run -p mousing --bin mousing-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<mousing::Mousing>("mousing")
}
