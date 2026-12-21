//! Shape selection screen (placeholder for now).

use bevy::{prelude::*, ui_widgets::Activate};

use crate::{state::GameState, ui};

pub struct SelectPlugin;

impl Plugin for SelectPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Select), spawn_select);
    }
}

fn spawn_select(mut commands: Commands) {
    commands
        .spawn((ui::screen_root(), DespawnOnExit(GameState::Select)))
        .with_children(|screen| {
            screen.spawn((
                Text::new("SELECT YOUR SHAPE"),
                TextFont {
                    font_size: FontSize::Rem(5.),
                    ..default()
                },
            ));

            screen.spawn(ui::button("START")).observe(
                |_: On<Activate>, mut next: ResMut<NextState<GameState>>| {
                    next.set(GameState::Arena);
                },
            );
            screen.spawn(ui::button("BACK")).observe(
                |_: On<Activate>, mut next: ResMut<NextState<GameState>>| {
                    next.set(GameState::Menu);
                },
            );
        });
}
