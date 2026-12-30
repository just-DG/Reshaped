use std::f32::consts::PI;

use bevy::prelude::*;
use avian2d::prelude::*;

use crate::state::GameState;

pub struct PlayerStats {
    move_speed: f32,
    pub max_hp: f32,
}

#[derive(Clone, Copy)]
pub enum PlayerShape {
    Circle,
    Triangle,
    Square,
    Pentagon
}

impl PlayerShape {
    pub fn from_index(idx: usize) -> Self {
        match idx {
            0 => PlayerShape::Circle,
            1 => PlayerShape::Square,
            2 => PlayerShape::Triangle,
            _ => PlayerShape::Pentagon
        }
    }

    pub fn stats(&self) -> PlayerStats {
        match self {
            PlayerShape::Circle => PlayerStats { move_speed: 1., max_hp: 100. },
            PlayerShape::Triangle  => PlayerStats { move_speed: 1.25, max_hp: 75. },
            PlayerShape::Square  => PlayerStats { move_speed: 0.85, max_hp: 150. },
            PlayerShape::Pentagon  => PlayerStats { move_speed: 0.75, max_hp: 250. },
        }
    }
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
        shoot_left: KeyCode::KeyJ,
        shoot_right: KeyCode::KeyL,
        shoot_up: KeyCode::KeyI,
        shoot_down: KeyCode::KeyK,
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
    Color::srgb(1.000, 0.882, 0.098),
    Color::srgb(0.19, 0.83, 0.41),
];

pub const COLOR_NAMES: [&str; COLORS_COUNT] = [
    "Cyan",
    "Magenta",
    "Yellow",
    "Green",
];

const TURN_SPEED: f32 = 18.;

const BUMP_STRENGTH: f32 = 1500.;
const KNOCKBACK_DECAY: f32 = 10.;
const STUN_KNOCKBACK: f32 = 800.;

#[derive(Component, Default)]
pub struct Knockback(pub Vec2);

#[derive(Component)]
pub struct Player {
    pub slot: usize,
    pub shape: PlayerShape,
    pub color: Color,
    pub hp: f32,
    pub control_scheme: PlayerControlScheme,
}

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedUpdate, 
            (bump_players, move_player, manage_rotation)
            .chain()
            .run_if(in_state(GameState::Arena))
        );
    }
}

pub fn spawn_player(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<ColorMaterial>>,
    slot: usize,
    shape: PlayerShape,
    size: f32,
    spawn_pos: Vec2,
    control_scheme: PlayerControlScheme,
    color: Color,
) {
    let (mesh, collider) = match shape {
        PlayerShape::Circle => { (meshes.add(Circle::new(size)), Collider::circle(size)) },
        PlayerShape::Triangle => {
            let triangle = polygon_with_width(size * 2., 3);
            (meshes.add(triangle), Collider::regular_polygon(triangle.circumradius(), 3))
        },
        PlayerShape::Square => { (meshes.add(Rectangle::new(size * 1.75, size * 1.75)), Collider::rectangle(size * 1.75, size * 1.75)) },
        PlayerShape::Pentagon => { 
            let pentagon = polygon_with_width(size * 2.25, 5);
            (meshes.add(pentagon), Collider::regular_polygon(pentagon.circumradius(), 5))
        }
    };

    let srgb = color.to_srgba();

    commands.spawn((
        Player {
            slot,
            shape,
            color,
            hp: shape.stats().max_hp,
            control_scheme
        },
        RigidBody::Dynamic,
        collider,
        LockedAxes::ROTATION_LOCKED,
        Knockback::default(),
        CollisionEventsEnabled,
        Mesh2d(mesh),
        MeshMaterial2d(materials.add(Color::srgb(srgb.red * 3.5, srgb.green * 3.5, srgb.blue * 3.5))),
        Transform::from_translation(spawn_pos.extend(2.)),
        DespawnOnExit(GameState::Arena),
    ));
}

/// A regular polygon that is exactly `width` wide.
/// `RegularPolygon::new` takes the center-to-corner distance, so the width
/// has to be converted first.
fn polygon_with_width(width: f32, sides: u32) -> RegularPolygon {
    let circumradius = width / (2. * (PI / (2 * sides) as f32).cos());
    RegularPolygon::new(circumradius, sides)
}

fn move_player(
    players: Query<(&mut LinearVelocity, &Player, &mut Knockback)>,
    input: Res<ButtonInput<KeyCode>>,
    gamepads: Query<(Entity, &Gamepad)>,
    time: Res<Time>,
) {
    for (mut velocity, player, mut knockback) in players {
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

        knockback.0 *= (-KNOCKBACK_DECAY * time.delta_secs()).exp();
        let control = 1. - (knockback.0.length() / STUN_KNOCKBACK).min(1.);
        let walking = direction.normalize_or_zero() * 700. * player.shape.stats().move_speed * control;
        velocity.0 = walking + knockback.0;

        //velocity.0 = direction.normalize_or_zero() * 700. * player.shape.stats().move_speed;
    }
}

fn bump_players(
    mut collisions: MessageReader<CollisionStart>,
    mut players: Query<(&Position, &ComputedMass, &mut Knockback)>,
) {
    for collision in collisions.read() {
        let Ok([(a_pos, a_mass, mut a_knock), (b_pos, b_mass, mut b_knock)]) =
            players.get_many_mut([collision.collider1, collision.collider2])
        else {
            continue;
        };

        let direction = (b_pos.0 - a_pos.0).normalize_or(Vec2::X);
        let total = a_mass.value() + b_mass.value();

        a_knock.0 -= direction * BUMP_STRENGTH * b_mass.value() / total;
        b_knock.0 += direction * BUMP_STRENGTH * a_mass.value() / total;
    }
}

fn manage_rotation(
    players: Query<(&LinearVelocity, &Rotation, &mut AngularVelocity, &Knockback), With<Player>>,
    time: Res<Time>,
) {
    for (velocity, rotation, mut spin, knockback) in players {
        let walking = velocity.0 - knockback.0;
        if walking.length() < 1. {
            spin.0 = 0.;
            continue;
        }

        let facing = rotation * Vec2::Y;
        let angle = facing.angle_to(walking);
        spin.0 = (angle / time.delta_secs()).clamp(-TURN_SPEED, TURN_SPEED);
    }
}
