//! The headless check: `cargo run -p gates --bin gates-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<gates::Gates>("gates")
}
