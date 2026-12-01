//! The headless check: `cargo run -p rollcloud --bin rollcloud-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<rollcloud::RollCloud>("rollcloud")
}
