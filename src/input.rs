//! A tiny, shared pointer tracker so the camera and the board agree on what
//! counts as a click, a drag, and a UI interaction.

use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::Pressed;
use bevy::window::PrimaryWindow;

#[derive(Resource, Default)]
pub struct PointerState {
    pub position: Vec2,
    pub press_position: Vec2,
    pub delta: Vec2,
    pub left_pressed: bool,
    pub active: bool,
    pub dragging: bool,
    pub click_released: bool,
    pub over_ui: bool,
}

pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PointerState>()
            .add_systems(PreUpdate, track_pointer);
    }
}

fn track_pointer(
    windows: Query<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    interactions: Query<(Option<&Hovered>, Option<&Pressed>), With<Node>>,
    mut pointer: ResMut<PointerState>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    pointer.click_released = false;
    pointer.over_ui = interactions
        .iter()
        .any(|(hovered, pressed)| pressed.is_some() || hovered.is_some_and(|h| h.get()));

    let Some(position) = window.cursor_position() else {
        pointer.left_pressed = false;
        pointer.active = false;
        pointer.dragging = false;
        pointer.delta = Vec2::ZERO;
        return;
    };
    pointer.position = position;

    if mouse.just_pressed(MouseButton::Left) {
        pointer.left_pressed = true;
        pointer.press_position = position;
        pointer.active = !pointer.over_ui;
        pointer.dragging = false;
    }

    pointer.delta = if pointer.left_pressed && pointer.active {
        motion.delta
    } else {
        Vec2::ZERO
    };

    if pointer.left_pressed && pointer.active && position.distance(pointer.press_position) > 6.0 {
        pointer.dragging = true;
    }

    if mouse.just_released(MouseButton::Left) {
        pointer.click_released = pointer.active && !pointer.dragging && !pointer.over_ui;
        pointer.left_pressed = false;
        pointer.active = false;
        pointer.dragging = false;
    }

    if !mouse.pressed(MouseButton::Left) {
        pointer.left_pressed = false;
        if !mouse.just_released(MouseButton::Left) {
            pointer.active = false;
            pointer.dragging = false;
        }
    }

    if !window.focused {
        pointer.left_pressed = false;
        pointer.active = false;
        pointer.dragging = false;
    }
}
