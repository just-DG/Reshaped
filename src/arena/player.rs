use std::f32::consts::PI;

use bevy::{input::gamepad, prelude::*};

use crate::state::GameState;

pub enum PlayerShape{
    Circle,
    Triangle,
    Square,
    Pentagon
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayerControlScheme {
    Keyboard(usize),
    Gamepad(usize),
}

pub struct KeyboardControlScheme {
    move_left: KeyCode,
    move_right: KeyCode,
    move_up: KeyCode,
    move_down: KeyCode,
    shoot_left: KeyCode,
    shoot_right: KeyCode,
    shoot_up: KeyCode,
    shoot_down: KeyCode,
    pub ability: KeyCode,
    swap_weapon: KeyCode,
}

pub const PLAYER_CONTROL_SCHEMES: [KeyboardControlScheme; 2] = [
    KeyboardControlScheme {
        move_left: KeyCode::KeyA,
        move_right: KeyCode::KeyD,
        move_up: KeyCode::KeyW,
        move_down: KeyCode::KeyS,
        shoot_left: KeyCode::KeyH,
        shoot_right: KeyCode::KeyK,
        shoot_up: KeyCode::KeyU,
        shoot_down: KeyCode::KeyJ,
        swap_weapon: KeyCode::KeyQ,
        ability: KeyCode::Space,
    },
    KeyboardControlScheme {
        move_left: KeyCode::ArrowLeft,
        move_right: KeyCode::ArrowRight,
        move_up: KeyCode::ArrowUp,
        move_down: KeyCode::ArrowDown,
        shoot_left: KeyCode::Numpad4,
        shoot_right: KeyCode::Numpad6,
        shoot_up: KeyCode::Numpad8,
        shoot_down: KeyCode::Numpad5,
        swap_weapon: KeyCode::Numpad7,
        ability: KeyCode::Numpad0,
    }
];

pub const PLAYER_COLORS: [Color; 4] = [
    Color::srgb(0.13*5., 0.83*5., 0.93*5.),
    Color::srgb(0.91*5., 0.47*5., 0.98*5.),
    Color::srgb(0.98*5., 0.80*5., 0.08*5.),
    Color::srgb(0.29*5., 0.87*5., 0.50*5.),
];

#[derive(Component)]
pub struct Player {
    pub shape: PlayerShape,
    pub hp: f64,
    pub control_scheme: PlayerControlScheme,
}


pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, move_player.run_if(in_state(GameState::Arena)));
    }
}

pub fn spawn_player(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<ColorMaterial>>,
    shape: PlayerShape,
    size: f32,
    transform: Transform,
    control_scheme: PlayerControlScheme
) {
    let mesh = match shape {
        PlayerShape::Circle => { meshes.add(Circle::new(size)) },
        PlayerShape::Triangle => { meshes.add(polygon_with_width(size * 2., 3)) },
        PlayerShape::Square => { meshes.add(Rectangle::new(size * 1.8, size * 1.8)) },
        PlayerShape::Pentagon => { meshes.add(polygon_with_width(size * 2., 5)) }
    };

    commands.spawn((
        Player {
            shape,
            hp: 100.,
            control_scheme
        },
        Mesh2d(mesh),
        MeshMaterial2d(materials.add(PLAYER_COLORS[0])),
        transform,
        DespawnOnExit(GameState::Arena),
    ));
}

/// A regular polygon that is exactly `width` wide.
/// Only valid for an odd number of sides (triangle, pentagon, ...).
/// `RegularPolygon::new` takes the center-to-corner distance, so the width
/// has to be converted first.
fn polygon_with_width(width: f32, sides: u32) -> RegularPolygon {
    let circumradius = width / (2. * (PI / (2 * sides) as f32).cos());
    RegularPolygon::new(circumradius, sides)
}

fn move_player(
    players: Query<(&mut Transform, &Player)>,
    time: Res<Time>,
    input: Res<ButtonInput<KeyCode>>,
    gamepads: Query<(Entity, &Gamepad)>,
) {
    for (mut transform, player) in players {
        let mut direction = Vec2::ZERO;

        if let PlayerControlScheme::Keyboard(idx) = player.control_scheme {
            direction.y = (input.pressed(PLAYER_CONTROL_SCHEMES[idx].move_up) as i32 - input.pressed(PLAYER_CONTROL_SCHEMES[idx].move_down) as i32) as f32;
            direction.x = (input.pressed(PLAYER_CONTROL_SCHEMES[idx].move_right) as i32 - input.pressed(PLAYER_CONTROL_SCHEMES[idx].move_left) as i32) as f32;
        } else if let PlayerControlScheme::Gamepad(idx) = player.control_scheme  {
            let found = gamepads.into_iter()
                .enumerate()
                .find(|(index, _)| *index == idx);
            if let Some((_, (_, gamepad))) = found {
                direction.y = gamepad.left_stick().y;
                direction.x = gamepad.left_stick().x;
            }
        }

        let move_delta = direction.normalize_or_zero() * 500.0 * time.delta_secs();
        transform.translation += move_delta.extend(0.);
    }
}
