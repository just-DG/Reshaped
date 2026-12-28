use bevy::prelude::*;
use avian2d::prelude::*;
use crate::{select::PlayerSlots, state::*};

pub mod player;
mod bullet;

pub struct ArenaPlugin;

impl Plugin for ArenaPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((player::PlayerPlugin, bullet::BulletPlugin, PhysicsPlugins::default().with_length_unit(100.)))
            .insert_resource(Gravity::ZERO)
            .insert_resource(DefaultFriction(Friction::ZERO))
            .add_systems(OnEnter(GameState::Arena), initiate_arena);
    }
}

fn initiate_arena(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    slots: Res<PlayerSlots>
) {
    for (idx, slot) in slots.0.iter().enumerate() {
        let Some(slot) = slot else { continue; };

        let shape = match idx {
            0 => { player::PlayerShape::Circle }
            1 => { player::PlayerShape::Square }
            2 => { player::PlayerShape::Triangle }
            _ => { player::PlayerShape::Pentagon }
        };

        player::spawn_player(&mut commands, &mut meshes, &mut materials, shape, 50., Vec2::new(150. * idx as f32, 150. * idx as f32), slot.scheme, player::PLAYER_COLORS[slot.color]);
    }
}
