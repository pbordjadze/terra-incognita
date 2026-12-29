//! The headless check: `cargo run -p oware --bin oware-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<oware::Oware>("oware")
}
