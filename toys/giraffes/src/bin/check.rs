//! The headless check: `cargo run -p giraffes --bin giraffes-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<giraffes::Giraffes>("giraffes")
}
