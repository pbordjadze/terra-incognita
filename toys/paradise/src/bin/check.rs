//! The headless check: `cargo run -p paradise --bin paradise-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<paradise::Paradise>("paradise")
}
