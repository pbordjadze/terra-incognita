//! The headless check: `cargo run -p sunstone --bin sunstone-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<sunstone::Sunstone>("sunstone")
}
