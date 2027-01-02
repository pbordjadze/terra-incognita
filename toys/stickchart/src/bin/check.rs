//! The headless check: `cargo run -p stickchart --bin stickchart-check --release -- play <plan.json> <out-dir>` (toy-kit check.rs).
fn main() {
    toy_kit::check::main::<stickchart::StickChart>("stickchart")
}
