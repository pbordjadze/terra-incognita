//! The headless check: `cargo run -p cresta --bin cresta-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<cresta::Cresta>("cresta")
}
