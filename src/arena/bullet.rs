use avian2d::prelude::*;
use bevy::prelude::*;

use crate::state::GameState;
use super::player::{Player, Knockback, PlayerControlScheme, KEYBOARD_CONTROL_SCHEMES, GAMEPAD_CONTROL_SCHEMES};

const BULLET_SPEED: f32 = 1500.;
const BULLET_DAMAGE: f32 = 10.;
const BULLET_LIFETIME: f32 = 1.5;
const BULLET_KNOCKBACK: f32 = 750.;
const BULLET_RADIUS: f32 = 10.;

#[derive(Component)]
struct Bullet {
    color: Color,
    damage: f32,
    lifetime: f32,
}

pub struct BulletPlugin;

impl Plugin for BulletPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update,
            (shoot_check, lifetime_check, hit_check)
            .chain()
            .run_if(in_state(GameState::Arena))
        );
    }
}

fn shoot_direction(
    scheme: PlayerControlScheme,
    input: &Res<ButtonInput<KeyCode>>,
    gamepads: &Query<(Entity, &Gamepad)>,
) -> Vec2 {
    let dir = match scheme {
        PlayerControlScheme::Keyboard(idx) => {
            if input.just_pressed(KEYBOARD_CONTROL_SCHEMES[idx].shoot_up) { Vec2::Y }
            else if input.just_pressed(KEYBOARD_CONTROL_SCHEMES[idx].shoot_right) { Vec2::X }
            else if input.just_pressed(KEYBOARD_CONTROL_SCHEMES[idx].shoot_down) { Vec2::NEG_Y }
            else if input.just_pressed(KEYBOARD_CONTROL_SCHEMES[idx].shoot_left) { Vec2::NEG_X }
            else { Vec2::ZERO }
        },
        PlayerControlScheme::Gamepad(entity) => {
            let found = gamepads.iter().find(|x| x.0 == entity);
            if let Some((_, gamepad)) = found {
                if gamepad.just_pressed(GAMEPAD_CONTROL_SCHEMES.shoot_up) { Vec2::Y }
                else if gamepad.just_pressed(GAMEPAD_CONTROL_SCHEMES.shoot_right) { Vec2::X }
                else if gamepad.just_pressed(GAMEPAD_CONTROL_SCHEMES.shoot_down) { Vec2::NEG_Y }
                else if gamepad.just_pressed(GAMEPAD_CONTROL_SCHEMES.shoot_left) { Vec2::NEG_X }
                else { Vec2::ZERO }
            } else { Vec2::ZERO }
        }
    };

    dir
}

fn shoot_check(
    mut commands: Commands,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
    players: Query<(&Player, &Position)>,
    input: Res<ButtonInput<KeyCode>>,
    gamepads: Query<(Entity, &Gamepad)>,
) {
    for (player, position) in players {
        let direction = shoot_direction(player.control_scheme, &input, &gamepads);
        if direction == Vec2::ZERO { continue; }

        let mesh = meshes.add(Circle::new(BULLET_RADIUS));
        let collider = Collider::circle(BULLET_RADIUS);

        spawn_bullet(&mut commands, &mut materials, collider, mesh, player.color, BULLET_DAMAGE, BULLET_LIFETIME, direction, position.0, BULLET_SPEED);
    }
}

fn spawn_bullet(
    commands: &mut Commands,
    materials: &mut ResMut<Assets<ColorMaterial>>,
    collider: Collider,
    mesh: Handle<Mesh>,
    color: Color,
    damage: f32,
    lifetime: f32,
    direction: Vec2,
    position: Vec2,
    speed: f32,
) {
    let srgb = color.to_srgba();

    commands.spawn((
        Bullet {
            color,
            damage,
            lifetime
        },
        RigidBody::Kinematic,
        collider,
        Mesh2d(mesh),
        MeshMaterial2d(materials.add(Color::srgb(srgb.red * 3.5, srgb.green * 3.5, srgb.blue * 3.5))),
        Sensor,
        CollisionEventsEnabled,
        LinearVelocity(direction * speed),
        Transform::from_translation(position.extend(1.)),
        DespawnOnExit(GameState::Arena),
    ));
}

fn lifetime_check(
    mut commands: Commands,
    bullets: Query<(Entity, &mut Bullet)>,
    time: Res<Time>,
) {
    for (entity, mut bullet) in bullets {
        bullet.lifetime -= time.delta_secs();
        if bullet.lifetime <= 0. {
            commands.entity(entity).try_despawn();
        }
    }
}

fn hit_check(
    mut commands: Commands,
    mut collisions: MessageReader<CollisionStart>,
    bullets: Query<(&Bullet, &LinearVelocity)>,
    mut players: Query<(&mut Player, &mut Knockback)>,
) {
    for collision in collisions.read() {
        let (e1, e2) = (collision.collider1, collision.collider2);
        let (source, target) = if bullets.contains(e1) { (e1, e2) } else { (e2, e1) };

        let Ok((bullet, velocity)) = bullets.get(source) else { continue; };
        let Ok((mut player, mut knockback)) = players.get_mut(target) else { continue; };

        if bullet.color == player.color { continue; }

        let prev_hp = player.hp;
        player.hp -= bullet.damage;
        knockback.0 += velocity.0.normalize_or_zero() * BULLET_KNOCKBACK;
        commands.entity(source).try_despawn();
        
        if player.hp <= 0. && prev_hp > 0. {
            // TODO: add proper player death mechanic
            info!("Player died");
        }
    }
}
