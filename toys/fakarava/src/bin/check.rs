//! The headless check: `cargo run -p fakarava --bin fakarava-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<fakarava::Fakarava>("fakarava")
}
