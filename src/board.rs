//! The board itself: a beveled walnut frame, maple and rosewood inlay, a
//! brushed brass line, and a dark stone plinth.

use bevy::image::{ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor};
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::math::Affine2;
use bevy::prelude::*;

use crate::chess::Square;
use crate::geometry::{ExtrudeUp, extrude_outline, rounded_rect};

pub const SQUARE_SIZE: f32 = 0.918;
pub const SQUARE_GAP: f32 = 0.006;
pub const FIELD_SIZE: f32 = SQUARE_SIZE * 8.0 + SQUARE_GAP * 7.0;
pub const BOARD_SIZE: f32 = 8.72;
pub const BOARD_TOP: f32 = 0.46;
pub const SQUARE_Y: f32 = BOARD_TOP + 0.003;
pub const MARKER_Y: f32 = SQUARE_Y + 0.0025;

/// Map a point on the board's top plane to a square, if it is inside one of
/// the playing squares (the narrow inlay gaps are deliberately ignored).
pub fn square_at_world(point: Vec3) -> Option<Square> {
    let step = SQUARE_SIZE + SQUARE_GAP;
    let half = FIELD_SIZE * 0.5;
    if point.x < -half || point.x > half || point.z < -half || point.z > half {
        return None;
    }
    let local_x = point.x + half;
    let local_z = half - point.z;
    let file = (local_x / step).floor() as i32;
    let rank = (local_z / step).floor() as i32;
    if !(0..8).contains(&file) || !(0..8).contains(&rank) {
        return None;
    }
    let within_x = local_x - file as f32 * step;
    let within_z = local_z - rank as f32 * step;
    if within_x > SQUARE_SIZE || within_z > SQUARE_SIZE {
        return None;
    }
    Some(Square::new(file as u8, rank as u8))
}

pub fn square_center(square: Square) -> Vec3 {
    let x =
        -FIELD_SIZE * 0.5 + SQUARE_SIZE * 0.5 + square.file() as f32 * (SQUARE_SIZE + SQUARE_GAP);
    let z =
        FIELD_SIZE * 0.5 - SQUARE_SIZE * 0.5 - square.rank() as f32 * (SQUARE_SIZE + SQUARE_GAP);
    Vec3::new(x, SQUARE_Y, z)
}

pub struct BoardPlugin;

impl Plugin for BoardPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_board);
    }
}

fn spawn_board(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let load_mipped = |path: &'static str| -> Handle<Image> {
        asset_server
            .load_builder()
            .with_settings(|settings: &mut ImageLoaderSettings| {
                settings.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
                    anisotropy_clamp: 8,
                    ..ImageSamplerDescriptor::linear()
                });
            })
            .load(path)
    };
    let maple: Handle<Image> = load_mipped("textures/wood_maple.dds");
    let rosewood: Handle<Image> = load_mipped("textures/wood_rosewood.dds");
    let frame_texture: Handle<Image> = load_mipped("textures/wood_frame.dds");
    let stone: Handle<Image> = load_mipped("textures/stone_dark.dds");
    let shadow: Handle<Image> = asset_server.load("textures/contact_shadow.png");

    let square_material =
        |texture: Handle<Image>, tint: Color, uv: Affine2, rough: f32| StandardMaterial {
            base_color: tint,
            base_color_texture: Some(texture),
            perceptual_roughness: rough,
            metallic: 0.0,
            reflectance: 0.46,
            clearcoat: 0.16,
            clearcoat_perceptual_roughness: 0.28,
            uv_transform: uv,
            ..default()
        };

    let light_variants: Vec<Handle<StandardMaterial>> = (0..5)
        .map(|i| {
            let angle = [0.0f32, 0.0, 0.0, std::f32::consts::FRAC_PI_2, 0.0][i];
            let uv = Affine2::from_scale_angle_translation(
                Vec2::splat(1.05 + i as f32 * 0.045),
                angle,
                Vec2::new(0.13 * i as f32, 0.08 + 0.11 * i as f32),
            );
            materials.add(square_material(
                maple.clone(),
                Color::srgb(0.98, 0.95, 0.88),
                uv,
                0.44,
            ))
        })
        .collect();
    let dark_variants: Vec<Handle<StandardMaterial>> = (0..5)
        .map(|i| {
            let angle = [0.0f32, 0.0, 0.0, 0.0, std::f32::consts::FRAC_PI_2][i];
            let uv = Affine2::from_scale_angle_translation(
                Vec2::splat(1.0 + i as f32 * 0.06),
                angle,
                Vec2::new(0.09 + 0.12 * i as f32, 0.17 * i as f32),
            );
            materials.add(square_material(
                rosewood.clone(),
                Color::srgb(0.72, 0.68, 0.63),
                uv,
                0.37,
            ))
        })
        .collect();

    let frame_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.88, 0.83, 0.77),
        base_color_texture: Some(frame_texture),
        perceptual_roughness: 0.40,
        metallic: 0.0,
        reflectance: 0.55,
        clearcoat: 0.22,
        clearcoat_perceptual_roughness: 0.28,
        uv_transform: Affine2::from_scale_angle_translation(
            Vec2::splat(2.2),
            0.0,
            Vec2::splat(0.08),
        ),
        ..default()
    });

    let plinth_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.82, 0.82, 0.78),
        base_color_texture: Some(stone),
        perceptual_roughness: 0.25,
        metallic: 0.06,
        reflectance: 0.52,
        clearcoat: 0.22,
        clearcoat_perceptual_roughness: 0.28,
        ..default()
    });

    let brass = materials.add(StandardMaterial {
        base_color: Color::srgb(0.80, 0.62, 0.30),
        metallic: 1.0,
        perceptual_roughness: 0.24,
        reflectance: 0.9,
        ..default()
    });

    let contact_shadow = materials.add(StandardMaterial {
        base_color: Color::srgba(0.03, 0.025, 0.02, 0.82),
        base_color_texture: Some(shadow),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        double_sided: true,
        cull_mode: None,
        ..default()
    });

    // Dark stone plinth.
    let plinth_mesh = meshes.add(extrude_outline(
        &rounded_rect(9.42, 9.42, 0.46, 10),
        0.27,
        0.038,
        ExtrudeUp::Y,
    ));
    commands.spawn((
        Name::new("Stone Plinth"),
        Mesh3d(plinth_mesh),
        MeshMaterial3d(plinth_material),
        Transform::from_xyz(0.0, -0.135, 0.0),
    ));

    // Contact shadow floating just below the plinth.
    commands.spawn((
        Name::new("Contact Shadow"),
        Mesh3d(meshes.add(Plane3d::default().mesh().size(12.6, 12.6))),
        MeshMaterial3d(contact_shadow),
        Transform::from_xyz(0.0, -0.278, 0.0),
        NotShadowCaster,
        NotShadowReceiver,
    ));

    // Board body.
    let board_mesh = meshes.add(extrude_outline(
        &rounded_rect(BOARD_SIZE, BOARD_SIZE, 0.34, 9),
        0.46,
        0.055,
        ExtrudeUp::Y,
    ));
    commands.spawn((
        Name::new("Walnut Board"),
        Mesh3d(board_mesh),
        MeshMaterial3d(frame_material),
        Transform::from_xyz(0.0, BOARD_TOP * 0.5, 0.0),
    ));

    let square_mesh = meshes.add(Plane3d::default().mesh().size(SQUARE_SIZE, SQUARE_SIZE));
    for rank in 0..8u8 {
        for file in 0..8u8 {
            let square = Square::new(file, rank);
            let center = square_center(square);
            let material = if square.is_light() {
                light_variants[(file as usize * 3 + rank as usize * 2) % light_variants.len()]
                    .clone()
            } else {
                dark_variants[(file as usize * 5 + rank as usize * 3 + 1) % dark_variants.len()]
                    .clone()
            };
            commands.spawn((
                Name::new(format!("Square {}", square.name())),
                Mesh3d(square_mesh.clone()),
                MeshMaterial3d(material),
                Transform::from_xyz(center.x, SQUARE_Y, center.z),
                NotShadowCaster,
            ));
        }
    }

    // Brass inlay around the playing field.
    let bar_long = FIELD_SIZE + 0.016;
    let bar_mesh_x = meshes.add(Cuboid::new(bar_long, 0.0045, 0.0115));
    let bar_mesh_z = meshes.add(Cuboid::new(0.0115, 0.0045, bar_long));
    let edge = FIELD_SIZE * 0.5 + 0.006;
    for z in [-edge, edge] {
        commands.spawn((
            Name::new("Brass Inlay"),
            Mesh3d(bar_mesh_x.clone()),
            MeshMaterial3d(brass.clone()),
            Transform::from_xyz(0.0, BOARD_TOP + 0.0055, z),
            NotShadowCaster,
        ));
    }
    for x in [-edge, edge] {
        commands.spawn((
            Name::new("Brass Inlay"),
            Mesh3d(bar_mesh_z.clone()),
            MeshMaterial3d(brass.clone()),
            Transform::from_xyz(x, BOARD_TOP + 0.0055, 0.0),
            NotShadowCaster,
        ));
    }

    // A hairline of brass along the plinth's upper edge.
    let rim = meshes.add(extrude_outline(
        &rounded_rect(8.84, 8.84, 0.37, 10),
        0.008,
        0.002,
        ExtrudeUp::Y,
    ));
    commands.spawn((
        Name::new("Plinth Brass Rim"),
        Mesh3d(rim),
        MeshMaterial3d(brass),
        Transform::from_xyz(0.0, 0.003, 0.0),
        NotShadowCaster,
    ));
}
