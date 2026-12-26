use std::f32::consts::PI;

use bevy::prelude::*;

use crate::state::GameState;

pub enum PlayerShape {
    Circle,
    Triangle,
    Square,
    Pentagon
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayerControlScheme {
    Keyboard(usize),
    Gamepad(Entity),
}

pub struct KeyboardControlScheme {
    pub move_left: KeyCode,
    pub move_right: KeyCode,
    pub move_up: KeyCode,
    pub move_down: KeyCode,
    pub shoot_left: KeyCode,
    pub shoot_right: KeyCode,
    pub shoot_up: KeyCode,
    pub shoot_down: KeyCode,
    pub ability: KeyCode,
    pub swap_weapon: KeyCode,
}

pub const KEYBOARD_CONTROL_SCHEMES: [KeyboardControlScheme; 2] = [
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

pub struct GamepadControlScheme {
    pub move_left: GamepadButton,
    pub move_right: GamepadButton,
    pub move_up: GamepadButton,
    pub move_down: GamepadButton,
    pub shoot_left: GamepadButton,
    pub shoot_right: GamepadButton,
    pub shoot_up: GamepadButton,
    pub shoot_down: GamepadButton,
    pub ability: GamepadButton,
    pub swap_weapon: GamepadButton,
    pub join: GamepadButton,
}

pub const GAMEPAD_CONTROL_SCHEMES: GamepadControlScheme = GamepadControlScheme {
    move_left: GamepadButton::DPadLeft,
    move_right: GamepadButton::DPadRight,
    move_up: GamepadButton::DPadUp,
    move_down: GamepadButton::DPadDown,
    shoot_left: GamepadButton::West,
    shoot_right: GamepadButton::East,
    shoot_up: GamepadButton::North,
    shoot_down: GamepadButton::South,
    ability: GamepadButton::RightTrigger,
    swap_weapon: GamepadButton::LeftTrigger,
    join: GamepadButton::South,
};

pub const COLORS_COUNT: usize = 4;

pub const PLAYER_COLORS: [Color; COLORS_COUNT] = [
    Color::srgb(0.13, 0.83, 0.93),
    Color::srgb(0.91, 0.47, 0.98),
    Color::srgb(0.98, 0.80, 0.08),
    Color::srgb(0.19, 0.83, 0.41),
];

pub const COLOR_NAMES: [&str; COLORS_COUNT] = [
    "Cyan",
    "Magenta",
    "Yellow",
    "Green"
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
        app.add_systems(FixedUpdate, move_player.run_if(in_state(GameState::Arena)));
    }
}

pub fn spawn_player(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<ColorMaterial>>,
    shape: PlayerShape,
    size: f32,
    transform: Transform,
    control_scheme: PlayerControlScheme,
    color: Color,
) {
    let mesh = match shape {
        PlayerShape::Circle => { meshes.add(Circle::new(size)) },
        PlayerShape::Triangle => { meshes.add(polygon_with_width(size * 2., 3)) },
        PlayerShape::Square => { meshes.add(Rectangle::new(size * 1.75, size * 1.75)) },
        PlayerShape::Pentagon => { meshes.add(polygon_with_width(size * 2.25, 5)) }
    };

    let srgb = color.to_srgba();

    commands.spawn((
        Player {
            shape,
            hp: 100.,
            control_scheme
        },
        Mesh2d(mesh),
        MeshMaterial2d(materials.add(Color::srgb(srgb.red * 3.5, srgb.green * 3.5, srgb.blue * 3.5))),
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
            direction.y = (input.pressed(KEYBOARD_CONTROL_SCHEMES[idx].move_up) as i32 - input.pressed(KEYBOARD_CONTROL_SCHEMES[idx].move_down) as i32) as f32;
            direction.x = (input.pressed(KEYBOARD_CONTROL_SCHEMES[idx].move_right) as i32 - input.pressed(KEYBOARD_CONTROL_SCHEMES[idx].move_left) as i32) as f32;
        } else if let PlayerControlScheme::Gamepad(ent) = player.control_scheme  {
            let found = gamepads.into_iter().find(|(entity, _)| *entity == ent);
            if let Some((_, gamepad)) = found {
                if gamepad.left_stick().distance(Vec2::ZERO) > 0.3 {
                    direction.y = gamepad.left_stick().y;
                    direction.x = gamepad.left_stick().x;
                } else {
                    direction.y = (gamepad.pressed(GAMEPAD_CONTROL_SCHEMES.move_up) as i32 - gamepad.pressed(GAMEPAD_CONTROL_SCHEMES.move_down) as i32) as f32;
                    direction.x = (gamepad.pressed(GAMEPAD_CONTROL_SCHEMES.move_right) as i32 - gamepad.pressed(GAMEPAD_CONTROL_SCHEMES.move_left) as i32) as f32;
                }
            }
        }

        let move_delta = direction.normalize_or_zero() * 500.0 * time.delta_secs();
        transform.translation += move_delta.extend(0.);
    }
}
