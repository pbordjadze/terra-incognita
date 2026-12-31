//! The headless check: `cargo run -p rut --bin rut-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<rut::Rut>("rut")
}
