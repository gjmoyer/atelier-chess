//! Real-time painted backdrops and the atmosphere settings they respond to.
//!
//! The sky is a giant inward-facing dome using a custom unlit material. This
//! keeps the atmosphere inside the same camera as the board, which avoids the
//! fragile compositing that layered cameras can produce during camera moves.

use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::pbr::MaterialPlugin;
use bevy::prelude::*;
use bevy::reflect::TypePath;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;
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
        name: "Cherry Blossom",
        short: "Sakura",
        caption: "A sakura in bloom, petals on the wind",
        thumbnail: "scenes/sakura.png",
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

// The fields are read by the WESL shader, not by Rust, and Bevy's
// `ShaderType` derive emits per-field `check` helpers that Rust sees as
// dead code; the targeted allow is contained to this one struct.
#[allow(dead_code)]
mod settings_data {
    use bevy::render::render_resource::ShaderType;

    #[derive(Clone, Copy, Debug, Default, ShaderType)]
    pub struct BackdropSettings {
        pub time: f32,
        pub aspect: f32,
        pub scene: f32,
        pub previous_scene: f32,
        pub transition: f32,
        pub motion: f32,
        pub vignette: f32,
        pub gust: f32,
    }
}

pub use settings_data::BackdropSettings;

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct SkyMaterial {
    #[uniform(0)]
    pub settings: BackdropSettings,
}

impl Material for SkyMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/sky.wesl".into()
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }
}

#[derive(Resource, Clone)]
struct SkyMaterialHandle(Handle<SkyMaterial>);

pub struct BackdropPlugin;

impl Plugin for BackdropPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<SkyMaterial>::default())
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

/// Index of the Cherry Blossom scene in `SCENES`.
const SAKURA_SCENE: usize = 4;

/// Canopy cluster centres/radii, mirroring `sakura_canopy` in `sky.wesl`.
/// Keep in sync with the shader cluster table.
const SAKURA_CLUSTERS: [(f32, f32, f32); 37] = [
    (0.16, 0.32, 0.08),
    (0.24, 0.24, 0.10),
    (0.32, 0.17, 0.11),
    (0.40, 0.23, 0.10),
    (0.48, 0.13, 0.12),
    (0.56, 0.20, 0.11),
    (0.64, 0.10, 0.12),
    (0.72, 0.17, 0.12),
    (0.80, 0.09, 0.12),
    (0.88, 0.15, 0.12),
    (0.96, 0.07, 0.12),
    (1.04, 0.13, 0.12),
    (1.12, 0.06, 0.11),
    (1.20, 0.12, 0.12),
    (1.28, 0.08, 0.11),
    (1.36, 0.14, 0.11),
    (1.44, 0.10, 0.10),
    (1.51, 0.20, 0.09),
    (1.55, 0.31, 0.07),
    (1.44, 0.34, 0.09),
    (1.34, 0.27, 0.10),
    (1.24, 0.31, 0.10),
    (1.14, 0.27, 0.10),
    (1.04, 0.31, 0.10),
    (0.94, 0.28, 0.10),
    (0.84, 0.32, 0.10),
    (0.74, 0.29, 0.10),
    (0.64, 0.35, 0.10),
    (0.54, 0.31, 0.10),
    (0.44, 0.35, 0.09),
    (0.34, 0.31, 0.09),
    (0.24, 0.36, 0.08),
    (0.14, 0.28, 0.07),
    (1.18, 0.19, 0.09),
    (0.58, 0.25, 0.09),
    (0.98, 0.20, 0.09),
    (1.38, 0.20, 0.08),
];

/// Bezier branches as `(start, control, end, radius_start, radius_end)`,
/// mirroring `sakura_tree` in `sky.wesl`. Keep in sync with the shader.
type SakuraBranch = ((f32, f32), (f32, f32), (f32, f32), f32, f32);

const SAKURA_BRANCHES: [SakuraBranch; 31] = [
    ((1.44, 1.08), (1.40, 0.88), (1.27, 0.68), 0.085, 0.052),
    ((1.27, 0.68), (1.20, 0.55), (1.06, 0.43), 0.052, 0.027),
    ((1.06, 0.43), (0.92, 0.32), (0.70, 0.26), 0.025, 0.010),
    ((0.70, 0.26), (0.56, 0.22), (0.40, 0.24), 0.010, 0.0035),
    ((0.82, 0.30), (0.80, 0.20), (0.66, 0.11), 0.014, 0.004),
    ((0.66, 0.11), (0.60, 0.18), (0.54, 0.06), 0.004, 0.0018),
    ((0.66, 0.11), (0.82, 0.06), (0.98, 0.09), 0.004, 0.0018),
    ((0.98, 0.09), (1.10, 0.07), (1.24, 0.10), 0.0018, 0.0012),
    ((1.06, 0.43), (1.02, 0.25), (0.90, 0.11), 0.013, 0.003),
    ((0.90, 0.11), (0.84, 0.06), (0.74, 0.05), 0.003, 0.0015),
    ((1.06, 0.43), (1.13, 0.28), (1.28, 0.13), 0.012, 0.0025),
    ((1.28, 0.13), (1.38, 0.09), (1.50, 0.10), 0.0025, 0.0012),
    ((1.20, 0.53), (1.35, 0.45), (1.46, 0.32), 0.018, 0.006),
    ((1.46, 0.32), (1.52, 0.25), (1.57, 0.16), 0.006, 0.0018),
    ((1.46, 0.32), (1.38, 0.22), (1.31, 0.16), 0.004, 0.0015),
    ((1.30, 0.65), (1.44, 0.58), (1.56, 0.47), 0.016, 0.0025),
    ((1.06, 0.43), (1.04, 0.55), (1.13, 0.64), 0.012, 0.003),
    ((0.82, 0.30), (0.73, 0.37), (0.62, 0.38), 0.005, 0.0015),
    ((0.62, 0.38), (0.56, 0.33), (0.48, 0.31), 0.002, 0.001),
    ((-0.02, 0.50), (0.10, 0.34), (0.26, 0.30), 0.014, 0.0025),
    ((0.26, 0.30), (0.33, 0.25), (0.40, 0.24), 0.0025, 0.001),
    ((0.54, 0.23), (0.46, 0.16), (0.34, 0.15), 0.003, 0.001),
    ((0.54, 0.23), (0.48, 0.30), (0.38, 0.32), 0.0025, 0.001),
    ((0.66, 0.11), (0.60, 0.18), (0.52, 0.21), 0.002, 0.001),
    ((0.90, 0.11), (0.92, 0.20), (0.88, 0.26), 0.0025, 0.001),
    ((1.13, 0.64), (1.04, 0.62), (0.96, 0.56), 0.004, 0.0015),
    ((0.40, 0.24), (0.28, 0.20), (0.18, 0.22), 0.0025, 0.001),
    ((0.48, 0.24), (0.42, 0.15), (0.30, 0.13), 0.002, 0.001),
    ((0.98, 0.09), (1.06, 0.16), (1.14, 0.20), 0.002, 0.001),
    ((1.28, 0.13), (1.34, 0.22), (1.42, 0.25), 0.002, 0.001),
    ((1.55, 0.16), (1.50, 0.26), (1.46, 0.30), 0.002, 0.001),
];

fn tapered_branch_distance(p: Vec2, a: Vec2, b: Vec2, ra: f32, rb: f32) -> f32 {
    let pa = p - a;
    let ba = b - a;
    let h = (pa.dot(ba) / ba.length_squared().max(0.000001)).clamp(0.0, 1.0);
    (pa - ba * h).length() - ra.lerp(rb, h)
}

fn curved_branch_distance(p: Vec2, a: Vec2, ctrl: Vec2, b: Vec2, ra: f32, rb: f32) -> f32 {
    let mut distance: f32 = 1.0;
    let mut prev = a;
    let mut prev_r = ra;
    for i in 1..=7 {
        let f = i as f32 / 7.0;
        let q = a.lerp(ctrl, f).lerp(ctrl.lerp(b, f), f);
        let r = ra.lerp(rb, f);
        distance = distance.min(tapered_branch_distance(p, prev, q, prev_r, r));
        prev = q;
        prev_r = r;
    }
    distance
}

/// Whether the sky-shader coordinate `p` (see `click_to_sky_p`) falls on the
/// painted sakura: inside a canopy cluster or on a trunk/branch.
fn sakura_hit(p: Vec2) -> bool {
    let in_canopy = SAKURA_CLUSTERS.iter().any(|&(cx, cy, cz)| {
        let q = Vec2::new((p.x - cx) / (cz * 1.30), (p.y - cy) / (cz * 0.78));
        q.length_squared() <= 1.21
    });
    if in_canopy {
        return true;
    }
    SAKURA_BRANCHES.iter().any(|&(a, ctrl, b, ra, rb)| {
        curved_branch_distance(
            p,
            Vec2::new(a.0, a.1),
            Vec2::new(ctrl.0, ctrl.1),
            Vec2::new(b.0, b.1),
            ra,
            rb,
        ) <= 0.008
    })
}

/// Map a pixel-space cursor position to the shader's `p` coordinates
/// (`vec2(uv.x * aspect, uv.y)`), reproducing the fragment shader's
/// lens reconstruction (camera fov 32° vs the shader's 17° half-angle).
fn click_to_sky_p(position: Vec2, window_size: Vec2) -> Vec2 {
    let aspect = window_size.x / window_size.y.max(1.0);
    let k = (16.0f32.to_radians().tan()) / (17.0f32.to_radians().tan());
    let uv = Vec2::new(
        0.5 + (position.x / window_size.x - 0.5) * k,
        0.5 + (position.y / window_size.y - 0.5) * k,
    );
    Vec2::new(uv.x * aspect, uv.y)
}

fn stir_blossoms(
    pointer: Option<Res<crate::input::PointerState>>,
    mut atmosphere: ResMut<Atmosphere>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform), With<crate::camera::MainCamera>>,
    game: Option<Res<crate::game::Game>>,
) {
    let Some(pointer) = pointer else {
        return;
    };
    if !pointer.click_released || !atmosphere.motion || atmosphere.scene != SAKURA_SCENE {
        return;
    }
    let Ok(window) = windows.single() else {
        return;
    };
    let size = Vec2::new(window.width(), window.height());
    if size.x <= 0.0 || size.y <= 0.0 {
        return;
    }

    // A click that lands on the board — its plane, plinth included, or a
    // tall piece rising from it — belongs to the game, whatever part of
    // the painted tree happens to lie behind it.
    if let Ok((camera, camera_transform)) = cameras.single()
        && let Ok(ray) = camera.viewport_to_world(camera_transform, pointer.position)
    {
        let dir = *ray.direction;
        if dir.y.abs() > 1e-6 {
            let distance = (crate::board::SQUARE_Y - ray.origin.y) / dir.y;
            if distance > 0.0 {
                let world = ray.origin + dir * distance;
                if world.x.abs() <= 4.75 && world.z.abs() <= 4.75 {
                    return;
                }
            }
        }
        if let Some(game) = &game
            && crate::game::piece_at_ray(&ray, &game.position).is_some()
        {
            return;
        }
    }

    if sakura_hit(click_to_sky_p(pointer.position, size)) {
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

    if let Some(mut material) = materials.get_mut(&handle.0) {
        material.settings = BackdropSettings {
            time: atmosphere.anim_time,
            aspect,
            scene: atmosphere.scene as f32,
            previous_scene: atmosphere.from_scene as f32,
            transition: atmosphere.transition,
            motion: atmosphere.motion_blend,
            vignette: 0.38,
            gust: atmosphere.gust * atmosphere.motion_blend,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canopy_centre_and_trunk_joint_hit() {
        // Centre of a canopy cluster and the trunk's main fork.
        assert!(sakura_hit(Vec2::new(0.72, 0.17)));
        assert!(sakura_hit(Vec2::new(1.27, 0.68)));
        // A point on the thick lower trunk.
        assert!(sakura_hit(Vec2::new(1.33, 0.80)));
    }

    #[test]
    fn open_sky_and_board_centre_miss() {
        // Bottom-centre sky, mid-frame where the board sits, and a
        // bottom-left corner away from every branch.
        assert!(!sakura_hit(Vec2::new(0.80, 0.85)));
        assert!(!sakura_hit(Vec2::new(0.80, 0.60)));
        assert!(!sakura_hit(Vec2::new(0.20, 0.90)));
    }

    #[test]
    fn pixel_conversion_centres_on_the_window_centre() {
        let p = click_to_sky_p(Vec2::new(800.0, 500.0), Vec2::new(1600.0, 1000.0));
        assert!((p.x - 0.8).abs() < 1e-4);
        assert!((p.y - 0.5).abs() < 1e-4);
        // The window centre is board, not blossom.
        assert!(!sakura_hit(p));
    }
}
