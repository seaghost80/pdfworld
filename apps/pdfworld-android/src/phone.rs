//! The phone bars around PdfCraft's window: a top bar (tools, document name, more), a bottom bar
//! with the everyday actions, and sheets that slide up from the bottom (every PdfCraft tool by
//! group; view and file actions; About). Everything here is plain egui buttons sized for a finger;
//! each action runs PdfCraft's own registered command, so the result is the desktop app's.

use std::path::PathBuf;

use pdfcraft_ui_egui::PdfCraftApp;

use pdfcraft_ui_egui::comments::CommentTool;

use crate::{Phone, l, saf};

/// Which sheet is up.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Sheet {
    None,
    Tools,
    More,
    About,
}

pub struct PhoneUi {
    pub phone: Phone,
    dari_play: bool,
    sheet: Sheet,
    /// The document the hand tool was last set up for.
    set_up_for: Option<pdfcraft_engine::DocId>,
    quit: bool,
    /// Frames until a document that just came to the front is fitted to the phone's width.
    fit_in: u8,
    /// A tool asked for on Home before any document was open: it opens with the next document.
    pending_tool: Option<&'static str>,
    /// The command last tapped in the tool bar, shown selected.
    last_item: Option<&'static str>,
    /// Where a one-finger drag scrolls the page instead of reaching the tool (see `DragScroll` in
    /// lib.rs): the document area, while a tool that would otherwise select or move with that drag
    /// is on. `None` on Home, under a sheet, and for tools that draw with a drag.
    pub scroll_area: Option<egui::Rect>,
}

/// PdfWorld's purple (the logo's space), for the brand, the selected item and the main buttons.
const ACCENT: egui::Color32 = egui::Color32::from_rgb(0x4B, 0x2E, 0xB8);
const SURFACE: egui::Color32 = egui::Color32::WHITE;
const PAGE_BG: egui::Color32 = egui::Color32::from_rgb(0xF3, 0xF2, 0xF7);
const LINE: egui::Color32 = egui::Color32::from_rgb(0xE2, 0xE0, 0xEA);
const INK: egui::Color32 = egui::Color32::from_rgb(0x1E, 0x1B, 0x2B);
const MUTED: egui::Color32 = egui::Color32::from_rgb(0x6B, 0x67, 0x7A);

/// What a tap on the phone UI asks for; carried out after PdfCraft's pass.
enum Act {
    Home,
    Share,
    Sheet(Sheet),
    /// Open a tool group's panel (`select_tool`), or close it when it is the one open.
    Tool(&'static str),
    Run(&'static str),
    Open(String),
    /// A command of the open tool's bar.
    Item(&'static str),
    CloseTool,
}

/// Home's tool tiles: group id, English and Indonesian names.
const HOME_TOOLS: &[(&str, &str, &str)] = &[
    ("edit", "Edit PDF", "Edit PDF"),
    ("comment", "Comment", "Komentar"),
    ("fill_sign", "Fill & Sign", "Isi & TTD"),
    ("organize", "Organize", "Atur halaman"),
    ("combine", "Combine", "Gabungkan"),
    ("compress", "Compress", "Kecilkan"),
    ("protect", "Protect", "Lindungi"),
    ("export", "Export", "Ekspor"),
];

impl PhoneUi {
    pub fn new(phone: Phone, dari_play: bool) -> Self {
        Self { phone, dari_play, sheet: Sheet::None, set_up_for: None, quit: false, fit_in: 0, pending_tool: None, last_item: None, scroll_area: None }
    }

    /// Before PdfCraft's own logic: a document that just came to the front scrolls with one finger
    /// (the Hand tool), as a phone reader does; picking another tool is one tap away in Tools.
    pub fn before_logic(&mut self, app: &mut PdfCraftApp, _ctx: &egui::Context) {
        // ArtCraft's community card is theirs, not PdfWorld's (docs/brand/LICENSE-brand.txt).
        app.community_card_closed = true;
        // The All tools list would take most of a phone's width beside the page; the Tools sheet
        // stands in for it. A tool's own panel (Edit, Comment…) stays open.
        if app.left_open() && app.mode == pdfcraft_ui_egui::Mode::AllTools && app.left == pdfcraft_ui_egui::LeftPanel::AllTools {
            app.set_left_open(false);
        }
        let active = app.active.and_then(|i| app.views.get(i)).map(|v| v.id);
        if active != self.set_up_for {
            self.set_up_for = active;
            if active.is_some() {
                self.fit_in = 12;
            }
            // Fill & Sign keeps Select (its form fields take taps only under it), also when the
            // document was opened from its tile.
            let filling = app.left == pdfcraft_ui_egui::LeftPanel::Tool("fill_sign") && app.left_open();
            if active.is_some() && !filling && app.quick_tool == pdfcraft_ui_egui::QuickTool::Select {
                app.quick_tool = pdfcraft_ui_egui::QuickTool::Hand;
            }
        }
    }

    /// Android's Back: closes a sheet. `true` when it was used.
    pub fn back(&mut self, _app: &mut PdfCraftApp) -> bool {
        if self.sheet != Sheet::None {
            self.sheet = Sheet::None;
            return true;
        }
        false
    }

    /// Draw the bars, PdfCraft between them, and the open sheet. `true` when the user chose Exit.
    ///
    /// Laid out as phone PDF apps are: Home is PdfWorld's own page (tools as tiles, recent files),
    /// with a bottom navigation bar; an open document fills the screen between a top bar (back,
    /// name, find, share, more) and a bottom bar of the everyday tools.
    pub fn show(&mut self, app: &mut PdfCraftApp, ui: &mut egui::Ui, frame: &mut eframe::Frame) -> bool {
        let ctx = ui.ctx().clone();
        let doc = app.active.and_then(|i| app.views.get(i)).map(|v| v.id).and_then(|id| app.session.get(id));
        let title = doc.map(|d| d.name.clone());
        let doc_path = doc.and_then(|d| d.path.clone()).map(PathBuf::from);
        let dirty = doc.is_some_and(|d| d.dirty);
        let has_doc = doc.is_some();
        let home = !has_doc && !app.combine_showing();
        let mut act: Option<Act> = None;
        if has_doc && let Some(id) = self.pending_tool.take() {
            app.select_tool(&ctx, id);
            fields_take_taps(app, id);
        }
        if self.fit_in > 0 {
            self.fit_in -= 1;
            if self.fit_in == 0 && has_doc {
                app.run_command(&ctx, "view.zoom.fit_width");
            }
        }

        // The phone's status bar sits over the top of a full-screen window.
        let top_inset = 26.0;
        egui::Panel::top("pdfworld-atas")
            .resizable(false)
            .exact_size(56.0 + top_inset)
            .frame(
                egui::Frame::NONE
                    .fill(SURFACE)
                    .stroke(egui::Stroke::new(1.0, LINE))
                    .inner_margin(egui::Margin { left: 4, right: 4, top: top_inset as i8, bottom: 0 }),
            )
            .show(ui, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    match &title {
                        Some(name) => {
                            if icon_button(ui, Ikon::Back).clicked() {
                                act = Some(Act::Home);
                            }
                            let icons = if dirty { 4.0 } else { 3.0 };
                            let room = (ui.available_width() - icons * 48.0).max(40.0);
                            let text = if dirty { format!("{name} •") } else { name.clone() };
                            ui.add_sized([room, 48.0], egui::Label::new(egui::RichText::new(text).size(17.0).strong().color(INK)).truncate());
                            if dirty && icon_button(ui, Ikon::Save).clicked() {
                                act = Some(Act::Run("file.save"));
                            }
                            if icon_button(ui, Ikon::Search).clicked() {
                                act = Some(Act::Run("edit.find"));
                            }
                            if icon_button(ui, Ikon::Share).clicked() {
                                act = Some(Act::Share);
                            }
                        }
                        None => {
                            ui.add_space(12.0);
                            let room = (ui.available_width() - 48.0).max(40.0);
                            ui.add_sized(
                                [room, 48.0],
                                egui::Label::new(egui::RichText::new(if home { "PdfWorld" } else { l("Gabungkan file", "Combine files") }).size(21.0).strong().color(ACCENT)),
                            );
                        }
                    }
                    if icon_button(ui, Ikon::More).clicked() {
                        act = Some(Act::Sheet(Sheet::More));
                    }
                });
            });

        egui::Panel::bottom("pdfworld-bawah")
            .resizable(false)
            // The gesture bar sits over the bottom of a full-screen window.
            .exact_size(68.0 + 24.0)
            .frame(egui::Frame::NONE.fill(SURFACE).stroke(egui::Stroke::new(1.0, LINE)).inner_margin(egui::Margin { left: 2, right: 2, top: 4, bottom: 30 }))
            .show(ui, |ui| {
                let items: Vec<(Ikon, &str, Act, bool)> = if has_doc {
                    vec![
                        (Ikon::Pen, l("Edit", "Edit"), Act::Tool("edit"), app.left == pdfcraft_ui_egui::LeftPanel::Tool("edit") && app.left_open()),
                        (Ikon::Comment, l("Komentar", "Comment"), Act::Tool("comment"), app.left == pdfcraft_ui_egui::LeftPanel::Tool("comment") && app.left_open()),
                        (Ikon::Sign, l("Isi & TTD", "Fill & Sign"), Act::Tool("fill_sign"), app.left == pdfcraft_ui_egui::LeftPanel::Tool("fill_sign") && app.left_open()),
                        (Ikon::Pages, l("Halaman", "Pages"), Act::Run("page.organize"), false),
                        (Ikon::Grid, l("Alat", "Tools"), Act::Sheet(Sheet::Tools), self.sheet == Sheet::Tools),
                    ]
                } else {
                    vec![
                        (Ikon::Home, l("Beranda", "Home"), Act::Home, home && self.sheet == Sheet::None),
                        (Ikon::Folder, l("File", "Files"), Act::Run("file.open"), false),
                        (Ikon::Grid, l("Alat", "Tools"), Act::Sheet(Sheet::Tools), self.sheet == Sheet::Tools),
                    ]
                };
                let w = ui.available_width() / items.len() as f32;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    for (ikon, label, a, on) in items {
                        if nav_button(ui, ikon, label, on, w).clicked() {
                            act = Some(a);
                        }
                    }
                });
            });

        // The open tool's commands, as a strip over the bottom bar (phone PDF apps' tool bar).
        let tool = match app.left {
            pdfcraft_ui_egui::LeftPanel::Tool(id) if has_doc && app.left_open() => pdfcraft_engine::catalog::group(id),
            _ => None,
        };
        // The comment tool in hand, whose colour (and line width) the strip's second row sets.
        let styling = match app.quick_tool {
            pdfcraft_ui_egui::QuickTool::Comment(t) if tool.is_some() && t != CommentTool::Eraser => Some((t, app.comment_prefs.style(t))),
            _ => None,
        };
        let mut restyle: Option<(CommentTool, pdfcraft_engine::Style)> = None;
        if let Some(group) = tool {
            egui::Panel::bottom("pdfworld-alat")
                .resizable(false)
                .exact_size(if styling.is_some() { 146.0 } else { 98.0 })
                .frame(egui::Frame::NONE.fill(SURFACE).stroke(egui::Stroke::new(1.0, LINE)).inner_margin(egui::Margin { left: 8, right: 4, top: 4, bottom: 6 }))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(pdfcraft_ui_egui::i18n::t(group.label)).size(15.0).strong().color(INK));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if icon_button_small(ui, Ikon::Close).clicked() {
                                act = Some(Act::CloseTool);
                            }
                        });
                    });
                    egui::ScrollArea::horizontal().auto_shrink([false, true]).scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            for item in group.sections.iter().flat_map(|s| s.items.iter()) {
                                if !matches!(item.availability, pdfcraft_engine::catalog::Availability::Ready) {
                                    continue;
                                }
                                let on = self.last_item == Some(item.command);
                                let text = pdfcraft_ui_egui::i18n::t(item.label).trim_end_matches('…').to_owned();
                                let chip = egui::Button::new(egui::RichText::new(text).size(14.5).color(if on { egui::Color32::WHITE } else { INK }))
                                    .fill(if on { ACCENT } else { PAGE_BG })
                                    .corner_radius(18)
                                    .min_size(egui::vec2(0.0, 40.0));
                                if ui.add(chip).clicked() {
                                    act = Some(Act::Item(item.command));
                                }
                            }
                        });
                    });
                    if let Some((t, style)) = &styling {
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            for c in SWATCHES {
                                let on = style.color.iter().zip(c.iter()).all(|(a, b)| (a - b).abs() < 0.02);
                                if swatch(ui, *c, on).clicked() {
                                    let mut s = style.clone();
                                    s.color = *c;
                                    restyle = Some((*t, s));
                                }
                            }
                            if lined(*t) {
                                ui.add_space(6.0);
                                for w in [1.0, 3.0, 6.0] {
                                    let on = (style.width - w).abs() < 0.01;
                                    if width_button(ui, w, on).clicked() {
                                        let mut s = style.clone();
                                        s.width = w;
                                        restyle = Some((*t, s));
                                    }
                                }
                            }
                        });
                    }
                });
        }
        if let Some((t, s)) = restyle {
            app.comment_prefs.set_style(t, s);
            ctx.request_repaint();
        }

        let mut scroll_area = None;
        egui::CentralPanel::no_frame().show(ui, |ui| {
            if home {
                // PdfCraft still runs its pass (its dialogs and notices float above), unseen;
                // PdfWorld's Home is drawn in its place. Not `invisible()`: that also disables,
                // and craft's dialogs inherit the disabled state, so a dialog opened here (Recover
                // Unsaved Work) showed greyed out and took no taps. Opacity 0 hides only the paint;
                // the catcher below, added after PdfCraft's widgets, keeps taps from reaching them.
                let rect = ui.max_rect();
                ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
                    ui.set_opacity(0.0);
                    eframe::App::ui(app, ui, frame);
                });
                ui.interact(rect, egui::Id::unique("pdfworld-beranda-penahan"), egui::Sense::click_and_drag());
                ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
                    if let Some(a) = self.home_page(app, ui) {
                        act = Some(a);
                    }
                });
            } else {
                use pdfcraft_ui_egui::QuickTool;
                let drags_to_scroll = matches!(app.quick_tool, QuickTool::Select | QuickTool::EditText | QuickTool::AddText | QuickTool::Fill(_));
                if drags_to_scroll && self.sheet == Sheet::None {
                    scroll_area = Some(ui.max_rect());
                }
                eframe::App::ui(app, ui, frame);
            }
        });

        self.scroll_area = scroll_area;
        if act.is_some() {
            // What a tap changed shows at once, not on the next touch.
            ctx.request_repaint();
        }
        match act {
            Some(Act::Share) => self.share(app, &ctx, doc_path, dirty),
            Some(Act::Home) => {
                self.sheet = Sheet::None;
                if has_doc || app.combine_showing() {
                    app.active = None;
                    app.combine_tab.focused = false;
                }
                app.set_left_open(false);
            }
            Some(Act::Sheet(s)) => self.sheet = if self.sheet == s { Sheet::None } else { s },
            Some(Act::Tool(id)) if !has_doc => {
                // Tools work on a document: pick one first, the tool opens on it.
                self.sheet = Sheet::None;
                self.pending_tool = Some(id);
                app.run_command(&ctx, "file.open");
            }
            Some(Act::CloseTool) => {
                app.set_left_open(false);
                self.last_item = None;
                app.quick_tool = pdfcraft_ui_egui::QuickTool::Hand;
            }
            Some(Act::Item(command)) => {
                self.last_item = Some(command);
                app.run_command(&ctx, command);
            }
            Some(Act::Tool(id)) => {
                self.sheet = Sheet::None;
                self.last_item = None;
                let open = app.left == pdfcraft_ui_egui::LeftPanel::Tool(id) && app.left_open();
                if open {
                    app.set_left_open(false);
                    app.quick_tool = pdfcraft_ui_egui::QuickTool::Hand;
                } else {
                    app.select_tool(&ctx, id);
                    fields_take_taps(app, id);
                }
            }
            Some(Act::Run(command)) => {
                self.sheet = Sheet::None;
                app.run_command(&ctx, command);
            }
            Some(Act::Open(path)) => {
                self.sheet = Sheet::None;
                app.open_recent(&path);
            }
            None => {}
        }

        match self.sheet {
            Sheet::None => {}
            Sheet::Tools => self.tools_sheet(app, &ctx),
            Sheet::More => self.more_sheet(app, &ctx, has_doc),
            Sheet::About => self.about_sheet(&ctx),
        }
        self.quit
    }

    /// PdfWorld's Home: the everyday tools as tiles, then the recent files.
    fn home_page(&mut self, app: &PdfCraftApp, ui: &mut egui::Ui) -> Option<Act> {
        let mut act = None;
        ui.painter().rect_filled(ui.max_rect(), 0.0, PAGE_BG);
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            egui::Frame::NONE.inner_margin(egui::Margin::symmetric(14, 12)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                section_title(ui, l("Alat", "Tools"));
                let cols = 4usize;
                let gap = 8.0;
                let tile_w = ((ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32).floor();
                for chunk in HOME_TOOLS.chunks(cols) {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = gap;
                        for (id, en, idn) in chunk {
                            let hue = pdfcraft_engine::catalog::group(id).map_or([120, 90, 200], |g| g.hue);
                            if tool_tile(ui, tile_ikon(id), if crate::bahasa_id() { idn } else { en }, hue, tile_w).clicked() {
                                act = Some(if *id == "combine" { Act::Run("page.combine") } else { Act::Tool(id) });
                            }
                        }
                    });
                    ui.add_space(gap);
                }
                if ui.add(egui::Button::new(egui::RichText::new(l("Lihat semua alat", "See all tools")).size(15.0).color(ACCENT)).frame(false)).clicked() {
                    act = Some(Act::Sheet(Sheet::Tools));
                }
                ui.add_space(14.0);
                section_title(ui, l("Terbaru", "Recent"));
                if app.recent.is_empty() {
                    egui::Frame::NONE.fill(SURFACE).corner_radius(12).inner_margin(egui::Margin::same(18)).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.vertical_centered(|ui| {
                            ui.label(egui::RichText::new(l("Belum ada file yang dibuka.", "No files opened yet.")).size(15.0).color(MUTED));
                            ui.add_space(10.0);
                            let b = egui::Button::new(egui::RichText::new(l("Buka PDF", "Open PDF")).size(16.0).strong().color(egui::Color32::WHITE))
                                .fill(ACCENT)
                                .corner_radius(22)
                                .min_size(egui::vec2(180.0, 44.0));
                            if ui.add(b).clicked() {
                                act = Some(Act::Run("file.open"));
                            }
                        });
                    });
                } else {
                    egui::Frame::NONE.fill(SURFACE).corner_radius(12).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        for r in &app.recent {
                            let note = format!("{} {} · {}", r.pages, l("halaman", if r.pages == 1 { "page" } else { "pages" }), ukuran(r.size));
                            if recent_row(ui, &r.name, &note).clicked() {
                                act = Some(Act::Open(r.path.clone()));
                            }
                        }
                    });
                }
                ui.add_space(14.0);
                ui.label(
                    egui::RichText::new(l(
                        "PdfWorld bekerja tanpa internet. File Anda tidak dikirim ke mana pun.",
                        "PdfWorld works offline. Your files are not sent anywhere.",
                    ))
                    .size(13.0)
                    .color(MUTED),
                );
            });
        });
        act
    }

    fn share(&mut self, app: &mut PdfCraftApp, ctx: &egui::Context, path: Option<PathBuf>, dirty: bool) {
        let Some(path) = path.filter(|p| p.exists()) else {
            app.notify(l("Simpan dokumen ini dulu, lalu bagikan.", "Save this document first, then share it."));
            return;
        };
        if dirty {
            app.notify(l(
                "Ada perubahan yang belum disimpan: yang dibagikan versi terakhir yang disimpan.",
                "There are unsaved changes: the last saved version is shared.",
            ));
        }
        if !saf::share(self.phone.activity, &path) {
            app.notify(l("Tidak bisa membagikan berkas ini.", "This file couldn't be shared."));
        }
        ctx.request_repaint();
    }

    /// Every ready PdfCraft tool, by group, in the interface language.
    fn tools_sheet(&mut self, app: &mut PdfCraftApp, ctx: &egui::Context) {
        let mut chosen = None;
        let close = sheet(ctx, l("Semua alat", "All tools"), |ui| {
            for group in pdfcraft_engine::catalog::TOOL_GROUPS {
                if !matches!(group.availability, pdfcraft_engine::catalog::Availability::Ready) {
                    continue;
                }
                let items: Vec<_> = group
                    .sections
                    .iter()
                    .flat_map(|s| s.items.iter())
                    .filter(|i| matches!(i.availability, pdfcraft_engine::catalog::Availability::Ready))
                    .collect();
                if items.is_empty() {
                    continue;
                }
                egui::CollapsingHeader::new(egui::RichText::new(pdfcraft_ui_egui::i18n::t(group.label)).size(17.0).strong())
                    .id_salt(group.id)
                    .show(ui, |ui| {
                        for item in items {
                            if row(ui, pdfcraft_ui_egui::i18n::t(item.label)).clicked() {
                                chosen = Some(item.command);
                            }
                        }
                    });
            }
        });
        if let Some(command) = chosen {
            self.sheet = Sheet::None;
            app.run_command(ctx, command);
        } else if close {
            self.sheet = Sheet::None;
        }
    }

    fn more_sheet(&mut self, app: &mut PdfCraftApp, ctx: &egui::Context, has_doc: bool) {
        let mut chosen: Option<&'static str> = None;
        let mut language = false;
        let mut about = false;
        let mut quit = false;
        let mut home = false;
        let close = sheet(ctx, l("Lainnya", "More"), |ui| {
            if has_doc {
                if row(ui, l("Ke beranda", "Go to Home")).clicked() {
                    home = true;
                }
                heading(ui, l("Tampilan", "View"));
                for command in [
                    "view.zoom.in",
                    "view.zoom.out",
                    "view.zoom.fit_width",
                    "view.fit_one_page",
                    "view.continuous",
                    "view.layout.single",
                    "view.layout.two_up",
                    "view.rotate.cw",
                    "view.first_page",
                    "view.last_page",
                    "view.focus_page_input",
                    "view.theme",
                ] {
                    if row(ui, &command_label(command)).clicked() {
                        chosen = Some(command);
                    }
                }
                heading(ui, l("Berkas", "File"));
                for command in ["file.save", "edit.undo", "edit.redo", "file.save_as", "file.properties", "file.revert", "file.close"] {
                    if row(ui, &command_label(command)).clicked() {
                        chosen = Some(command);
                    }
                }
            }
            heading(ui, "PdfWorld");
            for command in ["file.open", "page.combine", "app.preferences"] {
                if row(ui, &command_label(command)).clicked() {
                    chosen = Some(command);
                }
            }
            if row(ui, l("Ganti ke English", "Ganti ke Bahasa Indonesia")).clicked() {
                language = true;
            }
            if row(ui, l("Tentang & lisensi", "About & licences")).clicked() {
                about = true;
            }
            if row(ui, l("Keluar", "Exit")).clicked() {
                quit = true;
            }
        });
        if home {
            app.active = None;
            self.sheet = Sheet::None;
        } else if language {
            let to_id = !crate::bahasa_id();
            crate::BAHASA_ID.store(to_id, std::sync::atomic::Ordering::Relaxed);
            app.language = if to_id { "id".to_owned() } else { "en".to_owned() };
            let kept = self.phone.data_dir.join(".bahasa-dipilih");
            if let Err(e) = std::fs::write(&kept, &app.language) {
                log::warn!("pdfworld: cannot write {}: {e}", kept.display());
            }
            self.sheet = Sheet::None;
        } else if about {
            self.sheet = Sheet::About;
        } else if quit {
            self.sheet = Sheet::None;
            self.quit = true;
        } else if let Some(command) = chosen {
            self.sheet = Sheet::None;
            app.run_command(ctx, command);
        } else if close {
            self.sheet = Sheet::None;
        }
    }

    fn about_sheet(&mut self, ctx: &egui::Context) {
        let mut link = None;
        let play = self.dari_play;
        let close = sheet(ctx, l("Tentang PdfWorld", "About PdfWorld"), |ui| {
            ui.label(egui::RichText::new(format!("PdfWorld {} ({})", env!("CARGO_PKG_VERSION"), crate::pembaruan::kode_ini())).size(16.0).strong());
            ui.label(l(
                "PdfWorld oleh Seaghost Creative: versi Android tidak resmi dari PdfCraft, penampil & penyunting PDF sumber terbuka karya ArtCraft Team dan para kontributornya (MIT atau Apache-2.0). PdfWorld bukan produk ArtCraft dan tidak didukung oleh ArtCraft.",
                "PdfWorld by Seaghost Creative: an unofficial Android build of PdfCraft, the open-source PDF viewer and editor by the ArtCraft Team and its contributors (MIT or Apache-2.0). PdfWorld is not an ArtCraft product and is not endorsed by ArtCraft.",
            ));
            ui.add_space(6.0);
            ui.label(l(
                "Yang diubah Seaghost: bilah HP, buka/simpan lewat penyimpanan Android, ikon dan nama. Dokumen tidak pernah dikirim ke mana pun.",
                "Changed by Seaghost: the phone bars, opening and saving through Android storage, the icon and the name. Documents are never sent anywhere.",
            ));
            if !play {
                ui.label(l(
                    "Versi situs memeriksa pembaruan sekali sejam (nomor versi + nomor pemasangan acak, tanpa data pribadi).",
                    "The website build checks for updates once an hour (version number + a random install number, no personal data).",
                ));
            }
            ui.add_space(6.0);
            if row(ui, "aplikasi.seaghostcreative.com/pdfworld").clicked() {
                link = Some("https://aplikasi.seaghostcreative.com/pdfworld/");
            }
            if row(ui, "github.com/storytold/pdfcraft").clicked() {
                link = Some("https://github.com/storytold/pdfcraft");
            }
            for (name, text) in [
                ("NOTICE", include_str!("../../../NOTICE")),
                ("LICENSE-MIT", include_str!("../../../LICENSE-MIT")),
                ("LICENSE-APACHE", include_str!("../../../LICENSE-APACHE")),
            ] {
                egui::CollapsingHeader::new(name).id_salt(name).show(ui, |ui| {
                    ui.label(egui::RichText::new(text).size(11.0).monospace());
                });
            }
        });
        if let Some(url) = link {
            saf::open_url(self.phone.activity, url);
        }
        if close {
            self.sheet = Sheet::None;
        }
    }
}

/// A command's label from PdfCraft's catalogue, translated, without a trailing ellipsis.
/// PdfCraft lets a form's fields take taps under the Select tool only; the phone reads with the
/// Hand tool (one finger scrolls). Fill & Sign is where forms are filled, so it switches to Select.
fn fields_take_taps(app: &mut PdfCraftApp, tool: &str) {
    if tool == "fill_sign" && app.quick_tool == pdfcraft_ui_egui::QuickTool::Hand {
        app.quick_tool = pdfcraft_ui_egui::QuickTool::Select;
    }
}

fn command_label(id: &str) -> String {
    let label = pdfcraft_engine::commands::command(id).map_or(id, |c| c.label);
    pdfcraft_ui_egui::i18n::t(label).trim_end_matches('…').to_owned()
}

/// The phone UI's line icons, drawn with the painter (no icon font or SVG loader is needed).
#[derive(Clone, Copy)]
enum Ikon {
    Back,
    Search,
    Share,
    More,
    Save,
    Home,
    Folder,
    Grid,
    Pen,
    Comment,
    Sign,
    Pages,
    Combine,
    Compress,
    Shield,
    Export,
    Close,
}

fn tile_ikon(id: &str) -> Ikon {
    match id {
        "edit" => Ikon::Pen,
        "comment" => Ikon::Comment,
        "fill_sign" => Ikon::Sign,
        "organize" => Ikon::Pages,
        "combine" => Ikon::Combine,
        "compress" => Ikon::Compress,
        "protect" => Ikon::Shield,
        _ => Ikon::Export,
    }
}

/// Draw `ikon` in the square `r` (lines `w` wide, in `c`).
fn paint_ikon(p: &egui::Painter, r: egui::Rect, ikon: Ikon, c: egui::Color32) {
    use egui::{Pos2, Shape, Stroke, pos2, vec2};
    let s = Stroke::new((r.width() / 12.0).max(1.6), c);
    let at = |x: f32, y: f32| -> Pos2 { pos2(r.min.x + x * r.width(), r.min.y + y * r.height()) };
    let line = |pts: &[(f32, f32)]| Shape::line(pts.iter().map(|(x, y)| at(*x, *y)).collect(), s);
    let page = |x0: f32, y0: f32, x1: f32, y1: f32| {
        let f = 0.22 * (x1 - x0).min(y1 - y0) / 0.6;
        line(&[(x1 - f, y0), (x0, y0), (x0, y1), (x1, y1), (x1, y0 + f), (x1 - f, y0), (x1 - f, y0 + f), (x1, y0 + f)])
    };
    let mut out: Vec<Shape> = Vec::new();
    match ikon {
        Ikon::Back => out.push(line(&[(0.55, 0.22), (0.27, 0.5), (0.55, 0.78)])),
        Ikon::Search => {
            out.push(Shape::circle_stroke(at(0.43, 0.43), r.width() * 0.22, s));
            out.push(line(&[(0.6, 0.6), (0.8, 0.8)]));
        }
        Ikon::Share => {
            out.push(line(&[(0.5, 0.62), (0.5, 0.16)]));
            out.push(line(&[(0.33, 0.32), (0.5, 0.15), (0.67, 0.32)]));
            out.push(line(&[(0.3, 0.45), (0.22, 0.45), (0.22, 0.84), (0.78, 0.84), (0.78, 0.45), (0.7, 0.45)]));
        }
        Ikon::More => {
            for y in [0.25, 0.5, 0.75] {
                out.push(Shape::circle_filled(at(0.5, y), r.width() * 0.065, c));
            }
        }
        Ikon::Save => {
            out.push(line(&[(0.2, 0.2), (0.68, 0.2), (0.8, 0.32), (0.8, 0.8), (0.2, 0.8), (0.2, 0.2)]));
            out.push(line(&[(0.34, 0.8), (0.34, 0.58), (0.66, 0.58), (0.66, 0.8)]));
            out.push(line(&[(0.34, 0.2), (0.34, 0.36), (0.6, 0.36), (0.6, 0.2)]));
        }
        Ikon::Home => {
            out.push(line(&[(0.16, 0.48), (0.5, 0.18), (0.84, 0.48)]));
            out.push(line(&[(0.26, 0.4), (0.26, 0.82), (0.74, 0.82), (0.74, 0.4)]));
            out.push(line(&[(0.43, 0.82), (0.43, 0.6), (0.57, 0.6), (0.57, 0.82)]));
        }
        Ikon::Folder => out.push(line(&[(0.14, 0.26), (0.4, 0.26), (0.48, 0.36), (0.86, 0.36), (0.86, 0.78), (0.14, 0.78), (0.14, 0.26)])),
        Ikon::Grid => {
            for (x, y) in [(0.18, 0.18), (0.56, 0.18), (0.18, 0.56), (0.56, 0.56)] {
                out.push(Shape::rect_stroke(
                    egui::Rect::from_min_size(at(x, y), vec2(r.width() * 0.26, r.height() * 0.26)),
                    2.0,
                    s,
                    egui::StrokeKind::Middle,
                ));
            }
        }
        Ikon::Pen => {
            out.push(line(&[(0.2, 0.8), (0.24, 0.62), (0.66, 0.2), (0.8, 0.34), (0.38, 0.76), (0.2, 0.8)]));
            out.push(line(&[(0.56, 0.3), (0.7, 0.44)]));
        }
        Ikon::Comment => {
            out.push(line(&[(0.16, 0.2), (0.84, 0.2), (0.84, 0.66), (0.42, 0.66), (0.24, 0.82), (0.26, 0.66), (0.16, 0.66), (0.16, 0.2)]));
            out.push(line(&[(0.3, 0.36), (0.7, 0.36)]));
            out.push(line(&[(0.3, 0.5), (0.58, 0.5)]));
        }
        Ikon::Sign => {
            out.push(line(&[(0.14, 0.62), (0.26, 0.42), (0.34, 0.6), (0.44, 0.36), (0.52, 0.62), (0.6, 0.5), (0.68, 0.58)]));
            out.push(line(&[(0.14, 0.8), (0.86, 0.8)]));
        }
        Ikon::Pages => {
            for (x, y) in [(0.16, 0.16), (0.54, 0.16), (0.16, 0.54), (0.54, 0.54)] {
                out.push(page(x, y, x + 0.3, y + 0.3));
            }
        }
        Ikon::Combine => {
            out.push(page(0.14, 0.14, 0.56, 0.68));
            out.push(page(0.44, 0.32, 0.86, 0.86));
        }
        Ikon::Compress => {
            out.push(page(0.2, 0.12, 0.8, 0.88));
            out.push(line(&[(0.5, 0.34), (0.5, 0.7)]));
            out.push(line(&[(0.36, 0.56), (0.5, 0.7), (0.64, 0.56)]));
        }
        Ikon::Shield => {
            out.push(line(&[(0.5, 0.12), (0.82, 0.24), (0.78, 0.56), (0.5, 0.88), (0.22, 0.56), (0.18, 0.24), (0.5, 0.12)]));
            out.push(line(&[(0.36, 0.5), (0.46, 0.6), (0.66, 0.4)]));
        }
        Ikon::Close => {
            out.push(line(&[(0.26, 0.26), (0.74, 0.74)]));
            out.push(line(&[(0.74, 0.26), (0.26, 0.74)]));
        }
        Ikon::Export => {
            out.push(page(0.16, 0.12, 0.68, 0.88));
            out.push(line(&[(0.44, 0.5), (0.88, 0.5)]));
            out.push(line(&[(0.76, 0.38), (0.88, 0.5), (0.76, 0.62)]));
        }
    }
    p.extend(out);
}

/// A 48-point square icon button for the top bar.
fn icon_button(ui: &mut egui::Ui, ikon: Ikon) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(48.0, 48.0), egui::Sense::click());
    if response.is_pointer_button_down_on() {
        ui.painter().circle_filled(rect.center(), 20.0, LINE);
    }
    paint_ikon(ui.painter(), egui::Rect::from_center_size(rect.center(), egui::vec2(24.0, 24.0)), ikon, INK);
    response
}

/// The colours a comment tool offers on the phone: yellow, red, orange, green, blue, purple, black.
const SWATCHES: &[[f64; 3]] = &[
    [1.0, 0.85, 0.0],
    [0.89, 0.15, 0.15],
    [1.0, 0.55, 0.0],
    [0.13, 0.66, 0.3],
    [0.13, 0.45, 0.9],
    [0.55, 0.3, 0.85],
    [0.0, 0.0, 0.0],
];

/// Whether `t` draws a line whose width can be chosen.
fn lined(t: CommentTool) -> bool {
    matches!(
        t,
        CommentTool::Ink
            | CommentTool::FreehandHighlight
            | CommentTool::Line
            | CommentTool::Arrow
            | CommentTool::Rectangle
            | CommentTool::Oval
            | CommentTool::Polygon
            | CommentTool::PolyLine
            | CommentTool::Cloud
    )
}

/// A round colour swatch, ringed when `on`.
fn swatch(ui: &mut egui::Ui, c: [f64; 3], on: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(34.0, 34.0), egui::Sense::click());
    let col = egui::Color32::from_rgb((c[0] * 255.0) as u8, (c[1] * 255.0) as u8, (c[2] * 255.0) as u8);
    if on {
        ui.painter().circle_stroke(rect.center(), 16.0, egui::Stroke::new(2.5, ACCENT));
    }
    ui.painter().circle_filled(rect.center(), 12.0, col);
    response
}

/// A line-width choice: a short line `w` thick (scaled), ringed when `on`.
fn width_button(ui: &mut egui::Ui, w: f64, on: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(34.0, 34.0), egui::Sense::click());
    if on {
        ui.painter().rect_stroke(rect.shrink(1.0), 8.0, egui::Stroke::new(2.0, ACCENT), egui::StrokeKind::Inside);
    }
    let y = rect.center().y;
    ui.painter().line_segment([egui::pos2(rect.min.x + 8.0, y), egui::pos2(rect.max.x - 8.0, y)], egui::Stroke::new((w as f32 * 0.9).max(1.2), INK));
    response
}

/// A 36-point icon button (the tool bar's close).
fn icon_button_small(ui: &mut egui::Ui, ikon: Ikon) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(36.0, 36.0), egui::Sense::click());
    paint_ikon(ui.painter(), egui::Rect::from_center_size(rect.center(), egui::vec2(18.0, 18.0)), ikon, MUTED);
    response
}

/// A bottom-bar item: an icon over its label, purple when `on`.
fn nav_button(ui: &mut egui::Ui, ikon: Ikon, label: &str, on: bool, w: f32) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(w, 56.0), egui::Sense::click());
    let c = if on { ACCENT } else { MUTED };
    if on {
        ui.painter().rect_filled(egui::Rect::from_center_size(egui::pos2(rect.center().x, rect.min.y + 16.0), egui::vec2(56.0, 30.0)), 15.0, egui::Color32::from_rgb(0xEA, 0xE4, 0xFB));
    }
    paint_ikon(ui.painter(), egui::Rect::from_center_size(egui::pos2(rect.center().x, rect.min.y + 16.0), egui::vec2(22.0, 22.0)), ikon, c);
    ui.painter().text(egui::pos2(rect.center().x, rect.min.y + 44.0), egui::Align2::CENTER_CENTER, label, egui::FontId::proportional(12.5), c);
    response
}

/// A Home tool tile: a tinted rounded square with the icon, the name under it.
fn tool_tile(ui: &mut egui::Ui, ikon: Ikon, label: &str, hue: [u8; 3], w: f32) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(w, 92.0), egui::Sense::click());
    let base = egui::Color32::from_rgb(hue[0], hue[1], hue[2]);
    let p = ui.painter();
    p.rect_filled(rect, 12.0, if response.is_pointer_button_down_on() { LINE } else { SURFACE });
    let chip = egui::Rect::from_center_size(egui::pos2(rect.center().x, rect.min.y + 32.0), egui::vec2(42.0, 42.0));
    p.rect_filled(chip, 12.0, base.gamma_multiply(0.16));
    paint_ikon(p, chip.shrink(9.0), ikon, base);
    let galley = p.layout(label.to_owned(), egui::FontId::proportional(12.5), INK, w - 6.0);
    p.galley(egui::pos2(rect.center().x - galley.size().x / 2.0, rect.min.y + 60.0), galley, INK);
    response
}

fn section_title(ui: &mut egui::Ui, text: &str) {
    ui.label(egui::RichText::new(text).size(17.0).strong().color(INK));
    ui.add_space(6.0);
}

/// A recent file: a page icon, the name and a note under it.
fn recent_row(ui: &mut egui::Ui, name: &str, note: &str) -> egui::Response {
    let w = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(egui::vec2(w, 62.0), egui::Sense::click());
    let p = ui.painter();
    if response.is_pointer_button_down_on() {
        p.rect_filled(rect, 12.0, PAGE_BG);
    }
    let chip = egui::Rect::from_min_size(egui::pos2(rect.min.x + 12.0, rect.center().y - 19.0), egui::vec2(38.0, 38.0));
    p.rect_filled(chip, 8.0, egui::Color32::from_rgb(0xFD, 0xE8, 0xE6));
    p.text(chip.center(), egui::Align2::CENTER_CENTER, "PDF", egui::FontId::proportional(11.0), egui::Color32::from_rgb(0xC6, 0x28, 0x28));
    let x = chip.max.x + 12.0;
    let room = rect.max.x - x - 10.0;
    let mut job = egui::text::LayoutJob::simple_singleline(name.to_owned(), egui::FontId::proportional(15.5), INK);
    job.wrap = egui::text::TextWrapping::truncate_at_width(room);
    let g = p.layout_job(job);
    p.galley(egui::pos2(x, rect.min.y + 11.0), g, INK);
    p.text(egui::pos2(x, rect.min.y + 44.0), egui::Align2::LEFT_CENTER, note, egui::FontId::proportional(12.5), MUTED);
    response
}

/// A file size for people: "840 KB", "2,3 MB".
fn ukuran(bytes: usize) -> String {
    let b = bytes as f64;
    let s = if b < 1024.0 * 1024.0 { format!("{:.0} KB", (b / 1024.0).max(1.0)) } else { format!("{:.1} MB", b / 1024.0 / 1024.0) };
    if crate::bahasa_id() { s.replace('.', ",") } else { s }
}

fn heading(ui: &mut egui::Ui, text: &str) {
    ui.add_space(8.0);
    ui.label(egui::RichText::new(text).size(13.0).strong().color(egui::Color32::from_gray(150)));
}

/// A full-width row, finger-high.
fn row(ui: &mut egui::Ui, text: &str) -> egui::Response {
    let w = ui.available_width();
    ui.add(egui::Button::new(egui::RichText::new(text).size(16.0)).min_size(egui::vec2(w, 46.0)).frame(false))
}

/// A sheet over the lower part of the screen, with a dimmed backdrop (tap = close) and a close
/// button. `true` when it should close.
fn sheet(ctx: &egui::Context, title: &str, body: impl FnOnce(&mut egui::Ui)) -> bool {
    let screen = ctx.content_rect();
    let mut close = false;
    egui::Area::new(egui::Id::unique("pdfworld-redup"))
        .order(egui::Order::Foreground)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let (rect, response) = ui.allocate_exact_size(screen.size(), egui::Sense::click());
            ui.painter().rect_filled(rect, 0.0, egui::Color32::from_black_alpha(140));
            if response.clicked() {
                close = true;
            }
        });
    let height = (screen.height() * 0.72).max(240.0);
    egui::Area::new(egui::Id::unique("pdfworld-lembar"))
        .order(egui::Order::Foreground)
        .fixed_pos(egui::pos2(screen.min.x, screen.max.y - height))
        .show(ctx, |ui| {
            let fill = ctx.global_style().visuals.panel_fill;
            egui::Frame::NONE.fill(fill).corner_radius(egui::CornerRadius { nw: 16, ne: 16, sw: 0, se: 0 }).inner_margin(egui::Margin::same(14)).show(ui, |ui| {
                ui.set_width(screen.width() - 28.0);
                ui.set_height(height - 28.0);
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(title).size(19.0).strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(egui::Button::new(egui::RichText::new(l("Tutup", "Close")).size(15.0)).min_size(egui::vec2(72.0, 40.0))).clicked() {
                            close = true;
                        }
                    });
                });
                ui.separator();
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    body(ui);
                    ui.add_space(24.0);
                });
            });
        });
    close
}
