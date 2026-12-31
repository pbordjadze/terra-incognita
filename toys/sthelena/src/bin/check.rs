//! The headless check: `cargo run -p sthelena --bin sthelena-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<sthelena::StHelena>("sthelena")
}
