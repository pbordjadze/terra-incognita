//! The headless check: `cargo run -p cranes --bin cranes-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<cranes::Cranes>("cranes")
}
