//! PdfWorld: PdfCraft on Android — GameActivity + eframe/wgpu, reusing PdfCraft's engine and egui UI.
//!
//! What is Android-specific lives here: the entry point and data folders, the file service over the
//! Storage Access Framework ([`files`]), touch pacing and finger-sized spacing ([`TouchShell`]), the
//! phone bars ([`phone`]), the update banner of the website build ([`pembaruan`]) and the JNI shim
//! ([`saf`]). The engine, the commands and the dialogs are PdfCraft's own.
#![cfg(target_os = "android")]

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};

use pdfcraft_ui_egui::{AppServices, PdfCraftApp};
use winit::platform::android::activity::AndroidApp;

mod files;
mod pembaruan;
mod phone;
mod saf;

/// The UI context of the running app, published on the first frame, so background threads (the
/// pickers, "Open with") can ask for a frame.
static UI_CTX: OnceLock<egui::Context> = OnceLock::new();

fn wake() {
    if let Some(ctx) = UI_CTX.get() {
        ctx.request_repaint();
    }
}

/// The interface speaks Indonesian (PdfWorld's own words; PdfCraft's follow its language setting).
static BAHASA_ID: AtomicBool = AtomicBool::new(false);

pub fn bahasa_id() -> bool {
    BAHASA_ID.load(Ordering::Relaxed)
}

/// PdfWorld's own text in the interface language.
pub fn l(id: &'static str, en: &'static str) -> &'static str {
    if bahasa_id() { id } else { en }
}

/// Everything the shell needs about the phone it runs on.
pub struct Phone {
    pub activity: usize,
    pub data_dir: PathBuf,
    pub files: Arc<files::AndroidFiles>,
    pub opens: craft::platform::open::IntakeSender,
}

/// Forwards everything to [`PdfCraftApp`], draws the phone bars around it and paces touches.
struct TouchShell {
    inner: PdfCraftApp,
    phone: phone::PhoneUi,
    tuned: bool,
    pace: TouchPace,
    drag: DragScroll,
    pembaruan: pembaruan::Bersama,
    /// When the preferences (recent files, tool styles, language…) were last written.
    saved_at: std::time::Instant,
}

impl TouchShell {
    /// Finger-sized spacing, applied after PdfCraft's own theme is in place (the first frame).
    fn tune(ctx: &egui::Context) {
        ctx.all_styles_mut(|style| {
            style.spacing.interact_size = egui::vec2(40.0, 40.0);
            style.spacing.button_padding = egui::vec2(10.0, 8.0);
            style.spacing.item_spacing = egui::vec2(8.0, 8.0);
            style.spacing.scroll.bar_width = style.spacing.scroll.bar_width.max(10.0);
            // A resting finger must not pop tooltips (they cover what they describe).
            style.interaction.show_tooltips_only_when_still = true;
        });
        let rect = ctx.content_rect();
        log::info!(
            "pdfworld: touch mode applied (ppp {}, logical {}×{} pt)",
            ctx.pixels_per_point(),
            rect.width().round(),
            rect.height().round()
        );
    }
}

impl eframe::App for TouchShell {
    fn logic(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        let _ = UI_CTX.set(ctx.clone());
        self.phone.before_logic(&mut self.inner, ctx);
        self.inner.logic(ctx, frame);
        // Android ends an app by killing its process, so eframe's save-on-exit never runs: the
        // preferences (Home's recent files among them) are written every few seconds instead. The
        // store writes only when something changed.
        if self.saved_at.elapsed() >= std::time::Duration::from_secs(3) {
            self.saved_at = std::time::Instant::now();
            self.inner.save_settings();
        }
    }

    fn raw_input_hook(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        self.drag.apply(ctx, raw, self.phone.scroll_area);
        self.pace.apply(ctx, raw);
        // Android's Back key: the phone UI closes its own sheet first; with a dialog open it is the
        // dialog's Escape; otherwise it reaches PdfCraft as Escape too (leaves a tool, a mode).
        let back = raw.events.iter().any(|e| matches!(e, egui::Event::Key { key: egui::Key::BrowserBack, pressed: true, .. }));
        if back && self.phone.back(&mut self.inner) {
            raw.events.retain(|e| !matches!(e, egui::Event::Key { key: egui::Key::BrowserBack, .. }));
        } else {
            for event in &mut raw.events {
                if let egui::Event::Key { key, .. } = event
                    && *key == egui::Key::BrowserBack
                {
                    *key = egui::Key::Escape;
                }
            }
        }
        self.inner.raw_input_hook(ctx, raw);
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        if !self.tuned {
            self.tuned = true;
            Self::tune(ui.ctx());
        }
        let ctx = ui.ctx().clone();
        let quit = self.phone.show(&mut self.inner, ui, frame);
        if let Some(url) = pembaruan::banner(&ctx, &self.pembaruan)
            && !saf::open_url(self.phone.phone.activity, &url)
        {
            log::warn!("pdfworld: could not open {url}");
        }
        if quit {
            eframe::App::on_exit(&mut self.inner, None);
            saf::quit(self.phone.phone.activity);
            std::thread::sleep(std::time::Duration::from_millis(800));
            std::process::exit(0);
        }
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        self.inner.save(storage);
    }

    fn on_exit(&mut self, gl: Option<&eframe::glow::Context>) {
        self.inner.on_exit(gl);
    }
}

/// Touch pacing. egui-winit turns a tap into "move here, press, release" that can all arrive in
/// one frame. Widgets that decide on the press from what the pointer hovered on the *previous*
/// frame (as craft's do) never see a hover before the press on a touch screen, and a tap that
/// presses and releases in the same frame can lose its click. So: a press arrives one frame after
/// the pointer has moved to its spot, and at most one button change goes through per frame; the
/// rest waits for the next frame (asked for at once).
#[derive(Default)]
struct TouchPace {
    held: Vec<egui::Event>,
    hover: Option<egui::Pos2>,
}

impl TouchPace {
    fn apply(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        let mut events = std::mem::take(&mut self.held);
        events.append(&mut raw.events);
        let mut out = Vec::with_capacity(events.len());
        let mut changes = 0;
        let mut rest = events.into_iter();
        for event in rest.by_ref() {
            match &event {
                egui::Event::PointerMoved(pos) => self.hover = Some(*pos),
                egui::Event::PointerGone => self.hover = None,
                egui::Event::PointerButton { pos, pressed, .. } => {
                    let fresh = *pressed && self.hover.is_none_or(|h| h.distance(*pos) > 0.5);
                    if fresh || changes > 0 {
                        // Hover first, the button next frame.
                        if fresh {
                            out.push(egui::Event::PointerMoved(*pos));
                            self.hover = Some(*pos);
                        }
                        self.held.push(event);
                        break;
                    }
                    changes += 1;
                }
                _ => {}
            }
            out.push(event);
        }
        self.held.extend(rest);
        raw.events = out;
        if !self.held.is_empty() {
            ctx.request_repaint();
        }
    }
}

/// One finger scrolls the page, as in phone PDF apps, also while a tool that selects or moves with
/// a drag (Edit text & images, Select, Fill & Sign) is on. A press on the document area is held:
/// - moved past a few points: it becomes scrolling (wheel deltas; the press never reaches the tool);
/// - lifted first: it goes through as a tap (caret, field, selection);
/// - held still for a moment: it goes through as a press, so a long press then a drag still moves
///   a text box.
#[derive(Default)]
struct DragScroll {
    state: Drag,
}

#[derive(Default)]
enum Drag {
    #[default]
    Idle,
    Waiting { start: egui::Pos2, at: f64, press: egui::Event },
    Scrolling { last: egui::Pos2 },
    Passing,
}

impl DragScroll {
    const SLOP: f32 = 10.0;
    const HOLD: f64 = 0.45;

    fn apply(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput, area: Option<egui::Rect>) {
        let now = raw.time.unwrap_or_default();
        let wheel = |delta: egui::Vec2| egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta,
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Unknown,
            modifiers: egui::Modifiers::NONE,
        };
        let mut out = Vec::with_capacity(raw.events.len());
        for event in std::mem::take(&mut raw.events) {
            let state = std::mem::take(&mut self.state);
            self.state = match (state, &event) {
                (Drag::Idle, egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: true, .. })
                    if area.is_some_and(|a| a.contains(*pos)) =>
                {
                    Drag::Waiting { start: *pos, at: now, press: event }
                }
                (Drag::Waiting { start, .. }, &egui::Event::PointerMoved(p)) if start.distance(p) > Self::SLOP => {
                    out.push(wheel(p - start));
                    out.push(event);
                    Drag::Scrolling { last: p }
                }
                (Drag::Waiting { press, .. }, egui::Event::PointerButton { pressed: false, .. }) => {
                    out.push(press);
                    out.push(event);
                    Drag::Idle
                }
                (Drag::Scrolling { last }, &egui::Event::PointerMoved(p)) => {
                    out.push(wheel(p - last));
                    out.push(event);
                    Drag::Scrolling { last: p }
                }
                (Drag::Scrolling { .. }, egui::Event::PointerButton { pressed: false, .. }) => Drag::Idle,
                (Drag::Passing, egui::Event::PointerButton { pressed: false, .. }) => {
                    out.push(event);
                    Drag::Idle
                }
                (state, _) => {
                    out.push(event);
                    state
                }
            };
        }
        if let Drag::Waiting { at, .. } = &self.state {
            let waited = now - at;
            if waited >= Self::HOLD {
                if let Drag::Waiting { press, .. } = std::mem::take(&mut self.state) {
                    out.push(press);
                }
                self.state = Drag::Passing;
            } else {
                ctx.request_repaint_after(std::time::Duration::from_secs_f64(Self::HOLD - waited));
            }
        }
        raw.events = out;
    }
}

/// Installs the framework runtime on eframe's context, with the interface fonts of `lang`. Once per
/// context, before the app is built. Android has one window and no OS frame to draw.
fn install_runtime(cc: &eframe::CreationContext<'_>, lang: pdfcraft_ui_egui::i18n::Lang) -> Result<(), String> {
    use craft::host::target::ShellInfo;
    use craft::ui::InstallSpec;
    let ctx = cc.egui_ctx.clone();
    let system = craft::ui::runtime::env::SystemReader::start(move || ctx.request_repaint());
    let spec = InstallSpec::new(ShellInfo::default(), Arc::new(craft::window::system::SystemWindows)).system(system);
    craft::ui::shell::embed::install(&cc.egui_ctx, spec, &pdfcraft_ui_egui::fonts::ui_fonts(lang))
        .map(drop)
        .map_err(|error| format!("the runtime could not be installed: {error}"))
}

/// Folders under the app's private data directory, named for the desktop variables the libraries
/// read (settings, recovery, fonts cache).
fn set_dirs(data_dir: &std::path::Path) {
    let set = |key: &str, sub: &str| {
        let dir = data_dir.join(sub);
        if let Err(e) = std::fs::create_dir_all(&dir) {
            log::warn!("pdfworld: cannot create {}: {e}", dir.display());
        }
        // SAFETY: (not unsafe code: `set_var` is an `unsafe fn` since edition 2024) called on the
        // main thread in `android_main`, before eframe or any other thread of ours starts.
        #[allow(unsafe_code)]
        unsafe {
            std::env::set_var(key, &dir);
        }
    };
    set("HOME", "");
    set("XDG_CONFIG_HOME", ".config");
    set("XDG_DATA_HOME", ".local/share");
    set("XDG_CACHE_HOME", ".cache");
    set("XDG_STATE_HOME", ".local/state");
    set("TMPDIR", ".cache/tmp");
}

/// Documents handed over by another app ("Open with", "Share"): the Java side lists them in
/// `dibuka-manifest.txt`; this thread claims the list and hands the paths to PdfCraft's intake.
fn watch_handed(data_dir: PathBuf, files: Arc<files::AndroidFiles>, opens: craft::platform::open::IntakeSender) {
    let list = data_dir.join("dibuka-manifest.txt");
    let taken = data_dir.join("dibuka-manifest.txt.diambil");
    let started = std::thread::Builder::new().name("pdfworld-dibuka".into()).spawn(move || {
        loop {
            std::thread::sleep(std::time::Duration::from_millis(300));
            if std::fs::rename(&list, &taken).is_err() {
                continue;
            }
            let opened = saf::read_manifest(&taken);
            let _ = std::fs::remove_file(&taken);
            if opened.is_empty() {
                continue;
            }
            log::info!("pdfworld: opened from another app: {} file(s)", opened.len());
            files.remember(&opened);
            opens.open(opened.into_iter().map(|o| o.path).collect());
            wake();
        }
    });
    if let Err(e) = started {
        log::warn!("pdfworld: cannot watch handed-over files: {e}");
    }
}

#[allow(unsafe_code)]
#[unsafe(no_mangle)]
fn android_main(app: AndroidApp) {
    android_logger::init_once(android_logger::Config::default().with_max_level(log::LevelFilter::Info).with_tag("PdfWorld"));
    log::info!("pdfworld: android_main entered (v{}, build {})", env!("CARGO_PKG_VERSION"), pembaruan::kode_ini());
    let data_dir = app.internal_data_path().unwrap_or_else(std::env::temp_dir);
    set_dirs(&data_dir);
    let activity = app.activity_as_ptr() as usize;
    // One language for PdfWorld's bars and PdfCraft's panels and dialogs: the choice kept in
    // `.bahasa-dipilih` ("id" or "en"), else English (the default since 1.0.3; Indonesian is one
    // tap away in the ⋮ menu). Before 1.0.3 the bars
    // followed the phone each start while PdfCraft kept its own saved setting, so the two parted.
    let first_run = data_dir.join(".bahasa-dipilih");
    let kept = std::fs::read_to_string(&first_run).ok().map(|t| t.trim().to_owned()).filter(|t| t == "id" || t == "en");
    let id = kept.as_deref() == Some("id");
    BAHASA_ID.store(id, Ordering::Relaxed);
    if kept.is_none()
        && let Err(e) = std::fs::write(&first_run, if id { "id" } else { "en" })
    {
        log::warn!("pdfworld: cannot write {}: {e}", first_run.display());
    }
    let dari_play = app.asset_manager().open(c"saluran.txt").is_some();
    log::info!("pdfworld: {} build", if dari_play { "Google Play" } else { "website" });
    let started = eframe::run_native(
        "PdfWorld",
        eframe::NativeOptions { android_app: Some(app), renderer: eframe::Renderer::Wgpu, ..Default::default() },
        Box::new(move |cc| {
            let settings = pdfcraft_ui_egui::settings::open();
            let lang = pdfcraft_ui_egui::i18n::Lang::from_pref(if bahasa_id() { "id" } else { "en" });
            install_runtime(cc, lang)?;
            let ctx = cc.egui_ctx.clone();
            let wake = craft::host::Wake::new(move || ctx.request_repaint());
            let (intake, opens) = craft::platform::open::FileIntake::new(wake);
            let files = files::AndroidFiles::new(activity, data_dir.clone(), crate::wake);
            let host = craft::host::Host::builder(pdfcraft_ui_egui::APP_INFO)
                .files(Arc::new(files::Service(Arc::clone(&files))))
                .i18n(pdfcraft_ui_egui::i18n::host_catalogs())
                .build();
            let mut inner = PdfCraftApp::with_host(Arc::new(host), AppServices::system(&cc.egui_ctx, intake));
            inner.apply_settings(settings.get());
            inner.attach_settings(settings);
            inner.language = if bahasa_id() { "id".to_owned() } else { "en".to_owned() };
            watch_handed(data_dir.clone(), Arc::clone(&files), opens.clone());
            let pembaruan = pembaruan::Bersama::default();
            if !dari_play {
                pembaruan::mulai(pembaruan.clone(), crate::wake, activity, data_dir.clone());
            }
            let phone = phone::PhoneUi::new(Phone { activity, data_dir: data_dir.clone(), files, opens }, dari_play);
            Ok(Box::new(TouchShell { inner, phone, tuned: false, pace: TouchPace::default(), drag: DragScroll::default(), pembaruan, saved_at: std::time::Instant::now() }))
        }),
    );
    if let Err(e) = started {
        log::error!("pdfworld: eframe exited: {e}");
    }
    saf::quit(activity);
}
