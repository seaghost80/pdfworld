//! PdfCraft's file service ([`craft::host::Files`]) over Android's Storage Access Framework.
//!
//! - **Open**: the system picker; the Java side copies each document into the app's own folder and
//!   the answer is those local paths. The source URI is remembered with the path.
//! - **Save** (in place): the engine writes the local copy through [`Files::write`]; when the
//!   copy came from a document that may be written, its bytes go back to that document too, so a
//!   saved PDF is updated where the user keeps it. A document that may not be written back (opened
//!   read-only from another app) asks once where to keep it ("Save to…") and remembers the answer.
//! - **Save as**: the system "create document" picker gives a URI; the answer is a local path in
//!   `simpan/`, and the write that follows is copied to the URI.
//!
//! Pickers run on their own threads (they wait for the user); answers are collected by
//! [`Files::take_answer`] on a later frame, which the wake asks for.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;

use craft::host::{FileError, Files, PickId, PickKind, PickRequest, Picked, WriteIntent};

use crate::saf;

/// Where a local copy's bytes also go.
#[derive(Clone, Debug)]
struct Source {
    uri: String,
    writable: bool,
}

#[derive(Default)]
struct State {
    answers: Vec<(PickId, Picked)>,
    forgotten: Vec<PickId>,
    sources: HashMap<PathBuf, Source>,
    /// A read-only source already asked "Save to…" for (so one save asks once).
    asking: Vec<PathBuf>,
}

pub struct AndroidFiles {
    activity: usize,
    data_dir: PathBuf,
    next: AtomicU64,
    pending: AtomicUsize,
    state: Mutex<State>,
    wake: Box<dyn Fn() + Send + Sync>,
}

impl AndroidFiles {
    pub fn new(activity: usize, data_dir: PathBuf, wake: impl Fn() + Send + Sync + 'static) -> Arc<Self> {
        Arc::new(Self {
            activity,
            data_dir,
            next: AtomicU64::new(0),
            pending: AtomicUsize::new(0),
            state: Mutex::new(State::default()),
            wake: Box::new(wake),
        })
    }

    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn ticket(&self) -> PickId {
        PickId(self.next.fetch_add(1, Ordering::Relaxed) + 1)
    }

    fn answer(&self, id: PickId, picked: Picked) {
        {
            let mut state = self.state();
            if let Some(at) = state.forgotten.iter().position(|f| *f == id) {
                state.forgotten.remove(at);
            } else {
                state.answers.push((id, picked));
            }
        }
        self.pending.fetch_sub(1, Ordering::Relaxed);
        (self.wake)();
    }

    /// Remember documents copied in (by the picker or "Open with") with their sources.
    pub fn remember(&self, opened: &[saf::Opened]) {
        let mut state = self.state();
        for o in opened {
            if !o.uri.is_empty() {
                state.sources.insert(o.path.clone(), Source { uri: o.uri.clone(), writable: o.writable });
            }
        }
    }

    /// Whether `path` is a copy of a document elsewhere on the phone that saving updates.
    pub fn writes_back(&self, path: &Path) -> bool {
        self.state().sources.get(path).is_some_and(|s| s.writable)
    }

    /// A fresh folder under `<data>/<sub>/` for one file (the name stays as the user gave it).
    fn fresh_dir(&self, sub: &str) -> PathBuf {
        let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis());
        let n = self.next.fetch_add(1, Ordering::Relaxed);
        let dir = self.data_dir.join(sub).join(format!("{stamp}-{n}"));
        if let Err(e) = std::fs::create_dir_all(&dir) {
            log::warn!("pdfworld: cannot create {}: {e}", dir.display());
        }
        dir
    }

    /// The name a "save as" suggests: the request's, with its extension.
    fn suggested_name(request: &PickRequest) -> String {
        let mut name = request.file_name.clone().unwrap_or_else(|| "dokumen".to_owned());
        name = name.replace(['/', '\\', '\t', '\n'], "_");
        let ext = request
            .suggested_extension
            .clone()
            .or_else(|| request.filters.first().and_then(|f| f.extensions.first().cloned()));
        if let Some(ext) = ext
            && !name.to_ascii_lowercase().ends_with(&format!(".{ext}"))
        {
            name = format!("{name}.{ext}");
        }
        name
    }

    /// Ask where to keep a document that cannot be written back, then copy it there.
    fn ask_destination(self: &Arc<Self>, path: PathBuf) {
        {
            let mut state = self.state();
            if state.asking.contains(&path) {
                return;
            }
            state.asking.push(path.clone());
        }
        let this = Arc::clone(self);
        std::thread::spawn(move || {
            let name = path.file_name().map_or_else(|| "dokumen.pdf".to_owned(), |n| n.to_string_lossy().into_owned());
            if let Some(uri) = saf::pick_save(this.activity, &this.data_dir, &name)
                && saf::write_uri(this.activity, &path, &uri, false)
            {
                this.state().sources.insert(path.clone(), Source { uri, writable: true });
            }
            this.state().asking.retain(|p| p != &path);
        });
    }
}

/// Atomic write: a temp file beside `path`, renamed over it.
fn write_local(path: &Path, bytes: &[u8]) -> Result<(), FileError> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension(format!("{}.tmp", path.extension().and_then(|e| e.to_str()).unwrap_or("")));
    std::fs::write(&tmp, bytes).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        FileError::from(e)
    })?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

/// The trait object the host holds; the `Arc` lets the pickers' threads outlive a call.
pub struct Service(pub Arc<AndroidFiles>);

impl Files for Service {
    fn pick(&self, request: PickRequest) -> PickId {
        let files = &self.0;
        let id = files.ticket();
        files.pending.fetch_add(1, Ordering::Relaxed);
        let this = Arc::clone(files);
        match request.kind {
            PickKind::Open | PickKind::OpenMany => {
                let many = request.kind == PickKind::OpenMany;
                std::thread::spawn(move || {
                    let opened = saf::pick_open(this.activity, &this.data_dir, many);
                    this.remember(&opened);
                    let paths: Vec<PathBuf> = opened.into_iter().map(|o| o.path).collect();
                    let picked = if paths.is_empty() { Picked::Cancelled } else { Picked::Paths(paths) };
                    this.answer(id, picked);
                });
            }
            PickKind::Save => {
                std::thread::spawn(move || {
                    let name = AndroidFiles::suggested_name(&request);
                    let picked = match saf::pick_save(this.activity, &this.data_dir, &name) {
                        Some(uri) => {
                            let path = this.fresh_dir("simpan").join(&name);
                            this.state().sources.insert(path.clone(), Source { uri, writable: true });
                            Picked::Paths(vec![path])
                        }
                        None => Picked::Cancelled,
                    };
                    this.answer(id, picked);
                });
            }
            PickKind::Folder => {
                let text = if crate::bahasa_id() {
                    "Memilih folder belum bisa di HP. Simpan satu per satu dengan Simpan sebagai."
                } else {
                    "Choosing a folder isn't available on the phone yet. Save files one at a time with Save as."
                };
                this.answer(id, Picked::Unavailable(text.to_owned()));
            }
        }
        id
    }

    fn take_answer(&self, id: PickId) -> Option<Picked> {
        let mut state = self.0.state();
        let at = state.answers.iter().position(|(a, _)| *a == id)?;
        Some(state.answers.remove(at).1)
    }

    fn forget(&self, id: PickId) {
        let mut state = self.0.state();
        let before = state.answers.len();
        state.answers.retain(|(a, _)| *a != id);
        if state.answers.len() == before && id.0 <= self.0.next.load(Ordering::Relaxed) {
            state.forgotten.push(id);
        }
    }

    fn pick_pending(&self) -> bool {
        self.0.pending.load(Ordering::Relaxed) > 0
    }

    fn read(&self, path: &Path) -> Result<Vec<u8>, FileError> {
        std::fs::read(path).map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => FileError::NotFound(path.to_path_buf()),
            std::io::ErrorKind::PermissionDenied => FileError::PermissionDenied(path.to_path_buf()),
            _ => FileError::Other(e.to_string()),
        })
    }

    fn write(&self, path: &Path, bytes: &[u8], intent: WriteIntent) -> Result<bool, FileError> {
        write_local(path, bytes)?;
        let source = self.0.state().sources.get(path).cloned();
        match source {
            Some(Source { uri, writable: true }) => {
                // The app says "Saved …" itself; only a failure is worth a second notice.
                if !saf::write_uri(self.0.activity, path, &uri, true) {
                    return Err(FileError::Other(if crate::bahasa_id() {
                        "berkas asli tidak bisa ditulis (izin ditolak)".to_owned()
                    } else {
                        "the original file couldn't be written (permission denied)".to_owned()
                    }));
                }
            }
            Some(Source { writable: false, .. }) => self.0.ask_destination(path.to_path_buf()),
            None => {
                // A file of the app's own (written by a "save" into its folder): offer a place
                // outside the app for an in-place save of a document that has no home yet.
                if matches!(intent, WriteIntent::Save) && path.starts_with(&self.0.data_dir) {
                    self.0.ask_destination(path.to_path_buf());
                }
            }
        }
        Ok(false)
    }

    fn exists(&self, path: &Path) -> bool {
        path.exists()
    }

    fn last_folder(&self, _purpose: &str) -> Option<PathBuf> {
        None
    }

    fn save(&self, request: PickRequest, bytes: Vec<u8>) -> PickId {
        let files = &self.0;
        let id = files.ticket();
        files.pending.fetch_add(1, Ordering::Relaxed);
        let this = Arc::clone(files);
        std::thread::spawn(move || {
            let name = AndroidFiles::suggested_name(&request);
            let picked = match saf::pick_save(this.activity, &this.data_dir, &name) {
                Some(uri) => {
                    let path = this.fresh_dir("simpan").join(&name);
                    match write_local(&path, &bytes) {
                        Ok(()) if saf::write_uri(this.activity, &path, &uri, true) => {
                            this.state().sources.insert(path.clone(), Source { uri, writable: true });
                            Picked::Paths(vec![path])
                        }
                        Ok(()) => Picked::Failed("the destination couldn't be written".to_owned()),
                        Err(e) => Picked::Failed(e.to_string()),
                    }
                }
                None => Picked::Cancelled,
            };
            this.answer(id, picked);
        });
        id
    }

    fn can_pick(&self) -> bool {
        true
    }

    fn browser_saves(&self) -> bool {
        false
    }
}
