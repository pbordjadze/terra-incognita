//! The headless check: `cargo run -p wrens --bin wrens-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<wrens::Wrens>("wrens")
}
