use bevy_egui::egui;
use bevy_egui::egui::accesskit::Role::Pane;
use crate::icons::Icon;
use crate::widgets::panel::{self, PanelTab};

const TAB_GROUPS: &[&[PanelTab]] = &[
    &[
        PanelTab { name: "Collaboration", icon: Icon::PropertiesCollaboration, draw: draw_collaboration },
        PanelTab { name: "Views",         icon: Icon::PropertiesViews,         draw: draw_views },
        PanelTab { name: "Graphic",       icon: Icon::PropertiesGraphic,       draw: draw_graphic },
        PanelTab { name: "Export",        icon: Icon::PropertiesExport,        draw: draw_export },
    ],
    &[
        PanelTab { name: "Spatial",       icon: Icon::PropertiesSpatial,       draw: draw_spatial },
        PanelTab { name: "Information",   icon: Icon::PropertiesInformation,   draw: draw_information },
        PanelTab { name: "Parameters",    icon: Icon::PropertiesParameters,    draw: draw_parameters },
        PanelTab { name: "Modifiers",     icon: Icon::PropertiesModifiers,     draw: draw_modifiers },
        PanelTab { name: "Material",      icon: Icon::PropertiesMaterial,      draw: draw_material },
    ],
];

pub fn draw(ui: &mut egui::Ui) {
    let id = ui.id().with("properties");

    panel::draw(id, ui, &TAB_GROUPS);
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

fn draw_collaboration(ui: &mut egui::Ui) {
    ui.label("hello collaboration");
}

fn draw_information(ui: &mut egui::Ui) {
    ui.label("hello information");
}

fn draw_modifiers(ui: &mut egui::Ui) {
    ui.label("hello modifiers");
}

fn draw_spatial(ui: &mut egui::Ui) {
    ui.label("hello spatial");
}

fn draw_views(ui: &mut egui::Ui) {
    ui.label("hello views");
}