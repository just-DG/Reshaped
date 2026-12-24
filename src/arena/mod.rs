use bevy::prelude::*;
use crate::state::*;

pub mod player;

pub struct ArenaPlugin;

impl Plugin for ArenaPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(player::PlayerPlugin)
            .add_systems(OnEnter(GameState::Arena), initiate_arena);
    }
}

fn initiate_arena(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>
) {
    player::spawn_player(&mut commands, &mut meshes, &mut materials, player::PlayerShape::Circle, 50., Transform::from_xyz(0., 0., 2.), player::PlayerControlScheme::Keyboard(0));
    player::spawn_player(&mut commands, &mut meshes, &mut materials, player::PlayerShape::Square, 50., Transform::from_xyz(100., 0., 2.), player::PlayerControlScheme::Keyboard(1));
    player::spawn_player(&mut commands, &mut meshes, &mut materials, player::PlayerShape::Triangle, 50., Transform::from_xyz(0., 100., 2.), player::PlayerControlScheme::Gamepad(0));
    player::spawn_player(&mut commands, &mut meshes, &mut materials, player::PlayerShape::Pentagon, 50., Transform::from_xyz(100., 100., 2.), player::PlayerControlScheme::Gamepad(1));
}