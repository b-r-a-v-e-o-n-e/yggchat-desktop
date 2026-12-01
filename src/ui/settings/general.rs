//! The settings sections with no worker jobs: receive, images, priority, voice, font, appearance, about.
use super::{commit, row_title, save};
use crate::{
    app::{theme_preference, MimirDesktop},
    i18n::{tr, trf, Key, Lang},
    model::chat_list::build_chat_list,
    settings::FONT_SIZES,
    platform::update,
    ui::{bubble, theme::{field_label, palette, primary_button, Palette}},
};
use eframe::egui::{self, vec2, Button, ComboBox, CornerRadius, FontFamily, FontId, Frame, OpenUrl, Rect, RichText, Role, Sense, Shape, Slider, Stroke, TextEdit, WidgetInfo};

/// Auto-download caps: 0 never, -1 always, else up to that many bytes.
const CAPS: [(i64, Key); 5] = [
    (0, Key::DownloadNever),
    (1 << 20, Key::DownloadUpTo1Mb),
    (5 << 20, Key::DownloadUpTo5Mb),
    (10 << 20, Key::DownloadUpTo10Mb),
    (-1, Key::DownloadAlways),
];

const IMAGE_SIZES: [Key; 4] = [Key::ImageSizeNoResize, Key::ImageSize4k, Key::ImageSizeFullHd, Key::ImageSizeSmall];

const VOICE: [(u32, Key); 3] = [(32000, Key::VoiceQuality32), (64000, Key::VoiceQuality64), (128000, Key::VoiceQuality128)];

const FONT_NAMES: [Key; 5] = [Key::FontVerySmall, Key::FontSmall, Key::FontMedium, Key::FontLarge, Key::FontVeryLarge];
const WALLPAPERS: [(&str, &str); 18] = [("classic", "Classic"), ("doodles", "Doodles"), ("dots", "Soft dots"), ("grid", "Fine grid"), ("aurora", "Aurora"), ("waves", "Waves"), ("circuit", "Circuit"), ("orbit", "Orbit"), ("botanical", "Botanical"), ("contours", "Contours"), ("freeform", "Freeform"), ("bold", "Playful"), ("squiggles", "Squiggles"), ("winter", "Winter"), ("social", "Social"), ("floral", "Floral"), ("rhythm", "Rhythm"), ("cosmic", "Cosmic")];

const SITE: &str = "https://github.com/b-r-a-v-e-o-n-e";
const ANDROID_REPO: &str = "https://github.com/b-r-a-v-e-o-n-e/yggchat-android";
const DESKTOP_REPO: &str = "https://github.com/b-r-a-v-e-o-n-e/yggchat-desktop";
const RELEASES: &str = "https://github.com/b-r-a-v-e-o-n-e/yggchat-desktop/releases";

fn pal(ui: &egui::Ui) -> crate::ui::theme::Palette {
    palette(ui.visuals().dark_mode)
}

pub fn receive(app: &mut MimirDesktop, ui: &mut egui::Ui) {
    let (lang, p) = (app.lang, pal(ui));
    let mut changed = false;
    row_title(ui, &p, lang, Key::ContactRequestsFrom, Some(Key::ContactRequestsFromDesc));
    ui.horizontal(|ui| {
        for (v, k) in [(false, Key::ContactRequestsEveryone), (true, Key::ContactRequestsNobody)] {
            changed |= ui.radio_value(&mut app.settings.block_strangers, v, tr(lang, k)).changed();
        }
    });
    let m = &mut app.settings.media;
    for (title, desc, cap) in [
        (Key::AutoDownloadContacts, Key::AutoDownloadContactsDesc, &mut m.auto_contacts),
        (Key::AutoDownloadOthers, Key::AutoDownloadOthersDesc, &mut m.auto_others),
        (Key::AutoDownloadGroups, Key::AutoDownloadGroupsDesc, &mut m.auto_groups),
    ] {
        ui.separator();
        row_title(ui, &p, lang, title, Some(desc));
        ui.horizontal_wrapped(|ui| {
            for (v, k) in CAPS {
                changed |= ui.radio_value(cap, v, tr(lang, k)).changed();
            }
        });
    }
    if changed {
        commit(app);
    }
}

pub fn images(app: &mut MimirDesktop, ui: &mut egui::Ui) {
    let (lang, p) = (app.lang, pal(ui));
    let m = &mut app.settings.media;
    let mut changed = false;
    let size_label = field_label(ui, &p, tr(lang, Key::SelectResizeSize));
    let current = tr(lang, IMAGE_SIZES[(m.image_format as usize).min(3)]);
    let combo = ComboBox::from_id_salt("image_size").selected_text(current).width(240.).show_ui(ui, |ui| {
        for (i, k) in IMAGE_SIZES.into_iter().enumerate() {
            changed |= ui.selectable_value(&mut m.image_format, i as u8, tr(lang, k)).changed();
        }
    });
    combo.response.labelled_by(size_label.id);
    ui.add_space(8.);
    let quality_label = field_label(ui, &p, tr(lang, Key::SelectResizeQuality));
    ui.spacing_mut().slider_width = (ui.available_width() - 80.).max(120.);
    changed |= ui.add(Slider::new(&mut m.image_quality, 60..=99).suffix("%")).labelled_by(quality_label.id).changed();
    if changed {
        save(app);
    }
}

pub fn priority(app: &mut MimirDesktop, ui: &mut egui::Ui) {
    let (lang, p) = (app.lang, pal(ui));
    let mut apply = false;
    // Android's number dialog is titled with the row title.
    let label = field_label(ui, &p, tr(lang, Key::ClientPriority));
    ui.horizontal(|ui| {
        let field = ui.add(TextEdit::singleline(&mut app.state.settings_ui.priority).desired_width(120.)).labelled_by(label.id);
        apply = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        apply |= ui.add(primary_button(&p, tr(lang, Key::Save))).clicked();
    });
    if apply {
        // Android: trim, toIntOrNull, coerceIn(1, 100), else 1.
        let v = app.state.settings_ui.priority.trim().parse::<i64>().map_or(1, |v| v.clamp(1, 100)) as u8;
        app.settings.priority = v;
        app.state.settings_ui.priority = v.to_string();
        commit(app);
    }
}

pub fn voice(app: &mut MimirDesktop, ui: &mut egui::Ui) {
    let lang = app.lang;
    let mut changed = false;
    for (v, k) in VOICE {
        changed |= ui.radio_value(&mut app.settings.media.voice_bitrate, v, tr(lang, k)).changed();
    }
    if changed {
        save(app);
    }
}

pub fn font(app: &mut MimirDesktop, ui: &mut egui::Ui) {
    let (lang, p) = (app.lang, pal(ui));
    let mut step = FONT_SIZES.iter().position(|&s| s as f32 == app.settings.message_font).unwrap_or(2);
    let caption = format!("{}  {}", tr(lang, Key::MessageTextSizeLabel), tr(lang, FONT_NAMES[step])).to_uppercase();
    let label = ui.label(RichText::new(caption).size(14.).color(p.text));
    ui.spacing_mut().slider_width = ui.available_width();
    if ui.add(Slider::new(&mut step, 0..=4).show_value(false)).labelled_by(label.id).changed() {
        app.settings.message_font = FONT_SIZES[step] as f32;
        if let Some(chat) = app.state.open_chat.as_mut() {
            chat.timeline.invalidate_heights();
        }
        save(app);
    }
    ui.add_space(12.);
    ui.label(RichText::new(tr(lang, Key::FontPreviewLabel).to_uppercase()).size(14.).color(p.text));
    // An incoming bubble on the chat canvas, as the chat draws it (bubble::geom, radius 2, tail bottom-left).
    Frame::NONE.fill(p.canvas).inner_margin(8).corner_radius(2).show(ui, |ui| {
        let text = tr(lang, Key::FontPreviewText);
        let width = ui.available_width();
        let galley = ui.painter().layout(text.to_string(), FontId::proportional(app.settings.message_font), p.text, width - 40.);
        let (rect, resp) = ui.allocate_exact_size(vec2(width, galley.size().y + 12.), Sense::hover());
        resp.widget_info(|| WidgetInfo::labeled(Role::Label, true, text));
        let content = Rect::from_min_size(rect.min + vec2(24., 6.), galley.size());
        let g = bubble::geom(content, false);
        let r = bubble::RADIUS as u8;
        ui.painter().rect_filled(g.body, CornerRadius { nw: r, ne: r, sw: 0, se: r }, p.bubble_in);
        ui.painter().add(Shape::convex_polygon(g.tail.to_vec(), p.bubble_in, Stroke::NONE));
        ui.painter().galley(content.min, galley, p.text);
    });
}

pub fn appearance(app: &mut MimirDesktop, ui: &mut egui::Ui) {
    let (lang, p) = (app.lang, pal(ui));
    row_title(ui, &p, lang, Key::Theme, None);
    let mut dark = app.settings.dark;
    // One finite-width interactive card per theme; nested vertical UIs in a
    // horizontal row can consume the whole content width and push controls out.
    let theme_width = ((ui.available_width() - 16.) / 3.).clamp(72., 120.);
    ui.horizontal_wrapped(|ui| {
        for (v, k) in [(None, Key::ThemeSystem), (Some(false), Key::ThemeLight), (Some(true), Key::ThemeDark)] {
            let sample = palette(v.unwrap_or(ui.visuals().dark_mode));
            let label = tr(lang, k);
            let selected = dark == v;
            let (card, resp) = ui.allocate_exact_size(vec2(theme_width, 82.), Sense::click());
            resp.widget_info(|| WidgetInfo::selected(Role::Button, true, selected, label));
            let r = Rect::from_min_size(card.min, vec2(theme_width, 56.));
            ui.painter().rect_filled(r, 8, sample.canvas);
            ui.painter().rect_filled(Rect::from_min_size(r.min + vec2(8., 10.), vec2(theme_width * 0.48, 14.)), 5, sample.bubble_in);
            ui.painter().rect_filled(Rect::from_min_size(r.min + vec2(theme_width * 0.42, 32.), vec2(theme_width * 0.48, 14.)), 5, sample.bubble_out);
            ui.painter().rect_stroke(r, 8, Stroke::new(if selected { 2. } else { 1. }, if selected { p.accent } else { p.divider }), egui::StrokeKind::Inside);
            ui.painter().with_clip_rect(card.intersect(ui.clip_rect())).text(card.center() + vec2(0., card.height() / 2. - 12.), egui::Align2::CENTER_CENTER, label, FontId::proportional(12.), if selected { p.accent } else { p.text });
            if resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(label).clicked() { dark = v; }
        }
    });
    ui.separator();
    row_title(ui, &p, lang, Key::Language, None);
    let mut choice = app.settings.lang;
    ui.horizontal_wrapped(|ui| {
        // Preserve the previous quick choices; additional languages are in a compact menu.
        ui.radio_value(&mut choice, None, tr(lang, Key::LanguageSystem));
        ui.radio_value(&mut choice, Some(Lang::Ru), "Русский");
        ui.radio_value(&mut choice, Some(Lang::En), "English");
    });
    let other_language_label = field_label(ui, &p, tr(lang, Key::LanguageDesc));
    let language_label = Lang::ALL.iter().skip(2).find(|(language, _)| Some(*language) == choice)
        .map(|(_, label)| *label).unwrap_or_else(|| tr(lang, Key::LanguageDesc));
    let combo = ComboBox::from_id_salt("yggchat-other-language").selected_text(language_label).width(240.).show_ui(ui, |ui| {
        for (language, name) in Lang::ALL.into_iter().skip(2) {
            ui.selectable_value(&mut choice, Some(language), name);
        }
    });
    combo.response.labelled_by(other_language_label.id);
    ui.separator();
    ui.label(RichText::new(tr(lang, Key::Wallpaper)).size(15.).color(p.accent));
    ui.label(RichText::new(tr(lang, Key::WallpaperDesc)).size(12.).color(p.text_dim));
    let mut wallpaper = app.settings.wallpaper.clone();
    ui.horizontal_wrapped(|ui| {
        for (value, label) in WALLPAPERS {
            let label = match value {
                "freeform" => tr(lang, Key::WallpaperFreeform),
                "bold" => tr(lang, Key::WallpaperBold),
                "squiggles" => tr(lang, Key::WallpaperSquiggles),
                "winter" => tr(lang, Key::WallpaperWinter),
                "social" => tr(lang, Key::WallpaperSocial),
                "floral" => tr(lang, Key::WallpaperFloral),
                "rhythm" => tr(lang, Key::WallpaperRhythm),
                "cosmic" => tr(lang, Key::WallpaperCosmic),
                _ => label,
            };
            let selected = wallpaper == value;
            {
                let label_width = ui.painter().layout_no_wrap(label.to_owned(), FontId::proportional(12.), p.text).size().x;
                let card_width = (label_width.max(86.) + 8.).min(150.);
                let (card, resp) = ui.allocate_exact_size(vec2(card_width, 78.), Sense::click());
                resp.widget_info(|| WidgetInfo::selected(Role::Button, true, selected, label));
                let r = Rect::from_min_size(card.min, vec2(card_width, 56.));
                crate::ui::chat_view::paint_wallpaper(ui, r, &p, value);
                ui.painter().rect_stroke(r, 5, Stroke::new(if selected { 2. } else { 1. }, if selected { p.accent } else { p.divider }), egui::StrokeKind::Inside);
                ui.painter().with_clip_rect(card.intersect(ui.clip_rect())).text(card.center() + vec2(0., card.height() / 2. - 11.), egui::Align2::CENTER_CENTER, label, FontId::proportional(12.), if selected { p.accent } else { p.text_dim });
                if resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(label).clicked() { wallpaper = value.to_string(); }
            }
        }
    });
    if dark != app.settings.dark {
        app.settings.dark = dark;
        ui.ctx().set_theme(theme_preference(dark));
        save(app);
    }
    if choice != app.settings.lang {
        app.settings.lang = choice;
        app.lang = choice.unwrap_or_else(Lang::from_system);
        // The chat list holds localized text («Избранное», previews).
        // ponytail: the audio player keeps the language it started with until restart (its error texts only).
        app.state.chats = build_chat_list(&app.core, app.lang);
        save(app);
    }
    if wallpaper != app.settings.wallpaper {
        app.settings.wallpaper = wallpaper;
        save(app);
    }
}

// Set verified HTTPS donation destinations here. Empty strings hide unconfigured buttons.
const DONATE_LINKS: [(&str, &str); 3] = [("PayPal", ""), ("Ko-fi", ""), ("GitHub Sponsors", "")];

fn about_image(ui: &mut egui::Ui, name: &'static str, bytes: &[u8], size: f32, radius: u8) {
    let id = egui::Id::new(("ygg-about", name));
    let cached = ui.ctx().data_mut(|d| d.get_temp::<egui::TextureHandle>(id));
    let texture = if let Some(t) = cached { t } else {
        let Ok(img) = image::load_from_memory(bytes) else { return };
        let img = img.to_rgba8();
        let pixels = egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw());
        let texture = ui.ctx().load_texture(name, pixels, egui::TextureOptions::LINEAR);
        ui.ctx().data_mut(|d| d.insert_temp(id, texture.clone()));
        texture
    };
    ui.add(egui::Image::new((texture.id(), vec2(size, size))).corner_radius(radius));
}

pub fn about(app: &mut MimirDesktop, ui: &mut egui::Ui) {
    let (lang, p) = (app.lang, pal(ui));
    ui.vertical_centered(|ui| {
        about_image(ui, "app", include_bytes!("../../../assets/icons/logo_mark.png"), 88., 0);
        ui.add_space(8.);
        ui.label(RichText::new("YggChat Desktop").size(18.).family(FontFamily::Name("bold".into())).color(p.text));
        // ponytail: the core (mimir crate) exposes no version, so only ours is shown.
        ui.label(RichText::new(trf(lang, Key::AboutVersion, &[env!("CARGO_PKG_VERSION")])).size(14.).color(p.text));
        ui.label(RichText::new("UI edition 0.9.0").size(12.).color(p.accent));
        ui.add_space(12.);
        ui.label(RichText::new(tr(lang, Key::Author)).color(p.text_dim));
        about_image(ui, "author", include_bytes!("../../../assets/icons/author.png"), 84., 42);
        ui.label(RichText::new("Kristo^Di^Giorgio").size(17.).strong());
        ui.hyperlink_to("b-r-a-v-e-o-n-e", SITE);
        ui.label(RichText::new("Based on the open-source Mimir project").size(12.).color(p.text_dim));
    });
    ui.add_space(12.);
    updates(app, ui, &p);
    ui.separator();
    ui.add_space(8.);
    ui.label(RichText::new(tr(lang, Key::Links)).size(14.).family(FontFamily::Name("bold".into())).color(p.text));
    ui.horizontal_wrapped(|ui| {
        for (label, url) in [("GitHub profile", SITE), ("Android repo", ANDROID_REPO), ("Desktop repo", DESKTOP_REPO), ("Releases", RELEASES)] {
            if ui.add_sized([150., 36.], Button::new(label).fill(p.field)).on_hover_text(url).clicked() {
                ui.ctx().open_url(OpenUrl::new_tab(url));
            }
        }
    });
    ui.add_space(16.);
    ui.label(RichText::new(tr(lang, Key::Donate)).strong().color(p.text));
    let mut configured = false;
    for (label, url) in DONATE_LINKS {
        if url.starts_with("https://") && url.len() > 8 {
            configured = true;
            if ui.button(label).clicked() { ui.ctx().open_url(OpenUrl::new_tab(url)); }
        }
    }
    if !configured { ui.label(RichText::new(tr(lang, Key::DonateUnavailable)).color(p.text_dim)); }
}

/// Android's «Автоматическая проверка обновлений» switch and «Проверить обновления» row; the check's result under it,
/// with «Обновить» when a newer version can be installed from here.
fn updates(app: &mut MimirDesktop, ui: &mut egui::Ui, p: &Palette) {
    let lang = app.lang;
    if ui.checkbox(&mut app.settings.check_updates, tr(lang, Key::AutoUpdates)).changed() {
        save(app);
    }
    ui.label(RichText::new(tr(lang, Key::AutoUpdatesDesc)).size(12.).color(p.text_dim));
    ui.separator();
    if super::advanced::action_row(ui, p, lang, Key::CheckForUpdates, Key::CheckForUpdatesDesc) && !app.state.update.checking {
        update::check_now(app);
    }
    let u = &app.state.update;
    if u.checking || u.installing {
        ui.horizontal(|ui| {
            ui.spinner();
            if u.installing {
                ui.label(RichText::new(tr(lang, Key::DownloadingUpdate)).size(12.).color(p.text_dim));
            }
        });
    } else if let Some((text, failed)) = &u.result {
        ui.label(RichText::new(text).size(12.).color(if *failed { p.danger } else { p.accent }));
    }
    if !u.installing && u.found.as_ref().is_some_and(update::installable) && ui.add(primary_button(p, tr(lang, Key::UpdateNow))).clicked() {
        update::start(app, &ui.ctx().clone());
    }
}
