use bevy::prelude::*;
use bevy_egui::EguiPrimaryContextPass;

pub mod ui;
pub mod dock;
pub mod panes;
pub mod icons;
pub mod theme;
pub mod widgets;

use crate::ui::{setup, draw_ui};

pub struct MonolithUiPlugin;

impl Plugin for MonolithUiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<theme::ThemeSettings>()
            .add_systems(Startup, setup)
           .add_systems(EguiPrimaryContextPass, draw_ui);
    }
}
