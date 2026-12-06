//! Cached identity images for the editor. Upstream ArtCraft wordmarks are optional first-party
//! trademarks (see `docs/brand/` and the attribution rules in AGENTS.md); embedding hosts supply their own icon.

use std::borrow::Cow;

#[cfg(feature = "upstream-branding")]
const LOGO_LIGHT_INK: &[u8] = include_bytes!("../../../docs/brand/artcraft-logo-white.png");
#[cfg(feature = "upstream-branding")]
const LOGO_DARK_INK: &[u8] = include_bytes!("../../../docs/brand/artcraft-logo.png");

/// Identity supplied by an embedding application. Contributor credits remain available.
#[derive(Clone, Copy, Debug)]
pub struct Branding {
    pub name: &'static str,
    pub icon_png: &'static [u8],
    pub attribution: &'static str,
}

pub(crate) fn name(branding: Option<&Branding>) -> &'static str {
    branding.map_or_else(crate::os_window::name, |brand| brand.name)
}

/// Change identity in a translated application-owned label before inserting user text.
pub(crate) fn text<'a>(branding: Option<&Branding>, text: &'a str) -> Cow<'a, str> {
    match branding {
        Some(branding) => Cow::Owned(text.replace("FilmCraft", branding.name)),
        None => Cow::Borrowed(text),
    }
}

fn image_bytes(dark: bool, branding: Option<&Branding>) -> Option<&'static [u8]> {
    if let Some(branding) = branding {
        return Some(branding.icon_png);
    }
    #[cfg(feature = "upstream-branding")]
    {
        Some(if dark { LOGO_LIGHT_INK } else { LOGO_DARK_INK })
    }
    #[cfg(not(feature = "upstream-branding"))]
    {
        let _ = dark;
        None
    }
}

/// The wordmark for a dark (`dark = true`) or light UI: light ink on dark themes. Its aspect
/// ratio is width / height of the returned texture.
pub fn wordmark(ctx: &egui::Context, dark: bool, branding: Option<&Branding>) -> Option<egui::TextureHandle> {
    let bytes = image_bytes(dark, branding)?;
    let id = egui::Id::unique(("filmcraft-brand-mark", bytes.as_ptr(), bytes.len()));
    if let Some(t) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)) {
        return Some(t);
    }
    let img = image::load_from_memory_with_format(bytes, image::ImageFormat::Png).ok()?;
    // Large enough to stay sharp at 2x for the sizes we draw (≤ 320 pt wide).
    let img = if branding.is_some() && img.width() <= 1024 && img.height() <= 1024 {
        img.to_rgba8()
    } else {
        img.resize(1024, 1024, image::imageops::FilterType::Lanczos3).to_rgba8()
    };
    let color = egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw());
    let tex = ctx.load_texture("filmcraft-brand-mark", color, egui::TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, tex.clone()));
    Some(tex)
}

/// Draw the wordmark `height` points tall with its left edge at `left_center` (vertically centred).
/// Returns the drawn rect.
pub fn paint_wordmark(ui: &egui::Ui, left_center: egui::Pos2, height: f32, dark: bool, branding: Option<&Branding>) -> Option<egui::Rect> {
    let tex = wordmark(ui.ctx(), dark, branding)?;
    let [w, h] = tex.size();
    let width = height * w as f32 / h.max(1) as f32;
    let r = egui::Rect::from_min_size(egui::pos2(left_center.x, left_center.y - height / 2.0), egui::vec2(width, height));
    ui.painter().image(tex.id(), r, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), egui::Color32::WHITE);
    Some(r)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_identity_uses_its_own_icon_and_cache() {
        let brand = Branding {
            name: "Embedded Editor",
            icon_png: include_bytes!("../../../assets/app-icon/hicolor/128x128/apps/ai.storyteller.filmcraft.png"),
            attribution: "Based on FilmCraft",
        };
        assert_eq!(name(None), "FilmCraft");
        assert_eq!(name(Some(&brand)), "Embedded Editor");
        assert_eq!(text(None, "À propos de FilmCraft"), "À propos de FilmCraft");
        assert_eq!(text(Some(&brand), "À propos de FilmCraft"), "À propos de Embedded Editor");
        let template = text(Some(&brand), "FilmCraft was closed while “{name}” had unsaved changes.");
        assert_eq!(
            crate::i18n::fmt(&template, &[("name", "FilmCraft tutorial")]),
            "Embedded Editor was closed while “FilmCraft tutorial” had unsaved changes."
        );
        let mut app = crate::FilmcraftApp::new(filmcraft_engine::Session::default());
        app.hooks.branding = Some(brand);
        let menu = crate::menus::menu_items(&app);
        assert!(menu.iter().any(|item| item.id == "app.about" && item.label == "About Embedded Editor"));
        let context = egui::Context::default();
        let host = wordmark(&context, false, Some(&brand)).expect("host icon");
        assert_eq!(host.size(), [128, 128]);
        assert_eq!(host.id(), wordmark(&context, true, Some(&brand)).expect("same host icon").id());
        #[cfg(feature = "upstream-branding")]
        assert_ne!(host.id(), wordmark(&context, false, None).expect("upstream icon").id());
        #[cfg(not(feature = "upstream-branding"))]
        assert!(wordmark(&context, false, None).is_none());
    }
}
