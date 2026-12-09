use bevy::prelude::*;

use bevy_egui::{EguiContexts, egui, EguiGlobalSettings, EguiTextureHandle, PrimaryEguiContext};

use bevy::{
    camera::RenderTarget,
    render::render_resource::{Extent3d, TextureFormat},
};

use egui_tiles::{Container, Tile, Tiles, Tree};
use egui_extras;

use crate::{dock::{Dock, DockBehavior, ViewportImage}, panes::PaneKind};
use crate::theme::{self, ThemeSettings};

struct ViewportTarget {
    camera: Entity,
    image: Handle<Image>,
    texture: egui::TextureId,
    pane_size: Option<egui::Vec2>
}

fn create_viewport(
    commands: &mut Commands,
    images: &mut Assets<Image>,
    contexts: &mut EguiContexts
) -> ViewportTarget {
    

    let image = images.add(Image::new_target_texture(
        512,
        512,
        TextureFormat::Bgra8UnormSrgb,
        None,
    ));

    let camera = commands.spawn((
        Camera3d::default(),
        Camera {
            order: -1,
            clear_color: ClearColorConfig::Custom(Color::srgb(0.08, 0.08, 0.10)),

            ..default()
        },
        RenderTarget::Image(image.clone().into()),
        Transform::from_xyz(4.0, 3.0, 6.0).looking_at(Vec3::ZERO, Vec3::Y),
    )).id();

    let texture = contexts.add_image(EguiTextureHandle::Weak((image.id())));

    ViewportTarget {
        camera,
        image,
        texture,
        pane_size: None,
    }
}

pub fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut egui_settings: ResMut<EguiGlobalSettings>,
) {
    egui_settings.auto_create_primary_context = false;
    commands.spawn((Camera2d, PrimaryEguiContext));


    let mut tiles = Tiles::default();

    let viewport = tiles.insert_pane(PaneKind::Viewport);
    let properties = tiles.insert_pane(PaneKind::Properties);
    let explorer = tiles.insert_pane(PaneKind::Explorer);

    let left = tiles.insert_tab_tile(vec![properties]);
    let center = tiles.insert_tab_tile(vec![viewport]);
    let right = tiles.insert_tab_tile(vec![explorer]);
    let root = tiles.insert_horizontal_tile(vec![left, center, right]);


    if let Some(Tile::Container(Container::Linear(row))) = tiles.get_mut(root) {
        row.shares.set_share(left, 15.0);
        row.shares.set_share(center, 70.0);
        row.shares.set_share(right, 15.0);
    }


    commands.insert_resource(Dock(Tree::new("monolith", root, tiles)));
}


pub fn draw_ui(
    mut contexts: EguiContexts,
    mut dock: ResMut<Dock>,
    viewport: Res<ViewportImage>,
    mut images: ResMut<Assets<Image>>,
    theme: ResMut<ThemeSettings>
) -> Result {
    let texture = contexts.add_image(EguiTextureHandle::Strong(viewport.0.clone()));

    let ctx = contexts.ctx_mut()?;
    egui_extras::install_image_loaders(ctx);

    let colors = theme::apply(ctx, theme.mode);

    let mut behavior = DockBehavior {
        texture,
        viewport_size: None,
        colors
    };

    let mut root_ui = egui::Ui::new(
        ctx.clone(),
        "monolith_root".into(),
        egui::UiBuilder::new()  
            .layer_id(egui::LayerId::background())
            .max_rect(ctx.viewport_rect()),
    );

    egui::CentralPanel::default()
        .frame(
            egui::Frame::NONE
                .fill(colors.canvas)
                .inner_margin(egui::Margin::same(6)),
        )
        .show(&mut root_ui, |ui| {
            dock.0.ui(&mut behavior, ui);
        });

    // Match the render resolution to the pane's physical pixel size.
    if let Some(size) = behavior.viewport_size {
        let scale = ctx.pixels_per_point();

        let target_size = Extent3d {
            width: (size.x * scale).round().max(1.0) as u32,
            height: (size.y * scale).round().max(1.0) as u32,
            depth_or_array_layers: 1,
        };

        if let Some(mut image) = images.get_mut(&viewport.0) {
            if image.texture_descriptor.size != target_size {
                image.resize(target_size);
            }
        }
    }

    Ok(())
}
