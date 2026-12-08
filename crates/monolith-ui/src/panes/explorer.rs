use bevy_egui::egui;

use crate::icons::Icon;
use crate::widgets::panel::{self, PanelTab};

const TAB_GROUPS: &[&[PanelTab]] = &[
    &[
        PanelTab { name: "Views",     icon: Icon::ExplorerViews,     draw: draw_views },
        PanelTab { name: "Sheet",     icon: Icon::ExplorerSheet,     draw: draw_sheet },
        PanelTab { name: "Schedules", icon: Icon::ExplorerSchedules, draw: draw_schedules },
        PanelTab { name: "Groups",    icon: Icon::ExplorerGroups,    draw: draw_groups },
        PanelTab { name: "Assets",    icon: Icon::ExplorerAssets,    draw: draw_assets },
    ],
];

pub fn draw(ui: &mut egui::Ui) {
    let id = ui.id().with("explorer");
    panel::draw(id, ui, TAB_GROUPS);
}

fn draw_views(ui: &mut egui::Ui) {
    ui.label("hello views");
}

fn draw_sheet(ui: &mut egui::Ui) {
    ui.label("hello sheet");
}

fn draw_schedules(ui: &mut egui::Ui) {
    ui.label("hello schedules");
}

fn draw_groups(ui: &mut egui::Ui) {
    ui.label("hello groups");
}

fn draw_assets(ui: &mut egui::Ui) {
    ui.label("hello assets");
}