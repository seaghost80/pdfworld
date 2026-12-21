#[cfg(all(unix, not(any(target_os = "macos", target_os = "android", target_os = "emscripten"))))]
mod linux;
#[cfg(all(
	unix,
	not(any(target_os = "macos", target_os = "android", target_os = "emscripten"))
))]
pub use linux::*;

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::*;

#[cfg(target_os = "macos")]
mod osx;
#[cfg(target_os = "macos")]
pub use osx::*;

// PdfWorld (Android): no system clipboard backend yet; every call says the clipboard is not
// supported, so callers fall back to their own in-app clipboard.
#[cfg(target_os = "android")]
mod android;
#[cfg(target_os = "android")]
pub use android::*;
