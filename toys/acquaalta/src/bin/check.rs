//! The headless check: `cargo run -p acquaalta --bin acquaalta-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<acquaalta::Acqua>("acquaalta")
}
