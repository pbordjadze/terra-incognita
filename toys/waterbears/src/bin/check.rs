//! The headless check: `cargo run -p waterbears --bin waterbears-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<waterbears::WaterBears>("waterbears")
}
