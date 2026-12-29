//! The headless check: `cargo run -p fogbeetle --bin fogbeetle-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<fogbeetle::FogBeetle>("fogbeetle")
}
