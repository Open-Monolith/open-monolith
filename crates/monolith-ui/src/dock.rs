use bevy::prelude::*;
use bevy_egui::egui;
use egui_tiles::{Behavior, Tile, TileId, Tiles, Tree, UiResponse};

use crate::{panes, theme::AppColors};

pub const BACKGROUND: egui::Color32 = egui::Color32::from_rgb(24, 24, 24);
pub const CARD_COLOR: egui::Color32 = egui::Color32::from_rgb(40, 40, 40);
pub const CORNER_RADIUS: u8 = 8;

#[derive(Resource)]
pub struct Dock(pub Tree<&'static str>);

#[derive(Resource)]
pub struct ViewportImage(pub Handle<Image>);

pub struct DockBehavior {
    pub texture: egui::TextureId,
    pub viewport_size: Option<egui::Vec2>,
    pub colors: AppColors,
}

impl Behavior<&'static str> for DockBehavior {
    fn tab_title_for_pane(&mut self, pane: &&'static str) -> egui::WidgetText {
        (*pane).into()
    }

    fn tab_ui(
        &mut self,
        tiles: &mut Tiles<&'static str>,
        ui: &mut egui::Ui,
        id: egui::Id,
        tile_id: TileId,
        state: &egui_tiles::TabState,
    ) -> egui::Response {
        let title = match tiles.get(tile_id) {
            Some(Tile::Pane(name)) => *name,
            _ => "Pane",
        };

        ui.push_id(id, |ui| {
            ui.add(
                egui::Button::new(format!("!{title}"))
                    .frame(false)
                    .selected(state.active)
                    .sense(egui::Sense::click_and_drag()),
            )
        })
        .inner
    }

    fn tab_bar_left_ui(
        &mut self,
        tiles: &Tiles<&'static str>,
        ui: &mut egui::Ui,
        tile_id: TileId,
        _tabs: &egui_tiles::Tabs,
    ) {
        if let Some(rect) = tiles.rect(tile_id) {
            ui.ctx().layer_painter(ui.layer_id()).rect_filled(
                rect,
                egui::CornerRadius::same(CORNER_RADIUS),
                CARD_COLOR,
            );
        }

        ui.add_space(8.0);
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
        _tiles: &Tiles<&'static str>,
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

    fn pane_ui(
        &mut self,
        ui: &mut egui::Ui,
        _tile_id: TileId,
        pane: &mut &'static str,
    ) -> UiResponse {
        match *pane {
            "Viewport" => {
                self.viewport_size = panes::viewport::draw(ui, self.texture);
            }
            "Properties" => {
                panes::properties::draw(ui);
            }
            _ => {
                ui.label(*pane);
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
