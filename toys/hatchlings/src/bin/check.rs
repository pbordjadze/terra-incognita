//! The headless check: `cargo run -p hatchlings --bin hatchlings-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<hatchlings::Hatchlings>("hatchlings")
}
