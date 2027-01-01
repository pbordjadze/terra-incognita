//! The headless check: `cargo run -p seine --bin seine-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<seine::Seine>("seine")
}
