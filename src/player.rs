use bevy::prelude::*;

#[derive(Default)]
pub enum PlayerShape{
    #[default]
    Circle,
    Triangle,
    Square,
    Pentagon
}

pub const PLAYER_COLORS: [Color; 4] = [
    Color::srgb(0.13, 0.83, 0.93),
    Color::srgb(0.91, 0.47, 0.98),
    Color::srgb(0.98, 0.80, 0.08),
    Color::srgb(0.29, 0.87, 0.50),
];

#[derive(Component, Default)]
pub struct Player {
    pub shape: PlayerShape,
    pub size: usize,
    pub hp: f64,
    pub max_hp: f64,
    pub color: Color
}

