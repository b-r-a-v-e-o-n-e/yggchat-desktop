use eframe::egui::{self, vec2, Button, Color32, Context, CornerRadius, FontData, FontDefinitions, FontFamily, Frame, Id, Modal, Role, RichText, Sense, Stroke, Theme, WidgetInfo};
use std::sync::Arc;

#[derive(Clone, Copy)]
pub struct Palette {
    pub toolbar: Color32,
    pub list_bg: Color32,
    pub divider: Color32,
    pub canvas: Color32,
    pub bubble_out: Color32,
    pub bubble_in: Color32,
    pub field: Color32,
    pub accent: Color32,
    pub text: Color32,
    pub text_dim: Color32,
    /// Destructive confirms (delete, clear history, remove contact).
    pub danger: Color32,
    /// File bubble icon box (Android file_icon_background: semi_gray / light_gray).
    pub file_icon: Color32,
    /// The selected chat-list row.
    pub selected: Color32,
}

const fn rgb(c: u32) -> Color32 {
    Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

pub fn palette(dark: bool) -> Palette {
    let pick = |d: u32, l: u32| rgb(if dark { d } else { l });
    Palette {
        toolbar: pick(0x17212B, 0x397CA8),
        list_bg: pick(0x17212B, 0xFFFFFF),
        divider: pick(0x243342, 0xE3E9EE),
        canvas: pick(0x0E1621, 0xE3EDF5),
        bubble_out: pick(0x2B5278, 0xD8EEFF),
        bubble_in: pick(0x182533, 0xFFFFFF),
        field: pick(0x202B36, 0xF0F4F8),
        accent: rgb(0x64B5F6),
        text: pick(0xFFFFFF, 0x101828),
        text_dim: pick(0x9BAEBD, 0x5E7184),
        danger: rgb(0xE5484D),
        file_icon: pick(0x314864, 0xE2ECF8),
        selected: pick(0x2B4862, 0xDCEFFF),
    }
}

/// Dialog shell shared by the add-contact, profile and requests modals: 16 px inner margin.
pub fn dialog(ctx: &Context, id: Id) -> Modal {
    Modal::new(id).frame(Frame::popup(&ctx.global_style()).inner_margin(16))
}

/// Dialog title (toolbar title size) with an 8 px gap below.
pub fn dialog_title(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).size(16.).family(FontFamily::Name("bold".into())));
    ui.add_space(8.);
}

/// Muted caption above a dialog field; the response is for `labelled_by`.
pub fn field_label(ui: &mut egui::Ui, p: &Palette, text: &str) -> egui::Response {
    ui.label(RichText::new(text).size(12.).color(p.text_dim))
}

/// A 22 px ✕ (dim strokes) named `label` for assistive tech, as in the info panel's header.
pub fn close_button(ui: &mut egui::Ui, p: &Palette, label: &str) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(22., 22.), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
    let s = Stroke::new(1.5, p.text_dim);
    let c = r.center();
    ui.painter().line_segment([c + vec2(-5., -5.), c + vec2(5., 5.)], s);
    ui.painter().line_segment([c + vec2(-5., 5.), c + vec2(5., -5.)], s);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A clickable row (a `Sense::click()` scope) with the chat list's hover fill under its content.
pub fn click_row<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> egui::InnerResponse<R> {
    let bg = ui.painter().add(egui::Shape::Noop);
    let r = ui.scope_builder(egui::UiBuilder::new().sense(egui::Sense::click()), add);
    if r.response.hovered() {
        ui.painter().set(bg, egui::epaint::RectShape::filled(r.response.rect, 0., palette(ui.visuals().dark_mode).divider));
    }
    r
}

/// Filled with the theme accent, like the welcome «Начать».
pub fn primary_button(p: &Palette, text: &str) -> Button<'static> {
    Button::new(RichText::new(text.to_owned()).color(Color32::from_rgb(15, 33, 48))).fill(p.accent)
}

/// `primary_button` for destructive confirms: red fill, white text. Dismiss buttons stay plain `Button`s.
pub fn danger_button(p: &Palette, text: &str) -> Button<'static> {
    Button::new(RichText::new(text.to_owned()).color(Color32::WHITE)).fill(p.danger)
}

/// Full-width menu row with a real SVG icon and accessible label.
pub fn menu_row(ui: &mut egui::Ui, p: &Palette, icon: egui::ImageSource<'static>, text: &str, danger: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width().max(1.), 38.), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), text));
    if resp.hovered() { ui.painter().rect_filled(rect, 7, p.field); }
    let c = if danger { p.danger } else { p.text };
    egui::Image::new(icon).tint(c).paint_at(ui, egui::Rect::from_center_size(rect.left_center() + vec2(20., 0.), vec2(21., 21.)));
    ui.painter().text(rect.left_center() + vec2(43., 0.), egui::Align2::LEFT_CENTER, text, egui::FontId::proportional(14.), c);
    let clicked = resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked();
    clicked
}

fn extra_locale_fonts() -> Vec<(String, std::path::PathBuf, u32)> {
    let mut fonts = Vec::new();
    #[cfg(target_os = "linux")]
    for language in ["zh-cn", "ar", "vi"] {
        // fc-match is local, receives only constant arguments, and emits the font face index.
        let Ok(out) = std::process::Command::new("fc-match").args(["-f", "%{file}\n%{index}\n", &format!("sans:lang={language}")]).output() else { continue };
        if !out.status.success() { continue; }
        let output = String::from_utf8_lossy(&out.stdout);
        let mut lines = output.lines();
        let Some(file) = lines.next() else { continue };
        let index = lines.next().and_then(|v| v.parse::<u32>().ok()).unwrap_or(0);
        let path = std::path::PathBuf::from(file);
        if path.is_file() && !fonts.iter().any(|(_, p, i)| p == &path && *i == index) {
            fonts.push((format!("locale-{language}"), path, index));
        }
    }
    #[cfg(target_os = "windows")]
    if let Some(windows) = std::env::var_os("WINDIR") {
        let root = std::path::PathBuf::from(windows).join("Fonts");
        for (name, file) in [("locale-zh", "msyh.ttc"), ("locale-ar", "arial.ttf"), ("locale-vi", "segoeui.ttf")] {
            let path = root.join(file);
            if path.is_file() { fonts.push((name.into(), path, 0)); }
        }
    }
    fonts
}

pub fn install(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    let mut add = |name: &str, bytes: &'static [u8]| {
        fonts.font_data.insert(name.into(), Arc::new(FontData::from_static(bytes)));
    };
    add("noto-sans", include_bytes!("../../assets/fonts/NotoSans-Regular.ttf"));
    add("noto-sans-bold", include_bytes!("../../assets/fonts/NotoSans-Bold.ttf"));
    // Noto Sans Mono (OFL), google/fonts ofl/notosansmono/NotoSansMono[wdth,wght].ttf (variable, default = Regular)
    add("noto-mono", include_bytes!("../../assets/fonts/NotoSansMono.ttf"));
    // Pinned: googlefonts/noto-emoji@1ffdd21391dd1f25c081fa93a9dea0c7c029442b 2D/fonts/Noto-COLRv1.ttf (OFL, see OFL.txt)
    add("noto-emoji", include_bytes!("../../assets/fonts/Noto-COLRv1.ttf"));
    let fam = &mut fonts.families;
    fam.insert(FontFamily::Proportional, vec!["noto-sans".into(), "noto-emoji".into()]);
    fam.insert(FontFamily::Monospace, vec!["noto-mono".into(), "noto-emoji".into()]);
    fam.insert(FontFamily::Name("bold".into()), vec!["noto-sans-bold".into(), "noto-emoji".into()]);
    // System fonts supply CJK and Arabic glyphs where bundled Noto Sans lacks them.
    // Never download fonts or embed system font files in release artifacts.
    static LOCALE_FONTS: std::sync::OnceLock<Vec<(String, Arc<FontData>)>> = std::sync::OnceLock::new();
    let fallback = LOCALE_FONTS.get_or_init(|| {
        extra_locale_fonts().into_iter().filter_map(|(name, path, index)| {
            if std::fs::metadata(&path).ok()?.len() > 64 * 1024 * 1024 { return None; }
            let mut font = FontData::from_owned(std::fs::read(path).ok()?);
            font.index = index;
            Some((name, Arc::new(font)))
        }).collect()
    });
    for (name, font) in fallback {
        fonts.font_data.insert(name.clone(), font.clone());
        for family in fonts.families.values_mut() { family.push(name.clone()); }
    }
    ctx.set_fonts(fonts);
    // The SVG icons in assets/icons.
    egui_extras::install_image_loaders(ctx);

    for (theme, dark) in [(Theme::Dark, true), (Theme::Light, false)] {
        let p = palette(dark);
        let mut style = (*ctx.style_of(theme)).clone();
        let v = &mut style.visuals;
        v.panel_fill = p.list_bg;
        v.window_fill = p.list_bg;
        v.selection.bg_fill = p.accent;
        v.extreme_bg_color = p.field;
        v.widgets.inactive.bg_fill = p.field;
        v.widgets.hovered.bg_fill = p.selected;
        v.widgets.active.bg_fill = p.selected;
        v.widgets.open.bg_fill = p.field;
        let r = CornerRadius::same(10);
        v.window_corner_radius = r;
        v.menu_corner_radius = r;
        for w in [
            &mut v.widgets.noninteractive,
            &mut v.widgets.inactive,
            &mut v.widgets.hovered,
            &mut v.widgets.active,
            &mut v.widgets.open,
        ] {
            w.corner_radius = r;
        }
        ctx.set_style_of(theme, style);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::Color32;
    #[test]
    fn install_sets_styles() {
        let ctx = Context::default();
        install(&ctx);
        assert_eq!(ctx.style_of(Theme::Dark).visuals.selection.bg_fill, palette(true).accent);
        assert_eq!(ctx.style_of(Theme::Light).visuals.panel_fill, palette(false).list_bg);
        let v = &ctx.style_of(Theme::Light).visuals;
        let r = CornerRadius::same(10);
        assert_eq!((v.widgets.inactive.corner_radius, v.window_corner_radius, v.menu_corner_radius), (r, r, r), "consistent rounded corners");
    }
    #[test]
    fn palette_matches_spec() {
        let d = palette(true);
        let l = palette(false);
        assert_eq!(d.bubble_out, Color32::from_rgb(0x2B, 0x52, 0x78));
        assert_eq!(l.bubble_out, Color32::from_rgb(0xD8, 0xEE, 0xFF));
        assert_eq!(d.canvas, Color32::from_rgb(0x0E, 0x16, 0x21));
        assert_eq!(l.canvas, Color32::from_rgb(0xE3, 0xED, 0xF5));
        assert_ne!(d.toolbar, l.toolbar);
        assert_eq!(d.accent, Color32::from_rgb(0x64, 0xB5, 0xF6));
    }
}
