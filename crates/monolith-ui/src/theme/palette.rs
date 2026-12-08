use bevy_egui::egui::{Color32, Theme};

#[derive(Clone, Copy, Debug)]
pub struct AppColors {
    pub canvas: Color32, // background most
    pub surface: Color32, // surface of panels
    pub surface_subtle: Color32, // the small dark color accent of panels
    pub text: Color32,
    pub muted_text: Color32,
    pub border: Color32,
    pub surface_hover: Color32,
    pub surface_pressed: Color32,
    pub accent: Color32,
    pub on_accent: Color32,
}

impl AppColors {
    pub fn for_theme(theme: Theme) -> Self {
        match theme {
            Theme::Dark => Self {
                canvas: Color32::from_hex("#181818").unwrap(),
                surface: Color32::from_hex("#282828").unwrap(),
                surface_subtle: Color32::from_hex("#1F1F1F").unwrap(),
                text: Color32::from_hex("#E6E8EB").unwrap(),
                muted_text: Color32::from_hex("#AAAFB7").unwrap(),
                border: Color32::from_hex("#50545C").unwrap(),
                surface_hover: Color32::from_hex("#383C43").unwrap(),
                surface_pressed: Color32::from_hex("#282828").unwrap(),
                accent: Color32::from_hex("#62A0FF").unwrap(),
                on_accent: Color32::from_hex("#0F1825").unwrap(),
            },
            Theme::Light => Self {
                canvas: Color32::from_hex("#F0F2F5").unwrap(),
                surface: Color32::from_hex("#FFFFFF").unwrap(),
                surface_subtle: Color32::from_hex("#F6F7F9").unwrap(),
                text: Color32::from_hex("#1E2228").unwrap(),
                muted_text: Color32::from_hex("#5F6773").unwrap(),
                border: Color32::from_hex("#C6CCD4").unwrap(),
                surface_hover: Color32::from_hex("#E4E9F0").unwrap(),
                surface_pressed: Color32::from_hex("#CDD8E6").unwrap(),
                accent: Color32::from_hex("#1B5BB6").unwrap(),
                on_accent: Color32::from_hex("#FFFFFF").unwrap(),
            },
        }
    }
}