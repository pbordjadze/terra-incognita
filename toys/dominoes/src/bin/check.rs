//! The headless check: `cargo run -p dominoes --bin dominoes-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<dominoes::Dominoes>("dominoes")
}
