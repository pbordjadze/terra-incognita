//! The check with a crowd: the toy as it looks with strangers on the shared Earth (chorus `crowd.rs`), their
//! birds landing, singing and leaving. `CHORUS_CROWD` strangers (default 40); every other argument is the
//! check's (`chorus-crowd play toys/chorus/plans/crowd.json <out>`; tools/toys/chorus/crowd.sh films it).
fn main() {
    let n = std::env::var("CHORUS_CROWD")
        .ok()
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(40)
        .min(200);
    chorus::crowd::CROWD.store(n, std::sync::atomic::Ordering::Relaxed);
    toy_kit::check::main::<chorus::Chorus>("chorus")
}
