//! The headless check: `cargo run -p goldpan --bin goldpan-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<goldpan::Goldpan>("goldpan")
}
