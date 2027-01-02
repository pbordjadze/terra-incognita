//! The headless check: `cargo run -p hustai --bin hustai-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<hustai::Hustai>("hustai")
}
