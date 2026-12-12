//! A tiny, shared pointer tracker so the camera and the board agree on what
//! counts as a click, a drag, and a UI interaction.

use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::{FocusPolicy, Pressed};
use bevy::ui_widgets::Button;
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

#[allow(clippy::type_complexity)]
fn track_pointer(
    windows: Query<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    interactions: Query<
        (
            Option<&Hovered>,
            Option<&Pressed>,
            Has<Button>,
            Option<&FocusPolicy>,
        ),
        With<Node>,
    >,
    mut pointer: ResMut<PointerState>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    pointer.click_released = false;
    pointer.over_ui = interactions
        .iter()
        .any(|(hovered, pressed, is_button, policy)| {
            ui_blocks_pointer(
                hovered,
                pressed,
                is_button || matches!(policy, Some(FocusPolicy::Block)),
            )
        });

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

/// Whether one UI entity should swallow board pointer input. Only
/// *blocking* entities count — buttons and `FocusPolicy::Block` panels —
/// so the full-screen root node (hovered everywhere, blocking nowhere)
/// never blocks play. This mirrors the old focus system's stop-at-first-
/// Block semantics.
fn ui_blocks_pointer(hovered: Option<&Hovered>, pressed: Option<&Pressed>, blocking: bool) -> bool {
    blocking && (pressed.is_some() || hovered.is_some_and(|h| h.get()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pointer_app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<PointerState>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<AccumulatedMouseMotion>()
            .add_systems(PreUpdate, track_pointer);
        let mut window = Window::default();
        window.set_cursor_position(Some(Vec2::new(400.0, 300.0)));
        app.world_mut().spawn((window, PrimaryWindow));
        app
    }

    fn over_ui(app: &App) -> bool {
        app.world().resource::<PointerState>().over_ui
    }

    #[test]
    fn hovered_root_does_not_block_the_board() {
        // The full-screen root reports hovered wherever the cursor is; it
        // is neither a button nor a blocking panel, so play must proceed.
        let mut app = pointer_app();
        app.world_mut().spawn((Node::default(), Hovered(true)));
        app.update();
        assert!(!over_ui(&app));
    }

    #[test]
    fn hovered_button_and_blocking_panel_block_the_board() {
        let mut app = pointer_app();
        app.world_mut()
            .spawn((Button, Node::default(), Hovered(true)));
        app.update();
        assert!(over_ui(&app));

        let mut app = pointer_app();
        app.world_mut()
            .spawn((Node::default(), FocusPolicy::Block, Hovered(true)));
        app.update();
        assert!(over_ui(&app));
    }

    #[test]
    fn unhovered_button_does_not_block_the_board() {
        let mut app = pointer_app();
        app.world_mut()
            .spawn((Button, Node::default(), Hovered(false)));
        app.update();
        assert!(!over_ui(&app));
    }
}
