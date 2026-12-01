//! The headless check: `cargo run -p batumi --bin batumi-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<batumi::Batumi>("batumi")
}
