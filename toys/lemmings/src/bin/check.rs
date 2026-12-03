//! The headless check: `cargo run -p lemmings --bin lemmings-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<lemmings::Lemmings>("lemmings")
}
