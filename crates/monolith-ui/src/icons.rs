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
}

impl Icon {
    pub fn image(self, size: f32) -> egui::Image<'static> {
        let source = match self {
            Self::Views => icon_image!("views.svg"),
            Self::Sheets => icon_image!("sheets.svg"),
            Self::Settings => icon_image!("settings.svg"),

            Self::Properties => icon_image!("panel_icons/properties.svg"),
            Self::Console => icon_image!("panel_icons/console.svg"),
            Self::Explorer => icon_image!("panel_icons/explorer.svg"),
            Self::Viewport => icon_image!("panel_icons/viewport.svg"),
            Self::Assets => icon_image!("panel_icons/assets.svg"),


            Self::PropertiesGraphic => icon_image!("panel_icons/properties_icons/graphic.svg"),
            Self::PropertiesExport => icon_image!("panel_icons/properties_icons/export.svg"),
            Self::PropertiesMaterial => icon_image!("panel_icons/properties_icons/material.svg"),
            Self::PropertiesModifiers => icon_image!("panel_icons/properties_icons/modifiers.svg"),
            Self::PropertiesSpatial => icon_image!("panel_icons/properties_icons/spatial.svg"),
            Self::PropertiesParameters => icon_image!("panel_icons/properties_icons/parameters.svg"),
        };

        egui::Image::new(source).fit_to_exact_size(egui::Vec2::splat(size))
    }
}