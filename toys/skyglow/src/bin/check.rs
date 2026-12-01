//! The headless check: `cargo run -p skyglow --bin skyglow-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<skyglow::Skyglow>("skyglow")
}
