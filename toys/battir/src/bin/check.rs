//! The headless check: `cargo run -p battir --bin battir-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<battir::Battir>("battir")
}
