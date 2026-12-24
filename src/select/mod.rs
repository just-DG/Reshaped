//! Shape selection screen: players join one of the slots by pressing the
//! ability key of their control scheme.

use bevy::{input::gamepad::GamepadEvent, prelude::*, ui_widgets::Activate};

use crate::{
    arena::player::{PLAYER_COLORS, PLAYER_CONTROL_SCHEMES, PlayerControlScheme},
    state::GameState,
    ui,
};

pub const MAX_PLAYERS: usize = 4;

const GAMEPAD_ABILITY: GamepadButton = GamepadButton::South;

const SLOT_INACTIVE: Color = Color::srgb(0.35, 0.35, 0.35);

pub struct SelectPlugin;

impl Plugin for SelectPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerSlots>()
            .add_systems(OnEnter(GameState::Select), (reset_slots, spawn_select))
            .add_systems(
                Update,
                (
                    join_players.run_if(in_state(GameState::Select)),
                    update_slots.run_if(resource_changed::<PlayerSlots>),
                ).chain(),
            );
    }
}

#[derive(Resource, Default)]
pub struct PlayerSlots(pub [Option<PlayerControlScheme>; MAX_PLAYERS]);

impl PlayerSlots {
    fn can_join(&self, scheme: PlayerControlScheme) -> bool {
        !self.0.contains(&Some(scheme)) && self.0.contains(&None)
    }

    fn join(&mut self, scheme: PlayerControlScheme) {
        if let Some(slot) = self.0.iter_mut().find(|slot| slot.is_none()) {
            *slot = Some(scheme);
        }
    }
}

#[derive(Component)]
struct SlotCard(usize);

#[derive(Component)]
struct SlotTitle(usize);

#[derive(Component)]
struct SlotStatus(usize);

fn reset_slots(mut slots: ResMut<PlayerSlots>) {
    *slots = PlayerSlots::default();
}

fn join_players(
    mut slots: ResMut<PlayerSlots>,
    keys: Res<ButtonInput<KeyCode>>,
    gamepads: Query<(Entity, &Gamepad)>,
) {
    let keyboards = PLAYER_CONTROL_SCHEMES
        .iter()
        .enumerate()
        .filter(|(_, scheme)| keys.just_pressed(scheme.ability))
        .map(|(idx, _)| PlayerControlScheme::Keyboard(idx));

    // Query order isn't guaranteed, so sort to keep gamepad indices stable.
    let mut pads: Vec<_> = gamepads.iter().collect();
    pads.sort_by_key(|(entity, _)| *entity);
    let pads = pads
        .into_iter()
        .enumerate()
        .filter(|(_, (_, pad))| pad.just_pressed(GAMEPAD_ABILITY))
        .map(|(idx, _)| PlayerControlScheme::Gamepad(idx));

    for scheme in keyboards.chain(pads) {
        if slots.can_join(scheme) {
            slots.join(scheme);
        }
    }
}

fn update_slots(
    slots: Res<PlayerSlots>,
    mut cards: Query<(&SlotCard, &mut BorderColor)>,
    mut titles: Query<(&SlotTitle, &mut Text), Without<SlotStatus>>,
    mut statuses: Query<(&SlotStatus, &mut Text), Without<SlotTitle>>,
) {
    for (card, mut border) in &mut cards {
        *border = BorderColor::all(match slots.0[card.0] {
            Some(_) => PLAYER_COLORS[card.0],
            None => SLOT_INACTIVE,
        });
    }

    for (title, mut text) in &mut titles {
        text.0 = match slots.0[title.0] {
            Some(_) => format!("P{}", title.0 + 1),
            None => String::from("Empty"),
        };
    }

    for (status, mut text) in &mut statuses {
        text.0 = match slots.0[status.0] {
            Some(PlayerControlScheme::Keyboard(idx)) => format!("KEYBOARD {}", idx + 1),
            Some(PlayerControlScheme::Gamepad(_)) => format!("GAMEPAD"),
            None => String::from("PRESS ABILITY"),
        };
    }
}

fn slot_card(idx: usize) -> impl Bundle {
    (
        SlotCard(idx),
        Node {
            width: Val::Rem(14.),
            height: Val::Rem(20.),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            row_gap: Val::Rem(1.),
            border: UiRect::all(Val::Rem(0.25)),
            border_radius: BorderRadius::all(Val::Rem(1.5)),
            ..default()
        },
        BorderColor::all(SLOT_INACTIVE),
        children![
            (
                SlotTitle(idx),
                Text::default(),
                TextFont {
                    font_size: FontSize::Rem(2.5),
                    ..default()
                },
            ),
            (
                SlotStatus(idx),
                Text::default(),
                TextFont {
                    font_size: FontSize::Rem(1.25),
                    ..default()
                },
            ),
        ],
    )
}

fn spawn_select(mut commands: Commands) {
    commands
        .spawn((
            Node {
                row_gap: Val::Rem(3.),
                ..ui::screen_root()
            },
            DespawnOnExit(GameState::Select),
        ))
        .with_children(|screen| {
            screen.spawn((
                Text::new("SELECT YOUR SHAPE"),
                TextFont {
                    font_size: FontSize::Rem(5.),
                    ..default()
                },
            ));

            screen
                .spawn(Node {
                    column_gap: Val::Rem(2.),
                    ..default()
                })
                .with_children(|row| {
                    for idx in 0..MAX_PLAYERS {
                        row.spawn(slot_card(idx));
                    }
                });

            screen.spawn(ui::button("START")).observe(
                |_: On<Activate>, mut next: ResMut<NextState<GameState>>| {
                    next.set(GameState::Arena);
                },
            );
            screen.spawn(ui::button("BACK")).observe(
                |_: On<Activate>, mut next: ResMut<NextState<GameState>>| {
                    next.set(GameState::Menu);
                },
            );
        });
}
