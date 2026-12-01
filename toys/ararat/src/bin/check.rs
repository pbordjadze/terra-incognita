//! The headless check: `cargo run -p ararat --bin ararat-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<ararat::Ararat>("ararat")
}
