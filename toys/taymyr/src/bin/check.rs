//! The headless check: `cargo run -p taymyr --bin taymyr-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<taymyr::Taymyr>("taymyr")
}
