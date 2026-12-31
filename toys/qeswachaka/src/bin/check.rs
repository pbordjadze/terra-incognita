//! The headless check: `cargo run -p qeswachaka --bin qeswachaka-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<qeswachaka::Qeswachaka>("qeswachaka")
}
