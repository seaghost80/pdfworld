//! PdfWorld: the ArtCraft marks are removed from this modified version (upstream docs/brand/LICENSE-brand.txt);
//! the PdfWorld mark is shown instead. Originally: the ArtCraft mark and wordmarks, drawn from the SVGs in `docs/brand/` (AGENTS.md §1.2: the
//! logos are used unmodified). The pictures come from the framework's SVG source, which bounds the decode and draws
//! nothing for bytes it cannot read.

use craft::ui::contract::Show as _;
use craft::ui::display::{Picture, PictureSize};

const MARK: &[u8] = include_bytes!("../../../assets/pdfworld/pdfworld-mark.svg");

/// The square ArtCraft mark at `size`.
pub(crate) fn mark(ui: &mut egui::Ui, size: PictureSize) {
    let _ = Picture::svg("PdfWorld".to_string(), MARK).extent(size).show(ui);
}
