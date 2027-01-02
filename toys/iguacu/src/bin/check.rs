//! The headless check: `cargo run -p iguacu --bin iguacu-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<iguacu::Iguacu>("iguacu")
}
