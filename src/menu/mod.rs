use bevy::{prelude::*, ui_widgets::Activate};

use crate::{state::GameState, ui};

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Menu), spawn_menu);
    }
}

fn spawn_menu(mut commands: Commands) {
    commands
        .spawn((ui::screen_root(), DespawnOnExit(GameState::Menu)))
        .with_children(|menu| {
            menu.spawn((
                Text::new("RESHAPED"),
                TextFont {
                    font_smoothing: FontSmoothing::AntiAliased,
                    font_size: FontSize::Rem(10.),
                    ..default()
                },
                TextColor(Color::srgb(0.13 * 5., 0.83 * 5., 0.93 * 5.)),
                Node {
                    bottom: Val::Rem(5.),
                    ..default()
                },
            ));

            menu.spawn(ui::button("PLAY")).observe(on_play);
            menu.spawn(ui::button("QUIT")).observe(on_quit);
        });
}

fn on_play(_: On<Activate>, mut next: ResMut<NextState<GameState>>) {
    next.set(GameState::Select);
}

fn on_quit(_: On<Activate>, mut exit: MessageWriter<AppExit>) {
    exit.write(AppExit::Success);
}
