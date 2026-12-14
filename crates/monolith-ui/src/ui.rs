use bevy::prelude::*;

use bevy_egui::{EguiContexts, egui, EguiGlobalSettings, EguiTextureHandle, PrimaryEguiContext};

use bevy::{
    camera::RenderTarget,
    render::render_resource::{Extent3d, TextureFormat},
};

use egui_tiles::{Container, Tile, TileId, Tiles, Tree};
use egui_extras;

use crate::{dock::{Dock, DockBehavior, ViewportImage}, panes::{self, PaneKind}};
use crate::theme::{self, ThemeSettings};

use std::collections::HashMap;


#[derive(Resource, Default)]
pub struct Viewports(HashMap<TileId, ViewportTarget>);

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

    commands.init_resource::<Viewports>();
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
    mut commands: Commands,
    mut viewports: ResMut<Viewports>,
    mut cameras: Query<&mut Camera>,
    mut images: ResMut<Assets<Image>>,
    theme: Res<ThemeSettings>,
) -> Result {
    let ctx = contexts.ctx_mut()?.clone();
    egui_extras::install_image_loaders(&ctx);
    let colors = theme::apply(&ctx, theme.mode);

    // A pane that draws this pass will report its size again below.
    for target in viewports.0.values_mut() {
        target.pane_size = None;
    }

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
            let mut draw_viewport = |tile_id: TileId, ui: &mut egui::Ui| {
                let target = viewports.0.entry(tile_id).or_insert_with(|| {
                    create_viewport(&mut commands, &mut images, &mut contexts)
                });

                target.pane_size = panes::viewport::draw(ui, target.texture);
            };

            let mut behavior = DockBehavior {
                draw_viewport: &mut draw_viewport,
                colors,
            };

            dock.0.ui(&mut behavior, ui);
        });

    // Remove cameras for tiles that were closed or switched to another pane kind.
    viewports.0.retain(|&tile_id, target| {
        if matches!(dock.0.tiles.get(tile_id), Some(Tile::Pane(PaneKind::Viewport))) {
            true
        } else {
            commands.entity(target.camera).despawn();
            false
        }
    });

    let scale = ctx.pixels_per_point();

    for target in viewports.0.values() {
        let visible = target.pane_size.is_some();

        if let Ok(mut camera) = cameras.get_mut(target.camera) {
            if camera.is_active != visible {
                camera.is_active = visible;
            }
        }

        let Some(size) = target.pane_size else {
            continue;
        };

        let target_size = Extent3d {
            width: (size.x * scale).round().max(1.0) as u32,
            height: (size.y * scale).round().max(1.0) as u32,
            depth_or_array_layers: 1,
        };

        let needs_resize = images
            .get(&target.image)
            .is_some_and(|image| image.texture_descriptor.size != target_size);

        if needs_resize {
            if let Some(mut image) = images.get_mut(&target.image) {
                image.resize(target_size);
            }
        }
    }

    Ok(())
}