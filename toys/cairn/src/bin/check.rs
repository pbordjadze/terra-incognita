//! The headless check: `cargo run -p cairn --bin cairn-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<cairn::Cairn>("cairn")
}
