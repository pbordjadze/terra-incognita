//! The headless check: `cargo run -p castells --bin castells-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<castells::Castells>("castells")
}
