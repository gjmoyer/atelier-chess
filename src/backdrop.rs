//! Real-time painted backdrops and the atmosphere settings they respond to.
//!
//! The sky is a giant inward-facing dome using a custom unlit material. This
//! keeps the atmosphere inside the same camera as the board, which avoids the
//! fragile compositing that layered cameras can produce during camera moves.
#![allow(dead_code)]

use bevy::pbr::{MaterialPlugin, NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;
use bevy::reflect::TypePath;
use bevy::render::render_resource::{AsBindGroup, ShaderRef, ShaderType};
use bevy::window::PrimaryWindow;

use crate::geometry::inverted_sphere;

pub struct SceneDef {
    pub name: &'static str,
    pub short: &'static str,
    pub caption: &'static str,
    pub thumbnail: &'static str,
}

pub const SCENES: [SceneDef; 6] = [
    SceneDef {
        name: "Warm Studio",
        short: "Studio",
        caption: "Soft morning light on plaster",
        thumbnail: "scenes/studio.png",
    },
    SceneDef {
        name: "Alpine Dawn",
        short: "Alpine",
        caption: "Mist drifting over quiet peaks",
        thumbnail: "scenes/alpine.png",
    },
    SceneDef {
        name: "Aurora",
        short: "Aurora",
        caption: "A slow northern sky",
        thumbnail: "scenes/aurora.png",
    },
    SceneDef {
        name: "Moss Garden",
        short: "Moss",
        caption: "Sunlight through the leaves",
        thumbnail: "scenes/moss.png",
    },
    SceneDef {
        name: "Pixel Sakura",
        short: "Pixels",
        caption: "A pixel garden, stirred by a click",
        thumbnail: "scenes/pixel_sakura.png",
    },
    SceneDef {
        name: "Coastal Dusk",
        short: "Coast",
        caption: "The last light on the water",
        thumbnail: "scenes/coast.png",
    },
];

#[derive(Resource)]
pub struct Atmosphere {
    pub scene: usize,
    pub from_scene: usize,
    #[allow(dead_code)]
    pub transition: f32,
    pub anim_time: f32,
    pub motion: bool,
    /// Eased 0..1 follow of `motion`, so pausing and resuming the sky never
    /// snaps. The shader also receives this as its motion amount.
    pub motion_blend: f32,
    /// A decaying 0..1 impulse used by the pixel sakura to shake the canopy
    /// and throw a little flurry of petals loose when the player clicks.
    pub gust: f32,
}

impl Default for Atmosphere {
    fn default() -> Self {
        Self {
            scene: 1,
            from_scene: 1,
            transition: 0.0,
            anim_time: 0.0,
            motion: true,
            motion_blend: 1.0,
            gust: 0.0,
        }
    }
}

impl Atmosphere {
    pub fn set_scene(&mut self, scene: usize) {
        let scene = scene.min(SCENES.len() - 1);
        if scene != self.scene {
            self.from_scene = self.scene;
            self.scene = scene;
            self.transition = 1.0;
        }
    }

    pub fn toggle_motion(&mut self) {
        self.motion = !self.motion;
    }

    pub fn set_motion(&mut self, enabled: bool) {
        self.motion = enabled;
        self.motion_blend = if enabled { 1.0 } else { 0.0 };
    }
}

#[allow(dead_code)]
#[derive(Clone, Copy, Debug, Default, ShaderType)]
pub struct BackdropSettings {
    #[allow(dead_code)]
    pub time: f32,
    #[allow(dead_code)]
    pub aspect: f32,
    #[allow(dead_code)]
    pub scene: f32,
    #[allow(dead_code)]
    pub previous_scene: f32,
    #[allow(dead_code)]
    pub transition: f32,
    #[allow(dead_code)]
    pub motion: f32,
    #[allow(dead_code)]
    pub vignette: f32,
    #[allow(dead_code)]
    pub parallax: f32,
    #[allow(dead_code)]
    pub gust: f32,
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct SkyMaterial {
    #[uniform(0)]
    pub settings: BackdropSettings,
}

impl Material for SkyMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/sky.wgsl".into()
    }
}

#[derive(Resource, Clone)]
struct SkyMaterialHandle(Handle<SkyMaterial>);

pub struct BackdropPlugin;

impl Plugin for BackdropPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<SkyMaterial> {
            prepass_enabled: false,
            shadows_enabled: false,
            ..default()
        })
        .init_resource::<Atmosphere>()
        .add_systems(Startup, setup_sky)
        .add_systems(Update, (stir_blossoms, paint_sky));
    }
}

fn setup_sky(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<SkyMaterial>>,
    atmosphere: Res<Atmosphere>,
) {
    let material = materials.add(SkyMaterial {
        settings: BackdropSettings {
            aspect: 16.0 / 10.0,
            scene: atmosphere.scene as f32,
            previous_scene: atmosphere.from_scene as f32,
            vignette: 0.38,
            ..default()
        },
    });
    commands.insert_resource(SkyMaterialHandle(material.clone()));

    commands.spawn((
        Name::new("Painted Sky"),
        Mesh3d(meshes.add(inverted_sphere(90.0, 96, 48))),
        MeshMaterial3d(material),
        Transform::from_xyz(0.0, 2.0, 0.0),
        NotShadowCaster,
        NotShadowReceiver,
    ));
}

fn stir_blossoms(
    pointer: Option<Res<crate::input::PointerState>>,
    mut atmosphere: ResMut<Atmosphere>,
) {
    let Some(pointer) = pointer else {
        return;
    };
    if pointer.click_released && atmosphere.motion {
        atmosphere.gust = 1.0;
    }
}

fn paint_sky(
    time: Res<Time>,
    mut atmosphere: ResMut<Atmosphere>,
    windows: Query<&Window, With<PrimaryWindow>>,
    handle: Res<SkyMaterialHandle>,
    mut materials: ResMut<Assets<SkyMaterial>>,
) {
    let dt = time.delta_secs();
    let target = if atmosphere.motion { 1.0 } else { 0.0 };
    let ease = 1.0 - (-dt * 3.5).exp();
    atmosphere.motion_blend += (target - atmosphere.motion_blend) * ease;
    if (atmosphere.motion_blend - target).abs() < 0.001 {
        atmosphere.motion_blend = target;
    }
    atmosphere.anim_time += dt * atmosphere.motion_blend;
    atmosphere.gust = (atmosphere.gust - dt * 0.35).max(0.0);
    atmosphere.transition = (atmosphere.transition - dt / 1.15).max(0.0);

    let aspect = windows
        .single()
        .map(|window| window.width() / window.height().max(1.0))
        .unwrap_or(16.0 / 10.0);

    if let Some(material) = materials.get_mut(&handle.0) {
        material.settings = BackdropSettings {
            time: atmosphere.anim_time,
            aspect,
            scene: atmosphere.scene as f32,
            previous_scene: atmosphere.from_scene as f32,
            transition: atmosphere.transition,
            motion: atmosphere.motion_blend,
            vignette: 0.38,
            parallax: 0.0,
            gust: atmosphere.gust * atmosphere.motion_blend,
        };
    }
}
