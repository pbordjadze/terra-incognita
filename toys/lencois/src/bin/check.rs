//! The headless check: `cargo run -p lencois --bin lencois-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<lencois::Lencois>("lencois")
}
