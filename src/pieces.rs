//! The 32 pieces of the atelier set, turned and assembled from shared meshes.

use bevy::image::{ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;

use crate::board::square_center;
use crate::chess::{Color as PieceColor, Kind, Piece, Square};
use crate::geometry::{
    bishop_profile, chamfered_silhouette, ear_outline, king_profile, knight_base_profile,
    knight_outline, lathe, pawn_profile, queen_profile, rook_profile,
};

#[derive(Clone, Copy)]
enum PartMaterial {
    Main,
    Accent,
}

struct Part {
    mesh: Handle<Mesh>,
    material: PartMaterial,
    transform: Transform,
}

#[derive(Resource)]
pub struct PieceAssets {
    pub light: Handle<StandardMaterial>,
    pub dark: Handle<StandardMaterial>,
    pub accent: Handle<StandardMaterial>,
    meshes: PieceMeshes,
}

struct PieceMeshes {
    pawn: Handle<Mesh>,
    rook: Handle<Mesh>,
    bishop: Handle<Mesh>,
    queen: Handle<Mesh>,
    king: Handle<Mesh>,
    knight_base: Handle<Mesh>,
    knight_head: Handle<Mesh>,
    merlon: Handle<Mesh>,
    pearl: Handle<Mesh>,
    bead: Handle<Mesh>,
    cross: Handle<Mesh>,
    eye: Handle<Mesh>,
    ear: Handle<Mesh>,
}

#[allow(dead_code)]
#[derive(Component, Clone, Copy, Debug)]
pub struct PieceVisual {
    pub color: PieceColor,
    pub kind: Kind,
    pub square: Square,
}

pub struct PiecesPlugin;

impl Plugin for PiecesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_piece_assets);
    }
}

pub fn setup_piece_assets(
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
    let light_texture: Handle<Image> = load_mipped("textures/wood_piece_light.dds");
    let dark_texture: Handle<Image> = load_mipped("textures/wood_piece_dark.dds");

    let light = materials.add(StandardMaterial {
        base_color: Color::srgb(0.96, 0.92, 0.84),
        base_color_texture: Some(light_texture),
        perceptual_roughness: 0.37,
        metallic: 0.0,
        reflectance: 0.50,
        clearcoat: 0.24,
        clearcoat_perceptual_roughness: 0.28,
        ..default()
    });
    let dark = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: Some(dark_texture),
        perceptual_roughness: 0.35,
        metallic: 0.0,
        reflectance: 0.48,
        clearcoat: 0.26,
        clearcoat_perceptual_roughness: 0.26,
        ..default()
    });
    let accent = materials.add(StandardMaterial {
        base_color: Color::srgb(0.10, 0.065, 0.045),
        perceptual_roughness: 0.32,
        metallic: 0.0,
        clearcoat: 0.2,
        ..default()
    });

    let meshes = PieceMeshes {
        pawn: meshes.add(lathe(&pawn_profile(), 64)),
        rook: meshes.add(lathe(&rook_profile(), 64)),
        bishop: meshes.add(lathe(&bishop_profile(), 64)),
        queen: meshes.add(lathe(&queen_profile(), 64)),
        king: meshes.add(lathe(&king_profile(), 64)),
        knight_base: meshes.add(lathe(&knight_base_profile(), 64)),
        knight_head: meshes.add(chamfered_silhouette(&knight_outline(), 0.30, 0.84, 0.17)),
        merlon: meshes.add(Cuboid::new(0.078, 0.095, 0.045)),
        pearl: meshes.add(Sphere::new(0.031).mesh().uv(20, 12)),
        bead: meshes.add(Sphere::new(0.050).mesh().uv(24, 14)),
        cross: meshes.add(Capsule3d::new(0.031, 0.15)),
        eye: meshes.add(Sphere::new(0.017).mesh().uv(12, 8)),
        ear: meshes.add(chamfered_silhouette(&ear_outline(), 0.22, 0.78, 0.18)),
    };

    commands.insert_resource(PieceAssets {
        light,
        dark,
        accent,
        meshes,
    });
}

pub fn spawn_piece(
    commands: &mut Commands,
    assets: &PieceAssets,
    piece: Piece,
    square: Square,
) -> Entity {
    let material = match piece.color {
        PieceColor::White => assets.light.clone(),
        PieceColor::Black => assets.dark.clone(),
    };
    let mut transform = Transform::from_translation(square_center(square) + Vec3::Y * 0.002);
    if piece.kind == Kind::Knight {
        // Knights face outward, like a display set, so their silhouettes read
        // beautifully from the player's side of the board.
        transform.rotation = Quat::from_rotation_y(if square.file() < 4 {
            std::f32::consts::PI
        } else {
            0.0
        });
    }
    let name = format!(
        "{} {} {}",
        piece.color.name(),
        match piece.kind {
            Kind::Pawn => "Pawn",
            Kind::Knight => "Knight",
            Kind::Bishop => "Bishop",
            Kind::Rook => "Rook",
            Kind::Queen => "Queen",
            Kind::King => "King",
        },
        square.name()
    );

    let parts = piece_parts(piece.kind, &assets.meshes);
    let entity = commands
        .spawn((
            Name::new(name),
            PieceVisual {
                color: piece.color,
                kind: piece.kind,
                square,
            },
            transform,
            Visibility::default(),
        ))
        .id();
    commands.entity(entity).with_children(|parent| {
        for part in parts {
            let material = match part.material {
                PartMaterial::Main => material.clone(),
                PartMaterial::Accent => assets.accent.clone(),
            };
            parent.spawn((Mesh3d(part.mesh), MeshMaterial3d(material), part.transform));
        }
    });
    entity
}

fn piece_parts(kind: Kind, meshes: &PieceMeshes) -> Vec<Part> {
    let body = |mesh: &Handle<Mesh>| Part {
        mesh: mesh.clone(),
        material: PartMaterial::Main,
        transform: Transform::default(),
    };
    match kind {
        Kind::Pawn => vec![body(&meshes.pawn)],
        Kind::Bishop => {
            let parts = vec![
                body(&meshes.bishop),
                Part {
                    mesh: meshes.bead.clone(),
                    material: PartMaterial::Main,
                    transform: Transform::from_xyz(0.0, 0.99, 0.0).with_scale(Vec3::splat(0.62)),
                },
            ];
            parts
        }
        Kind::Rook => {
            let mut parts = vec![body(&meshes.rook)];
            for i in 0..6 {
                let angle = i as f32 * std::f32::consts::TAU / 6.0;
                let radius = 0.142;
                parts.push(Part {
                    mesh: meshes.merlon.clone(),
                    material: PartMaterial::Main,
                    transform: Transform::from_xyz(
                        angle.sin() * radius,
                        0.832,
                        angle.cos() * radius,
                    )
                    .with_rotation(Quat::from_rotation_y(-angle))
                    .with_scale(Vec3::new(1.05, 1.15, 1.0)),
                });
            }
            parts
        }
        Kind::Knight => {
            let mut parts = vec![
                body(&meshes.knight_base),
                Part {
                    mesh: meshes.knight_head.clone(),
                    material: PartMaterial::Main,
                    transform: Transform::default(),
                },
                Part {
                    mesh: meshes.ear.clone(),
                    material: PartMaterial::Main,
                    transform: Transform::from_xyz(-0.048, 0.795, 0.075)
                        .with_rotation(Quat::from_euler(EulerRot::XYZ, 0.35, -0.15, 0.22))
                        .with_scale(Vec3::new(1.0, 1.05, 0.9)),
                },
                Part {
                    mesh: meshes.ear.clone(),
                    material: PartMaterial::Main,
                    transform: Transform::from_xyz(0.036, 0.805, -0.045)
                        .with_rotation(Quat::from_euler(EulerRot::XYZ, -0.30, 0.10, -0.14))
                        .with_scale(Vec3::new(0.92, 1.0, 0.9)),
                },
            ];
            for z in [-1.0f32, 1.0] {
                parts.push(Part {
                    mesh: meshes.eye.clone(),
                    material: PartMaterial::Accent,
                    transform: Transform::from_xyz(0.155, 0.74, z * 0.151)
                        .with_scale(Vec3::new(1.5, 0.8, 0.30))
                        .with_rotation(Quat::from_rotation_z(-0.2)),
                });
                parts.push(Part {
                    mesh: meshes.eye.clone(),
                    material: PartMaterial::Accent,
                    transform: Transform::from_xyz(0.39, 0.475, z * 0.151)
                        .with_scale(Vec3::new(0.65, 0.45, 0.25)),
                });
            }
            parts
        }
        Kind::Queen => {
            let mut parts = vec![body(&meshes.queen)];
            for i in 0..9 {
                let angle = i as f32 * std::f32::consts::TAU / 9.0;
                let radius = 0.142;
                parts.push(Part {
                    mesh: meshes.pearl.clone(),
                    material: PartMaterial::Main,
                    transform: Transform::from_xyz(
                        angle.sin() * radius,
                        1.022,
                        angle.cos() * radius,
                    ),
                });
            }
            parts.push(Part {
                mesh: meshes.bead.clone(),
                material: PartMaterial::Main,
                transform: Transform::from_xyz(0.0, 1.065, 0.0)
                    .with_scale(Vec3::new(0.85, 0.9, 0.85)),
            });
            parts
        }
        Kind::King => {
            let mut parts = vec![body(&meshes.king)];
            parts.push(Part {
                mesh: meshes.bead.clone(),
                material: PartMaterial::Main,
                transform: Transform::from_xyz(0.0, 1.115, 0.0)
                    .with_scale(Vec3::new(0.7, 0.5, 0.7)),
            });
            parts.push(Part {
                mesh: meshes.cross.clone(),
                material: PartMaterial::Main,
                transform: Transform::from_xyz(0.0, 1.235, 0.0),
            });
            parts.push(Part {
                mesh: meshes.cross.clone(),
                material: PartMaterial::Main,
                transform: Transform::from_xyz(0.0, 1.255, 0.0)
                    .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))
                    .with_scale(Vec3::new(0.88, 0.9, 0.88)),
            });
            parts
        }
    }
}
