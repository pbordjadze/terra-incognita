//! The headless check: `cargo run -p chasqui --bin chasqui-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<chasqui::Chasqui>("chasqui")
}
