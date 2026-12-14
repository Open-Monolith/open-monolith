use bevy::prelude::*;
use bevy_egui::egui;
use egui_tiles::{Behavior, Tile, TileId, Tiles, Tree, UiResponse};

use crate::{
    panes::{self, PaneKind}, theme::{AppColors, DOCK_CORNER_RADIUS},
};


#[derive(Resource)]
pub struct Dock(pub Tree<PaneKind>);

#[derive(Resource)]
pub struct ViewportImage(pub Handle<Image>);

pub struct DockBehavior<'a> {
    pub draw_viewport: &'a mut dyn FnMut(TileId, &mut egui::Ui),
    pub colors: AppColors,
}

impl Behavior<PaneKind> for DockBehavior<'_> {
    fn tab_title_for_pane(&mut self, pane: &PaneKind) -> egui::WidgetText {
        let (title, _) = (*pane).presentation();

        title.into()
    }

    fn tab_ui(
        &mut self,
        tiles: &mut Tiles<PaneKind>,
        ui: &mut egui::Ui,
        id: egui::Id,
        tile_id: TileId,
        state: &egui_tiles::TabState,
    ) -> egui::Response {
        let Some(Tile::Pane(current)) = tiles.get_mut(tile_id) else {
            return ui.label("Pane");
        };

        let (_, icon) = current.presentation();
        ui.push_id(id, |ui| {
            let trigger = ui.add_sized(
                [24.0, 24.0],
                egui::Button::image(icon.image(16.0)).frame(false),
            );

            let frame = egui::Frame::popup(ui.style()).stroke(egui::Stroke::NONE);

            egui::Popup::menu(&trigger).frame(frame).show(|ui| {
                for kind in PaneKind::ALL {
                    let (title, icon) = kind.presentation();
                    let row = egui::Button::image_and_text(icon.image(16.0), title)
                        .selected(kind == *current)
                        .stroke(egui::Stroke::NONE);

                    if ui.add(row).clicked() {
                        *current = kind;
                        ui.close();
                    }
                }
            });

            trigger.on_hover_cursor(egui::CursorIcon::Default)
        })
        .inner
    }

    fn tab_bar_left_ui(
        &mut self,
        tiles: &Tiles<PaneKind>,
        ui: &mut egui::Ui,
        tile_id: TileId,
        _tabs: &egui_tiles::Tabs,
    ) {
        if let Some(rect) = tiles.rect(tile_id) {
            ui.ctx().layer_painter(ui.layer_id()).rect_filled(
                rect,
                DOCK_CORNER_RADIUS,
                self.colors.surface,
            );
        }

        ui.add_space(1.);
    }

    fn tab_bar_color(&self, _visuals: &egui::Visuals) -> egui::Color32 {
        egui::Color32::TRANSPARENT
    }

    fn tab_bar_hline_stroke(&self, _visuals: &egui::Visuals) -> egui::Stroke {
        egui::Stroke::NONE
    }

    fn tab_outline_stroke(
        &self,
        _visuals: &egui::Visuals,
        _tiles: &Tiles<PaneKind>,
        _tile_id: TileId,
        _state: &egui_tiles::TabState,
    ) -> egui::Stroke {
        egui::Stroke::NONE
    }

    fn gap_width(&self, _style: &egui::Style) -> f32 {
        5.0
    }

    fn resize_stroke(&self, _style: &egui::Style, state: egui_tiles::ResizeState) -> egui::Stroke {
        match state {
            egui_tiles::ResizeState::Idle => egui::Stroke::NONE,
            egui_tiles::ResizeState::Hovering => {
                egui::Stroke::new(2.0, egui::Color32::from_rgb(75, 78, 85))
            }
            egui_tiles::ResizeState::Dragging => {
                egui::Stroke::new(3.0, egui::Color32::from_rgb(95, 100, 110))
            }
        }
    }

    fn pane_ui(&mut self, ui: &mut egui::Ui, tile_id: TileId, pane: &mut PaneKind) -> UiResponse {
        match *pane {
            PaneKind::Viewport => {
                (self.draw_viewport)(tile_id, ui);
            }
            PaneKind::Properties => {
                panes::properties::draw(ui);
            }
            PaneKind::Explorer => {
                panes::explorer::draw(ui);
            }
            _ => {
                let (title, _) = pane.presentation();
                ui.label(title);
            }
        }

        UiResponse::None
    }

    fn simplification_options(&self) -> egui_tiles::SimplificationOptions {
        egui_tiles::SimplificationOptions {
            all_panes_must_have_tabs: true,
            ..Default::default()
        }
    }
}
