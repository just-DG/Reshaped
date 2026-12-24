//! Shared UI building blocks used by every screen.

use bevy::{picking::hover::Hovered, prelude::*, ui_widgets::Button};

pub const BUTTON_IDLE: Color = Color::srgb(1., 1., 1.);
pub const BUTTON_HOVERED: Color = Color::srgb(0.11, 0.94, 1.00);

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, update_button_colors);
    }
}

/// Marker for buttons that get the standard hover colouring.
#[derive(Component)]
pub struct StyledButton {
    pub fade_time: f32,
    blend: f32,
}

/// A full-screen column that centres its children. Tag it with
/// `DespawnOnExit(state)` so the whole screen is cleaned up on leaving.
pub fn screen_root() -> Node {
    Node {
        width: Val::Percent(100.0),
        height: Val::Percent(100.0),
        flex_direction: FlexDirection::Column,
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        row_gap: Val::Rem(5.),
        ..default()
    }
}

/// A standard pill button. Attach behaviour by chaining
/// `.observe(|_: On<Activate>, ...| { ... })` on the spawned entity.
pub fn button(label: impl Into<String>) -> impl Bundle {
    (
        Button,
        StyledButton { fade_time: 0.15, blend: 0.0 },
        Hovered::default(),
        Node {
            width: Val::Rem(30.),
            height: Val::Rem(5.),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(Val::Rem(2.5)),
            ..default()
        },
        BackgroundColor(BUTTON_IDLE),
        children![(
            Text::new(label),
            TextFont {
                font_size: FontSize::Rem(2.5),
                ..default()
            },
            TextColor(Color::BLACK),
        )],
    )
}

fn update_button_colors(
    time: Res<Time>,
    buttons: Query<(&Hovered, &mut StyledButton, &mut BackgroundColor)>,
) {
    for (hovered, mut style, mut bg) in buttons {
        let target = if hovered.get() { 1.0 } else { 0.0 };
        let step = time.delta_secs() / style.fade_time;

        style.blend = if style.blend < target {
            (style.blend + step).min(target)
        } else {
            (style.blend - step).max(target)
        };

        bg.0 = BUTTON_IDLE.mix(&BUTTON_HOVERED, style.blend);
    }
}
