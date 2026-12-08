use bevy_egui::egui;
use strum_macros;

macro_rules! icon_image {
    ($file:literal) => {
        egui::include_image!(concat!("../../../assets/icons/", $file))
    };
}

#[derive(Clone, Copy, strum_macros::AsRefStr)]
pub enum Icon {
    Views,
    Sheets,
    Settings,
    
    Properties,
    Console,
    Explorer,
    Viewport,
    Assets,

    PropertiesGraphic,
    PropertiesExport,
    PropertiesMaterial,
    PropertiesModifiers,
    PropertiesSpatial,
    PropertiesParameters,
    PropertiesCollaboration,
    PropertiesInformation,
    PropertiesViews,

    ExplorerAssets,
    ExplorerViews,
    ExplorerSheet,
    ExplorerSchedules,
    ExplorerGroups,
}

impl Icon {
    pub fn image(self, size: f32) -> egui::Image<'static> {
        let source = match self {
            Self::Views => icon_image!("views.svg"),
            Self::Sheets => icon_image!("sheets.svg"),
            Self::Settings => icon_image!("settings.svg"),

            Self::Properties => icon_image!("panel/properties.svg"),
            Self::Console => icon_image!("panel/console.svg"),
            Self::Explorer => icon_image!("panel/explorer.svg"),
            Self::Viewport => icon_image!("panel/viewport.svg"),
            Self::Assets => icon_image!("panel/assets.svg"),


            Self::PropertiesGraphic => icon_image!("panel/properties/graphic.svg"),
            Self::PropertiesExport => icon_image!("panel/properties/export.svg"),
            Self::PropertiesMaterial => icon_image!("panel/properties/material.svg"),
            Self::PropertiesModifiers => icon_image!("panel/properties/modifiers.svg"),
            Self::PropertiesSpatial => icon_image!("panel/properties/spatial.svg"),
            Self::PropertiesParameters => icon_image!("panel/properties/parameters.svg"),
            Self::PropertiesCollaboration => icon_image!("panel/properties/collaboration.svg"),
            Self::PropertiesInformation => icon_image!("panel/properties/information.svg"),
            Self::PropertiesViews => icon_image!("panel/properties/views.svg"),

            Self::ExplorerAssets => icon_image!("panel/explorer/assets.svg"),
            Self::ExplorerViews => icon_image!("panel/explorer/views.svg"),
            Self::ExplorerSheet => icon_image!("panel/explorer/sheet.svg"),
            Self::ExplorerSchedules => icon_image!("panel/explorer/schedules.svg"),
            Self::ExplorerGroups => icon_image!("panel/explorer/groups.svg"),
        };

        egui::Image::new(source).fit_to_exact_size(egui::Vec2::splat(size))
    }
}