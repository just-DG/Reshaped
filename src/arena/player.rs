use bevy::prelude::*;

use crate::state::GameState;

#[derive(Default)]
pub enum PlayerShape{
    #[default]
    Circle,
    Triangle,
    Square,
    Pentagon
}

pub const PLAYER_COLORS: [Color; 4] = [
    Color::srgb(0.13*10., 0.83*10., 0.93*10.),
    Color::srgb(0.91*10., 0.47*10., 0.98*10.),
    Color::srgb(0.98*10., 0.80*10., 0.08*10.),
    Color::srgb(0.29*10., 0.87*10., 0.50*10.),
];

#[derive(Component, Default)]
pub struct Player {
    pub shape: PlayerShape,
    pub size: usize,
    pub hp: f64,
    pub max_hp: f64,
    pub color: Color
}


pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Arena), spawn_player)
            .add_systems(Update, move_player.run_if(in_state(GameState::Arena)));
    }
}

fn spawn_player(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.spawn((
        Player::default(),
        Mesh2d(meshes.add(Circle::new(25.))),
        MeshMaterial2d(materials.add(PLAYER_COLORS[0])),
        Transform::from_xyz(0., 0., 2.),
        DespawnOnExit(GameState::Arena),
    ));
}

fn move_player(
    mut player: Single<&mut Transform, With<Player>>,
    time: Res<Time>,
    input: Res<ButtonInput<KeyCode>>,
) {
    let mut direction = Vec2::ZERO;

    direction.y = (input.pressed(KeyCode::KeyW) as i32 - input.pressed(KeyCode::KeyS) as i32) as f32;
    direction.x = (input.pressed(KeyCode::KeyD) as i32 - input.pressed(KeyCode::KeyA) as i32) as f32;

    let move_delta = direction.normalize_or_zero() * 500.0 * time.delta_secs();
    player.translation += move_delta.extend(0.);
}
