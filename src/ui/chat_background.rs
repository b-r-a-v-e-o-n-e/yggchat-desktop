//! Local, theme-matched chat wallpaper. Never affects message layout or hit testing.
use eframe::egui::{pos2, vec2, Color32, ColorImage, Id, Rect, TextureHandle, TextureOptions, Ui};

pub fn paint(ui: &Ui) {
    let dark = ui.visuals().dark_mode;
    let id = Id::unique(if dark { "custom_chat_wallpaper_dark" } else { "custom_chat_wallpaper_light" });
    let cached = ui.ctx().data_mut(|data| data.get_temp::<TextureHandle>(id));
    let texture = match cached {
        Some(texture) => texture,
        None => {
            let bytes: &[u8] = if dark { include_bytes!("../../assets/backgrounds/chat_dark.png") } else { include_bytes!("../../assets/backgrounds/chat_light.png") };
            let Ok(image) = image::load_from_memory(bytes) else { return };
            let image = image.to_rgba8();
            let size = [image.width() as usize, image.height() as usize];
            let texture = ui.ctx().load_texture(if dark { "wallpaper_dark" } else { "wallpaper_light" }, ColorImage::from_rgba_unmultiplied(size, image.as_raw()), TextureOptions::LINEAR);
            ui.ctx().data_mut(|data| data.insert_temp(id, texture.clone()));
            texture
        }
    };
    let area = ui.available_rect_before_wrap().intersect(ui.clip_rect());
    if !area.is_positive() { return; }
    let painter = ui.painter().with_clip_rect(area);
    let uv = Rect::from_min_max(pos2(0., 0.), pos2(1., 1.));
    let tile = 510.;
    let mut y = area.top();
    while y < area.bottom() {
        let mut x = area.left();
        while x < area.right() {
            painter.image(texture.id(), Rect::from_min_size(pos2(x, y), vec2(tile, tile)), uv, Color32::WHITE);
            x += tile;
        }
        y += tile;
    }
}
