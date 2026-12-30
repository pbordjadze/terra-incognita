//! The headless check: `cargo run -p checkers --bin checkers-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<checkers::Checkers>("checkers")
}
