use bevy::{prelude::*, render::view::Tonemapping, window::{MonitorSelection, WindowMode}};
use bevy::post_process::bloom::Bloom;

mod arena;
mod menu;
mod select;
mod state;
mod ui;

use state::GameState;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                mode: WindowMode::BorderlessFullscreen(MonitorSelection::Primary),
                title: String::from("Reshaped"),
                ..default()
            }),
            ..default()
        }))
        .init_state::<GameState>()
        .insert_resource(ClearColor(Color::srgb(0.1, 0.1, 0.1)))
        .add_systems(Startup, spawn_camera)
        .add_plugins((
            ui::UiPlugin,
            menu::MenuPlugin,
            select::SelectPlugin,
            arena::ArenaPlugin,
        ))
        .run();
}

/// The camera lives for the whole app, across every screen.
fn spawn_camera(mut commands: Commands) {
    commands.spawn((Camera2d, Bloom::NATURAL, Tonemapping::TonyMcMapface));
}
