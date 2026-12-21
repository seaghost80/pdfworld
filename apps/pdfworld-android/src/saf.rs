// SAFETY: this module is the crate's JNI/FFI shim and the only place it wraps raw pointers. Every
// `unsafe` block is annotated with its own `// SAFETY:` justification below; the rest of the crate
// keeps `unsafe_code = "deny"` (see `Cargo.toml`).
#![allow(unsafe_code)]

//! Storage Access Framework bridge to the Java side (`SafBridge`, `MainActivity`).
//!
//! PdfCraft's engine works with paths, not `content://` URIs: the Java side copies a picked or
//! handed-over document into the app's own directory and lists `path \t uri \t writable` in a
//! manifest file; a "save as" destination comes back as a URI in `simpan-uri.txt`, and the bytes the
//! engine wrote locally are copied there with [`write_uri`].
//!
//! The pickers block their calling thread (they poll the Java `*Done` flags), so they are only
//! called from background threads, never from the egui UI thread.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use jni::objects::{JObject, JValue};
use jni::{JavaVM, jni_sig, jni_str};

/// One document copied in: the local copy, its source URI and whether the source may be written.
#[derive(Clone, Debug)]
pub struct Opened {
    pub path: PathBuf,
    pub uri: String,
    pub writable: bool,
}

/// Attach the current thread, look up the activity object and run `body`.
fn call<T>(activity: usize, body: impl FnOnce(&mut jni::Env<'_>, &JObject<'_>) -> jni::errors::Result<T>) -> Option<T> {
    let ctx = ndk_context::android_context();
    // SAFETY: `ndk_context` is set up by android-activity before `android_main` runs and stays
    // valid for the life of the process; `from_raw` only wraps the pointer in the jni crate's type.
    let vm = unsafe { JavaVM::from_raw(ctx.vm().cast()) };
    vm.attach_current_thread(|env| -> jni::errors::Result<T> {
        // SAFETY: the pointer is `AndroidApp::activity_as_ptr()`, a reference to the running
        // activity that is valid for the whole process; `JObject::from_raw` borrows it for this JNI
        // frame.
        let activity = unsafe { JObject::from_raw(env, activity as *mut _) };
        body(env, &activity)
    })
    .map_err(|e| log::warn!("pdfworld: JNI call failed: {e}"))
    .ok()
}

/// Poll a boolean method of the activity until it is true or `$timeout` passes.
macro_rules! wait_for {
    ($env:expr, $activity:expr, $flag:literal, $timeout:expr) => {{
        let timeout: Duration = $timeout;
        let deadline = Instant::now() + timeout;
        loop {
            if $env.call_method($activity, jni_str!($flag), jni_sig!("()Z"), &[])?.z().unwrap_or(false) {
                break Ok(true);
            }
            if Instant::now() > deadline {
                log::warn!("pdfworld: picker timed out after {timeout:?}");
                break Ok(false);
            }
            std::thread::sleep(Duration::from_millis(200));
        }
    }};
}

/// Open the system document picker; the documents copied in (empty when cancelled).
pub fn pick_open(activity: usize, data_dir: &Path, many: bool) -> Vec<Opened> {
    let manifest = data_dir.join("buka-manifest.txt");
    let _ = std::fs::remove_file(&manifest);
    let done = call(activity, |env, activity| {
        env.call_method(activity, jni_str!("safPickOpen"), jni_sig!("(Z)V"), &[JValue::Bool(many)])?;
        wait_for!(env, activity, "safOpenDone", Duration::from_secs(60 * 60))
    });
    if done != Some(true) {
        return Vec::new();
    }
    read_manifest(&manifest)
}

/// Ask where a new file called `name` should go; the destination URI, or `None` when cancelled.
pub fn pick_save(activity: usize, data_dir: &Path, name: &str) -> Option<String> {
    let answer = data_dir.join("simpan-uri.txt");
    let _ = std::fs::remove_file(&answer);
    let done = call(activity, |env, activity| {
        let name = env.new_string(name)?;
        env.call_method(activity, jni_str!("safPickSave"), jni_sig!("(Ljava/lang/String;)V"), &[JValue::Object(&name)])?;
        wait_for!(env, activity, "safSaveDone", Duration::from_secs(60 * 60))
    });
    if done != Some(true) {
        return None;
    }
    std::fs::read_to_string(&answer).ok().map(|s| s.trim().to_owned()).filter(|s| !s.is_empty())
}

/// Copy the file at `path` over the document at `uri`. `quiet` leaves out the "Saved" notice.
pub fn write_uri(activity: usize, path: &Path, uri: &str, quiet: bool) -> bool {
    call(activity, |env, activity| {
        let path = env.new_string(path.to_string_lossy())?;
        let uri = env.new_string(uri)?;
        env.call_method(
            activity,
            jni_str!("safWriteUri"),
            jni_sig!("(Ljava/lang/String;Ljava/lang/String;Z)Z"),
            &[JValue::Object(&path), JValue::Object(&uri), JValue::Bool(quiet)],
        )?
        .z()
    })
    .unwrap_or(false)
}

/// Share the app's own file at `path` with another app (the system share sheet).
pub fn share(activity: usize, path: &Path) -> bool {
    call(activity, |env, activity| {
        let path = env.new_string(path.to_string_lossy())?;
        env.call_method(activity, jni_str!("safShare"), jni_sig!("(Ljava/lang/String;)Z"), &[JValue::Object(&path)])?.z()
    })
    .unwrap_or(false)
}

/// Open an `https://` link in the browser.
pub fn open_url(activity: usize, url: &str) -> bool {
    call(activity, |env, activity| {
        let url = env.new_string(url)?;
        env.call_method(activity, jni_str!("safOpenUrl"), jni_sig!("(Ljava/lang/String;)Z"), &[JValue::Object(&url)])?.z()
    })
    .unwrap_or(false)
}

/// Ask for one line of text in a system dialog (the soft keyboard comes with it); `None` when the
/// user cancels.
pub fn ask_text(activity: usize, data_dir: &Path, title: &str, initial: &str) -> Option<String> {
    let answer = data_dir.join("text-prompt.txt");
    let _ = std::fs::remove_file(&answer);
    let done = call(activity, |env, activity| {
        let (title, initial) = (env.new_string(title)?, env.new_string(initial)?);
        env.call_method(
            activity,
            jni_str!("askText"),
            jni_sig!("(Ljava/lang/String;Ljava/lang/String;)V"),
            &[JValue::Object(&title), JValue::Object(&initial)],
        )?;
        std::thread::sleep(Duration::from_millis(300));
        wait_for!(env, activity, "askTextDone", Duration::from_secs(60 * 60))
    });
    if done != Some(true) {
        return None;
    }
    std::fs::read_to_string(&answer).ok()
}

/// After the egui loop has ended (Exit): close the activity and its task, then end the process.
pub fn quit(activity: usize) {
    if call(activity, |env, activity| env.call_method(activity, jni_str!("keluar"), jni_sig!("()V"), &[])?.v()).is_none() {
        log::warn!("pdfworld: could not close the activity");
    }
}

/// `path \t uri \t 1|0` per line.
pub fn read_manifest(path: &Path) -> Vec<Opened> {
    let Ok(text) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    text.lines()
        .filter_map(|line| {
            let mut parts = line.split('\t');
            let path = parts.next()?.trim();
            if path.is_empty() {
                return None;
            }
            let uri = parts.next().unwrap_or("").trim().to_owned();
            let writable = parts.next().map(str::trim) == Some("1");
            Some(Opened { path: PathBuf::from(path), uri, writable })
        })
        .collect()
}

/// Fetch `url` (a small text) into `<data_dir>/<file>` on a Java thread; returns at once.
pub fn fetch_text(activity: usize, url: &str, file: &str) {
    let ok = call(activity, |env, activity| {
        let (url, file) = (env.new_string(url)?, env.new_string(file)?);
        env.call_method(
            activity,
            jni_str!("ambilTeks"),
            jni_sig!("(Ljava/lang/String;Ljava/lang/String;)V"),
            &[JValue::Object(&url), JValue::Object(&file)],
        )?
        .v()
    });
    if ok.is_none() {
        log::warn!("pdfworld: could not start the update check");
    }
}
