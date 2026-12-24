//! What the build and the computer say about themselves (`GAL-003`, `GAL-033`). Nothing here names
//! a user, a host or a path (`GAL-041`).

use jiff::Timestamp;
use rune::{AdapterInfo, RendererKind};

/// The first 12 characters of the pinned Rune revision, read from the lock file of this build.
pub const RUNE_REV: &str = rune_rev(include_str!("../../Cargo.lock"));

const fn rune_rev(lock: &'static str) -> &'static str {
    const MARK: &[u8] = b"anomalyco/rune?rev=";
    let bytes = lock.as_bytes();
    let mut at = 0;
    while at + MARK.len() + 12 <= bytes.len() {
        let mut i = 0;
        while i < MARK.len() && bytes[at + i] == MARK[i] {
            i += 1;
        }
        if i == MARK.len() {
            let (_, from) = lock.split_at(at + MARK.len());
            return from.split_at(12).0;
        }
        at += 1;
    }
    "unknown"
}

/// The version of this crate.
pub const CRATE_VERSION: &str = env!("CARGO_PKG_VERSION");

/// `release` or `debug`.
pub const PROFILE: &str = if cfg!(debug_assertions) {
    "debug"
} else {
    "release"
};

/// Whether this build runs in a browser.
pub const BROWSER: bool = cfg!(target_arch = "wasm32");

/// The operating system and architecture, or `browser`.
pub fn platform() -> String {
    if BROWSER {
        "browser".to_owned()
    } else {
        format!("{} {}", std::env::consts::OS, std::env::consts::ARCH)
    }
}

/// The version of the operating system, or the browser's user agent.
#[cfg(not(target_arch = "wasm32"))]
pub fn system() -> Option<String> {
    procwatch::os_version().map(|v| format!("{} {}", v.name(), v.version()))
}

/// The version of the operating system, or the browser's user agent.
#[cfg(target_arch = "wasm32")]
pub fn system() -> Option<String> {
    web_sys::window()?.navigator().user_agent().ok()
}

/// The number of processors.
#[cfg(not(target_arch = "wasm32"))]
pub fn processors() -> Option<u64> {
    std::thread::available_parallelism()
        .ok()
        .map(|n| n.get() as u64)
}

/// The number of processors.
#[cfg(target_arch = "wasm32")]
pub fn processors() -> Option<u64> {
    let n = web_sys::window()?.navigator().hardware_concurrency();
    (n >= 1.0).then_some(n as u64)
}

// The gallery is a host, not the library that RKA-055 keeps free of clocks.
#[cfg(not(target_arch = "wasm32"))]
#[allow(clippy::disallowed_methods)]
fn unix_ms() -> Option<i64> {
    let since = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?;
    i64::try_from(since.as_millis()).ok()
}

#[cfg(target_arch = "wasm32")]
fn unix_ms() -> Option<i64> {
    Some(web_sys::js_sys::Date::now() as i64)
}

fn now() -> Option<Timestamp> {
    Timestamp::from_millisecond(unix_ms()?).ok()
}

/// The time now in UTC, for `started_at`.
pub fn utc_now() -> Option<String> {
    now().map(|t| t.to_string())
}

#[allow(dead_code)] // Used by the tests and in a browser.
/// The file name of a recording made now (`recording.file_name`).
pub fn file_name() -> String {
    let stamp = now().map_or_else(String::new, |t| t.strftime("%Y-%m-%dT%H%M%SZ").to_string());
    format!("gallery-{stamp}.jsonl")
}

/// How the current frame is drawn (`GAL-003`).
pub fn drawing(renderer: RendererKind, adapter: Option<&AdapterInfo>) -> &'static str {
    if renderer == RendererKind::Cpu {
        return "CPU";
    }
    match adapter.map(|a| format!("{:?}", a.backend)).as_deref() {
        Some("Metal") => "Metal",
        Some("Vulkan") => "Vulkan",
        Some("Dx12") => "DirectX 12",
        Some("BrowserWebGpu") => "WebGPU",
        _ => "Unknown",
    }
}
