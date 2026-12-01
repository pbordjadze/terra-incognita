//! The headless check: `cargo run -p lanterns --bin lanterns-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<lanterns::Lanterns>("lanterns")
}
