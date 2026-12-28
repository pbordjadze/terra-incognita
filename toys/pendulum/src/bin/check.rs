//! The headless check: `cargo run -p pendulum --bin pendulum-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<pendulum::Pendulum>("pendulum")
}
