use bevy_egui::egui;
use crate::icons::Icon;
use crate::theme::palette::AppColors; 
use crate::widgets::panel::{self, PanelTab};


pub fn draw(ui: &mut egui::Ui) {
    let id = ui.id().with("properties");

    let tabs = [
        PanelTab { name: "Parameters" , icon: Icon::PropertiesParameters, draw: draw_parameters },
        PanelTab { name: "Export" , icon: Icon::PropertiesExport, draw: draw_export },
        PanelTab { name: "Graphic" , icon: Icon::PropertiesGraphic, draw: draw_graphic },
        PanelTab { name: "Material" , icon: Icon::PropertiesMaterial, draw: draw_material },

    ];
    panel::draw(id, ui, &tabs);
}

fn draw_parameters(ui: &mut egui::Ui) {
    ui.label("hello parameters");
}

fn draw_export(ui: &mut egui::Ui) {
    ui.label("hello export");
}

fn draw_graphic(ui: &mut egui::Ui) {
    ui.label("hello graphics");
}

fn draw_material(ui: &mut egui::Ui) {
    ui.label("hello material");
}