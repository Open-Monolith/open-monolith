use bevy_egui::egui;
use crate::icons::Icon;

pub fn draw(ui: &mut egui::Ui) {
    let id = ui.id().with("test_tabs");

    let mut tab = ui.ctx().data_mut(|data| {
        data.get_temp::<usize>(id).unwrap_or(0)
    });

    egui::Panel::left(id.with("sidebar"))
        .frame(egui::Frame::NONE)
        .exact_size(50.0)
        .resizable(false)
        .show(ui, |ui| {
            ui.vertical_centered(|ui| {
                let tabs = [Icon::Views, Icon::Sheets, Icon::Settings];

                for (index, icon) in tabs.into_iter().enumerate() {
                    let button = egui::Button::image(icon.image(16.0))
                        // .fill(None)
                        .selected(tab == index);

                    if ui.add_sized([32.0, 32.0], button).clicked() {
                        tab = index;
                    }
                }
            });
        });

    egui::CentralPanel::default().show(ui, |ui| {
        match tab {
            0 => ui.label("Test views content"),
            1 => ui.label("Test sheets content"),
            _ => ui.label("Test settings content"),
        };
    });

    ui.ctx().data_mut(|data| {
        data.insert_temp(id, tab);
    });
}