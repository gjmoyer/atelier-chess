//! The display camera: a cinematic view that can be orbited all the way
//! overhead, with velvet-smooth emphasis.

use bevy::core_pipeline::bloom::{Bloom, BloomCompositeMode};
use bevy::core_pipeline::tonemapping::{DebandDither, Tonemapping};
use bevy::input::mouse::MouseWheel;
use bevy::prelude::*;

use crate::chess::Color as ChessColor;
use crate::input::PointerState;

pub const CLASSIC_PITCH: f32 = 0.445; // ~25.5 degrees
pub const OVERHEAD_PITCH: f32 = 1.50; // ~86 degrees
pub const CLASSIC_DISTANCE: f32 = 16.6;
pub const OVERHEAD_DISTANCE: f32 = 18.8;

#[derive(Component)]
pub struct MainCamera;

#[derive(Resource)]
pub struct CameraRig {
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
    pub target_yaw: f32,
    pub target_pitch: f32,
    pub target_distance: f32,
    pub side: ChessColor,
}

impl Default for CameraRig {
    fn default() -> Self {
        Self {
            yaw: 0.015,
            pitch: 0.345,
            distance: 19.1,
            target_yaw: 0.0,
            target_pitch: CLASSIC_PITCH,
            target_distance: CLASSIC_DISTANCE,
            side: ChessColor::White,
        }
    }
}

impl CameraRig {
    pub fn set_side(&mut self, side: ChessColor) {
        self.side = side;
        self.target_yaw = match side {
            ChessColor::White => 0.0,
            ChessColor::Black => std::f32::consts::PI,
        };
    }

    pub fn is_overhead(&self) -> bool {
        self.target_pitch > 1.1
    }

    pub fn set_overhead(&mut self, overhead: bool) {
        if overhead {
            self.target_pitch = OVERHEAD_PITCH;
            self.target_distance = OVERHEAD_DISTANCE;
        } else {
            self.target_pitch = CLASSIC_PITCH;
            self.target_distance = CLASSIC_DISTANCE;
        }
    }

    pub fn toggle_view(&mut self) {
        self.set_overhead(!self.is_overhead());
    }
}

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CameraRig>()
            .add_systems(Startup, spawn_camera)
            .add_systems(Update, (drive_camera, settle_camera).chain());
    }
}

fn spawn_camera(mut commands: Commands, rig: Res<CameraRig>) {
    let position = orbit_position(rig.yaw, rig.pitch, rig.distance);
    commands.spawn((
        Name::new("Atelier Camera"),
        MainCamera,
        IsDefaultUiCamera,
        Camera3d::default(),
        Camera {
            order: 1,
            hdr: true,
            clear_color: ClearColorConfig::Custom(Color::srgb(0.06, 0.05, 0.04)),
            ..default()
        },
        Projection::Perspective(PerspectiveProjection {
            fov: 32.0_f32.to_radians(),
            near: 0.05,
            far: 260.0,
            ..default()
        }),
        Transform::from_translation(position).looking_at(camera_target(rig.pitch), Vec3::Y),
        Tonemapping::TonyMcMapface,
        DebandDither::Enabled,
        Bloom {
            intensity: 0.12,
            low_frequency_boost: 0.25,
            high_pass_frequency: 1.0,
            composite_mode: BloomCompositeMode::EnergyConserving,
            ..Bloom::NATURAL
        },
        Msaa::Sample4,
    ));
}

fn camera_target(pitch: f32) -> Vec3 {
    let t = ((pitch - CLASSIC_PITCH) / (OVERHEAD_PITCH - CLASSIC_PITCH)).clamp(0.0, 1.0);
    let eased = t * t * (3.0 - 2.0 * t);
    Vec3::new(0.0, -0.16 + 0.78 * eased, 0.0)
}

fn orbit_position(yaw: f32, pitch: f32, distance: f32) -> Vec3 {
    camera_target(pitch)
        + Vec3::new(
            yaw.sin() * pitch.cos() * distance,
            pitch.sin() * distance,
            yaw.cos() * pitch.cos() * distance,
        )
}

fn drive_camera(
    pointer: Res<PointerState>,
    keys: Res<ButtonInput<KeyCode>>,
    mut wheel: EventReader<MouseWheel>,
    mut rig: ResMut<CameraRig>,
) {
    if pointer.left_pressed && pointer.active && pointer.dragging {
        rig.target_yaw -= pointer.delta.x * 0.0052;
        rig.target_pitch = (rig.target_pitch - pointer.delta.y * 0.0038).clamp(0.30, 1.545);
    }

    for event in wheel.read() {
        if !pointer.over_ui {
            rig.target_distance = (rig.target_distance - event.y * 0.55).clamp(9.2, 19.0);
        }
    }

    if keys.just_pressed(KeyCode::KeyV) {
        rig.toggle_view();
    }
}

fn settle_camera(
    time: Res<Time>,
    atmosphere: Option<Res<crate::backdrop::Atmosphere>>,
    mut rig: ResMut<CameraRig>,
    mut camera: Single<&mut Transform, With<MainCamera>>,
) {
    let dt = time.delta_secs();
    let follow = 1.0 - (-dt * 8.5).exp();
    let yaw_delta = wrap_angle(rig.target_yaw - rig.yaw);
    rig.yaw += yaw_delta * follow;
    rig.pitch += (rig.target_pitch - rig.pitch) * (1.0 - (-dt * 7.0).exp());
    rig.distance += (rig.target_distance - rig.distance) * (1.0 - (-dt * 4.2).exp());

    // The idle "breathing" follows the ambient-motion setting: motion off
    // settles the camera completely still.
    let motion = atmosphere.map(|a| a.motion_blend).unwrap_or(1.0);
    let idle = time.elapsed_secs();
    let breathe_yaw = (idle * 0.063).sin() * 0.0018 * motion;
    let breathe_pitch = (idle * 0.051 + 0.7).sin() * 0.0012 * motion;
    let position = orbit_position(
        rig.yaw + breathe_yaw,
        rig.pitch + breathe_pitch,
        rig.distance,
    );
    camera.translation = position;
    camera.look_at(camera_target(rig.pitch), Vec3::Y);
}

fn wrap_angle(mut angle: f32) -> f32 {
    while angle > std::f32::consts::PI {
        angle -= std::f32::consts::TAU;
    }
    while angle < -std::f32::consts::PI {
        angle += std::f32::consts::TAU;
    }
    angle
}
