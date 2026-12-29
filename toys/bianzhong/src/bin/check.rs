//! The headless check: `cargo run -p bianzhong --bin bianzhong-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<bianzhong::Bianzhong>("bianzhong")
}
