//! The headless check: `cargo run -p rams --bin rams-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<rams::Rams>("rams")
}
