//! The headless check: `cargo run -p carrom --bin carrom-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<carrom::Carrom>("carrom")
}
