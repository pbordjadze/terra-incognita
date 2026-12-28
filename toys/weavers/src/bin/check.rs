//! The headless check: `cargo run -p weavers --bin weavers-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<weavers::Weavers>("weavers")
}
