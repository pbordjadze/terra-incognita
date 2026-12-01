//! The device's log (`toy-log.txt`): a panic, a GPU error, a toy that could not start, and the launch's steps.

use std::sync::OnceLock;

static LOG: OnceLock<std::path::PathBuf> = OnceLock::new();

/// Where the device keeps the toy's log (`<Documents>/toy-log.txt`, visible in the Files app): the
/// shell sets it before the toy starts. A panic's message and place, a GPU error, a toy that could not
/// start are written there, so a crash on a phone can be read without a Mac.
pub fn set_log(path: std::path::PathBuf) {
    if LOG.set(path).is_ok() {
        std::panic::set_hook(Box::new(|info| {
            let at = info
                .location()
                .map(|l| format!("{}:{}", l.file(), l.line()))
                .unwrap_or_default();
            let msg = info
                .payload()
                .downcast_ref::<&str>()
                .map(|s| s.to_string())
                .or_else(|| info.payload().downcast_ref::<String>().cloned())
                .unwrap_or_default();
            log(&format!("panic at {at}: {msg}"));
        }));
    }
}

/// Where else the log's lines go: a browser's console (stderr goes nowhere in a browser's
/// WebAssembly; the web shell sets it).
static SINK: OnceLock<fn(&str)> = OnceLock::new();

/// Sends the log's lines to `sink` too (the web shell: the browser's console).
pub fn set_log_sink(sink: fn(&str)) {
    let _ = SINK.set(sink);
}

/// One line in the device's log (and stderr), stamped with seconds since 1970.
pub fn log(line: &str) {
    eprintln!("toy: {line}");
    if let Some(sink) = SINK.get() {
        sink(line);
    }
    if let Some(p) = LOG.get() {
        use std::io::Write;
        let t = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(p)
        {
            let _ = writeln!(f, "{t} {line}");
        }
    }
}

/// A launch step in the device's log, with the memory the app may still take there (iOS's
/// `os_proc_available_memory`, what the system kills on), so a toy that closes while it starts says
/// how far it got and how much room was left: the last line in `toy-log.txt` is the step it died in.
/// A toy may call it between its own heavy steps. Off the device: a line on stderr if `KIT_STEPS=1`.
pub fn step(what: &str) {
    #[cfg(target_os = "ios")]
    log(&format!(
        "launch: {what}; {} MB available",
        crate::shell::available_mb()
    ));
    // (in a browser: its console, through the web shell's sink)
    #[cfg(target_arch = "wasm32")]
    log(&format!("launch: {what}"));
    #[cfg(not(any(target_os = "ios", target_arch = "wasm32")))]
    if std::env::var("KIT_STEPS").is_ok_and(|v| v == "1") {
        eprintln!("toy: launch: {what}");
    }
}
