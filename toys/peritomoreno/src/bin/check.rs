//! The headless check: `cargo run -p peritomoreno --bin peritomoreno-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<peritomoreno::PeritoMoreno>("peritomoreno")
}
