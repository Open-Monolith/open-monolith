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
    Settings
}

impl Icon {
    pub fn image(self, size: f32) -> egui::Image<'static> {
        let source = match self {
            Self::Views => icon_image!("views.svg"),
            Self::Sheets => icon_image!("sheets.svg"),
            Self::Settings => icon_image!("settings.svg"),
        };

        egui::Image::new(source).fit_to_exact_size(egui::Vec2::splat(size))
    }
}