use bevy_egui::egui;

pub(crate) fn draw(ui: &mut egui::Ui, texture: egui::TextureId) -> Option<egui::Vec2> {
    egui::Frame::NONE
        .inner_margin(egui::Margin::same(6))
        .show(ui, |ui| {
            let size = ui.available_size();

            if size.x > 0.0 && size.y > 0.0 {
                ui.image((texture, size));
                Some(size)
            } else {
                None
            }
        })
        .inner
}
