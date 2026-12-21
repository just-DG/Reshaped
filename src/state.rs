use bevy::prelude::*;

/// Top-level screen the game is currently showing.
#[derive(States, Default, Debug, Clone, PartialEq, Eq, Hash)]
pub enum GameState {
    #[default]
    Menu,
    Select,
    Arena,
}
