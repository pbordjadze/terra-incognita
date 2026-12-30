//! The headless check: `cargo run -p erebus --bin erebus-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<erebus::Erebus>("erebus")
}
