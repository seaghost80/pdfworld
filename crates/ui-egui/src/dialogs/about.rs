//! Help ▸ About: the framework's hosted About dialog over the app's info and the baked credits.

use craft::behavior::IconId;
use craft::ui::patterns::form_dialogs::{AboutImage, AboutInfo, AboutLink, AboutTab, HostedAbout};

use crate::PdfCraftApp;

/// The PdfWorld mark (the ArtCraft marks are removed from this modified version, per upstream docs/brand/LICENSE-brand.txt).
const MARK: &[u8] = include_bytes!("../../../../assets/pdfworld/pdfworld-mark.svg");
/// Light-theme logo: the PdfWorld mark.
const LOGO: &[u8] = include_bytes!("../../../../assets/pdfworld/pdfworld-mark.svg");
/// Dark-theme logo: the PdfWorld mark.
const LOGO_WHITE: &[u8] = include_bytes!("../../../../assets/pdfworld/pdfworld-mark.svg");

/// PdfWorld's version name, shared by the phone and desktop builds.
pub(crate) const PDFWORLD_VERSION: &str = include_str!("../../../../apps/pdfworld-android/versi-nama.txt").trim_ascii();

/// What the About tab shows: PdfCraft's name, blurb and version, the ArtCraft brand, and the community links.
fn info() -> AboutInfo {
    let info = AboutInfo::new(
        "PdfWorld",
        tl!("PdfWorld by Seaghost Creative: an open-source PDF application based on PdfCraft by the ArtCraft team (not affiliated). MIT OR Apache-2.0."),
        format!("{} (PdfCraft {})", PDFWORLD_VERSION, pdfcraft_engine::build_info::version()),
    )
    .mark(AboutImage::svg("PdfWorld", MARK))
    .part_of(AboutImage::svg("PdfWorld", LOGO).dark(LOGO_WHITE))
    .built_with("Rendering: hayro (bootstrap) · UI: egui · Icons: Lucide (ISC) · Fonts: Inter, JetBrains Mono, Dancing Script (OFL)");
    info.links(pdfcraft_engine::links::LINKS.iter().map(|l| {
        let label = tl!(l.label);
        AboutLink::new(label.to_string(), l.url).icon(IconId::new(l.icon))
    }))
}

impl PdfCraftApp {
    /// Opens the About window on `tab` (Help ▸ About, `help.about`).
    pub(crate) fn open_about(&mut self, tab: AboutTab) {
        crate::dialogs::host::open(self, HostedAbout::new(info(), crate::credits_data::credits()).tab(tab));
    }

    /// Opens the link the user activated in the About window, the way the `help.*` link commands do.
    pub(crate) fn about_pass(&mut self, _ctx: &egui::Context) {
        let Some(url) = self.dialogs.get_mut::<HostedAbout>().and_then(HostedAbout::take_link) else {
            return;
        };
        self.open_url(&url);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn about_community_links_keep_their_icons_and_destinations() {
        let info = super::info();
        assert_eq!(info.links.len(), pdfcraft_engine::links::LINKS.len());
        for (shown, expected) in info.links.iter().zip(pdfcraft_engine::links::LINKS) {
            assert_eq!(shown.url, expected.url);
            assert_eq!(shown.icon, Some(craft::behavior::IconId::new(expected.icon)));
        }
    }
}
