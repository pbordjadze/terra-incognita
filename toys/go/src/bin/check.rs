//! The headless check: `cargo run -p go --bin go-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<go::Go>("go")
}
