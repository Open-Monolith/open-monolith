use bevy::prelude::Resource;
use bevy_egui::egui;

pub mod palette;
pub use palette::AppColors;


pub(crate) const DOCK_CORNER_RADIUS: egui::CornerRadius = egui::CornerRadius::same(8);

#[derive(Resource)]
pub struct ThemeSettings {
    pub mode: egui::Theme,
}

impl Default for ThemeSettings {
    fn default() -> Self {
        Self {
            mode: egui::Theme::Dark,
        }
    }
}

pub fn apply(ctx: &egui::Context, mode: egui::Theme) -> AppColors {
    let id = egui::Id::new("monolith_theme_applied_mode");
    let previous = ctx.data(|data| {
        data.get_temp::<egui::Theme>(id)
    });

    // Install both palettes once per context.
    if previous.is_none() {
        for theme in [egui::Theme::Dark, egui::Theme::Light] {
            ctx.set_visuals_of(theme, visuals(theme));
        }
    }

    if previous != Some(mode) {
        ctx.set_theme(mode);

        ctx.data_mut(|data| {
            data.insert_temp(id, mode);
        });
    }

    AppColors::for_theme(mode)
}

fn visuals(mode: egui::Theme) -> egui::Visuals {
    let c = AppColors::for_theme(mode);
    let mut visuals = mode.default_visuals();

    visuals.panel_fill = c.surface;
    visuals.window_fill = c.surface;
    visuals.window_stroke = egui::Stroke::new(1.0, c.border);
    visuals.extreme_bg_color = c.canvas;
    visuals.code_bg_color = c.canvas;
    visuals.faint_bg_color = c.surface_subtle;
    visuals.weak_text_color = Some(c.muted_text);
    visuals.hyperlink_color = c.accent;
    visuals.selection.bg_fill = c.accent;
    visuals.selection.stroke = egui::Stroke::new(1.0, c.on_accent);

    for widget in [
        &mut visuals.widgets.noninteractive,
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
        &mut visuals.widgets.open,
    ] {
        widget.fg_stroke.color = c.text;
        widget.bg_fill = c.surface;
        widget.weak_bg_fill = c.surface;
        widget.bg_stroke = egui::Stroke::new(1.0, c.border);
    }

    visuals.widgets.hovered.bg_fill = c.surface_hover;
    visuals.widgets.hovered.weak_bg_fill = c.surface_hover;

    visuals.widgets.active.bg_fill = c.surface_pressed;
    visuals.widgets.active.weak_bg_fill = c.surface_pressed;

    visuals.widgets.open.bg_fill = c.surface_pressed;
    visuals.widgets.open.weak_bg_fill = c.surface_pressed;

    visuals
}