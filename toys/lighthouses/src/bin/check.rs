//! The headless check: `cargo run -p lighthouses --bin lighthouses-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<lighthouses::Lighthouses>("lighthouses")
}
