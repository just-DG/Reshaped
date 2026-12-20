use bevy::{prelude::*, window::{MonitorSelection, WindowMode}};
use bevy::post_process::bloom::Bloom;
use player::*;

mod player;
mod game;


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
        .add_systems(Startup, setup)
        .add_systems(Update, move_player)
        .insert_resource(ClearColor(Color::srgb(0.1, 0.1, 0.1)))
        .run();
}

fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<ColorMaterial>>) {
    commands.spawn((Camera2d, Bloom::NATURAL));
    commands.spawn((Player::default(),
        Mesh2d(meshes.add(Circle::new(25.))),
        MeshMaterial2d(materials.add(PLAYER_COLORS[2])),
        Transform::from_xyz(0., 0., 2.))
    );
}

fn move_player(
    mut player: Single<&mut Transform, With<player::Player>>,
    time: Res<Time>,
    input: Res<ButtonInput<KeyCode>>,
) {
    let mut direction = Vec2::ZERO;

    direction.y = (input.pressed(KeyCode::KeyW) as i32 - input.pressed(KeyCode::KeyS) as i32) as f32;
    direction.x = (input.pressed(KeyCode::KeyD) as i32 - input.pressed(KeyCode::KeyA) as i32) as f32;

    let move_delta = direction.normalize_or_zero() * 500.0 * time.delta_secs();
    player.translation += move_delta.extend(0.);
}   