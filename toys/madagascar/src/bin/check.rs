//! The headless check: `cargo run -p madagascar --bin madagascar-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<madagascar::Madagascar>("madagascar")
}
