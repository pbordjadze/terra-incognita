//! The headless check: `cargo run -p barnraising --bin barnraising-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<barnraising::Barn>("barnraising")
}
