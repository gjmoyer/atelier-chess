//! Light is the quiet luxury of this scene: a warm sun, two cool fills, and
//! crisp, grounded shadows.

use bevy::light::CascadeShadowConfigBuilder;
use bevy::prelude::*;

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(GlobalAmbientLight {
            color: Color::srgb(0.72, 0.66, 0.57),
            brightness: 250.0,
            ..default()
        })
        .add_systems(Startup, setup_lights);
    }
}

fn setup_lights(mut commands: Commands) {
    commands.spawn((
        Name::new("Key Light"),
        DirectionalLight {
            illuminance: 3_800.0,
            color: Color::srgb(1.0, 0.89, 0.74),
            shadow_maps_enabled: true,
            shadow_depth_bias: 0.05,
            shadow_normal_bias: 2.2,
            ..default()
        },
        Transform::from_xyz(-4.0, 10.0, 8.0).looking_at(Vec3::new(0.0, 0.35, 0.0), Vec3::Y),
        CascadeShadowConfigBuilder {
            first_cascade_far_bound: 4.0,
            maximum_distance: 22.0,
            num_cascades: 3,
            ..default()
        }
        .build(),
    ));

    commands.spawn((
        Name::new("Cool Fill"),
        DirectionalLight {
            illuminance: 700.0,
            color: Color::srgb(0.66, 0.77, 0.94),
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(6.5, 5.0, 3.0).looking_at(Vec3::new(0.0, 0.5, 0.0), Vec3::Y),
    ));

    // A wide, soft key from the front-left keeps the dark pieces alive.
    commands.spawn((
        Name::new("Front Softbox"),
        PointLight {
            intensity: 1_500_000.0,
            range: 30.0,
            color: Color::srgb(1.0, 0.88, 0.74),
            shadow_maps_enabled: false,
            radius: 1.0,
            ..default()
        },
        Transform::from_xyz(-3.0, 5.0, 8.5),
    ));

    commands.spawn((
        Name::new("Top Softbox"),
        PointLight {
            intensity: 700_000.0,
            range: 24.0,
            color: Color::srgb(0.90, 0.87, 0.80),
            shadow_maps_enabled: false,
            radius: 1.2,
            ..default()
        },
        Transform::from_xyz(4.5, 9.0, 2.5),
    ));

    commands.spawn((
        Name::new("Right Front Fill"),
        PointLight {
            intensity: 700_000.0,
            range: 26.0,
            color: Color::srgb(0.90, 0.88, 0.80),
            shadow_maps_enabled: false,
            radius: 1.0,
            ..default()
        },
        Transform::from_xyz(5.5, 4.0, 7.5),
    ));

    commands.spawn((
        Name::new("Rim Light"),
        SpotLight {
            intensity: 2_000_000.0,
            range: 30.0,
            color: Color::srgb(1.0, 0.74, 0.48),
            inner_angle: 0.5,
            outer_angle: 0.95,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(0.0, 6.0, -8.0).looking_at(Vec3::new(0.0, 0.4, 0.0), Vec3::Y),
    ));
}
