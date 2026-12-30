//! The headless check: `cargo run -p mintea --bin mintea-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<mintea::Mintea>("mintea")
}
