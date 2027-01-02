//! The headless check: `cargo run -p terni --bin terni-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<terni::Terni>("terni")
}
