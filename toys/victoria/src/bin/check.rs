//! The headless check: `cargo run -p victoria --bin victoria-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<victoria::Victoria>("victoria")
}
