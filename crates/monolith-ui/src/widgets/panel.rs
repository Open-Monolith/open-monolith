use bevy_egui::egui;
use crate::icons::Icon;
use crate::theme::palette::AppColors; 


pub(crate) struct PanelTab {
    pub(crate) name: &'static str,
    pub(crate) icon: Icon,
    pub(crate) draw: fn(&mut egui::Ui)
}

pub fn draw(id: egui::Id, ui: &mut egui::Ui,  tab_group: &[&[PanelTab]] ) {

    let mut tab_index = ui.ctx().data_mut(|data| {
        data.get_temp::<usize>(id).unwrap_or(0)
    });

    let colors = AppColors::for_theme(ui.ctx().theme());
    
    egui::Panel::left(id.with("sidebar"))
        .frame(egui::Frame::NONE
            .inner_margin(egui::Margin::ZERO)
            .fill(colors.surface_subtle)
        )
        .exact_size(24.0)
        .show_separator_line(false)
        .resizable(false)
        .show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                let visuals = ui.visuals_mut();

                visuals.widgets.inactive.weak_bg_fill = colors.surface_subtle;  // Normal BG
                visuals.selection.bg_fill = colors.surface;                     // Selected BG
                visuals.widgets.hovered.weak_bg_fill = colors.surface_hover;    // hovering
                

                for (group_index, panel_group) in tab_group.iter().enumerate() {
                    if panel_group.is_empty() {
                        continue;
                    }
                    for (index, panel_tab) in panel_group.iter().enumerate() {
                        let button = egui::Button::image(panel_tab.icon.image(16.0))
                            .stroke(egui::Stroke::NONE)
                            .corner_radius(egui::CornerRadius::ZERO)
                            .selected(tab_index == index);

                        if ui.add_sized([24.0, 24.0], button).clicked() {
                            tab_index = index;
                        }
                    }
                                    
                    if group_index + 1 < tab_group.len() {
                        ui.separator();
                    }

                }
            });
        });

    egui::CentralPanel::default().show(ui, |ui| {
        if let Some(tab) = tab_group.iter().copied().flatten().nth(tab_index) {
            (tab.draw)(ui);
        }
    });

    ui.ctx().data_mut(|data| {
        data.insert_temp(id, tab_index);
    });
}