//! Shape selection screen: players join one of the slots by pressing the
//! ability key of their control scheme, then pick a color with move left/right.

use bevy::{prelude::*, ui_widgets::Activate};

use crate::{
    arena::player::{COLOR_NAMES, COLORS_COUNT, GAMEPAD_CONTROL_SCHEMES, KEYBOARD_CONTROL_SCHEMES, PLAYER_COLORS, PlayerControlScheme}, state::GameState, ui,
};

pub const MAX_PLAYERS: usize = 4;

const SLOT_INACTIVE: Color = Color::srgb(0.35, 0.35, 0.35);

pub struct SelectPlugin;

impl Plugin for SelectPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerSlots>()
            .add_systems(OnEnter(GameState::Select), (reset_slots, spawn_select))
            .add_systems(
                Update,
                (
                    (change_colors, join_players)
                        .chain()
                        .run_if(in_state(GameState::Select)),
                    update_slots.run_if(resource_changed::<PlayerSlots>),
                ).chain(),
            );
    }
}

/// A joined player's choices.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slot {
    pub scheme: PlayerControlScheme,
    pub color: usize,
}

#[derive(Resource, Default)]
pub struct PlayerSlots(pub [Option<Slot>; MAX_PLAYERS]);

impl PlayerSlots {
    fn can_join(&self, scheme: PlayerControlScheme) -> bool {
        !self.has_joined(scheme) && self.0.contains(&None)
    }

    fn has_joined(&self, scheme: PlayerControlScheme) -> bool {
        self.0.iter().flatten().any(|slot| slot.scheme == scheme)
    }

    fn is_color_taken(&self, color: usize) -> bool {
        self.0.iter().flatten().any(|slot| slot.color == color)
    }

    /// Puts `scheme` in the first free slot with the first free color.
    fn join(&mut self, scheme: PlayerControlScheme) {
        let color = (0..COLORS_COUNT).find(|color| !self.is_color_taken(*color)).unwrap_or(0);
        if let Some(slot) = self.0.iter_mut().find(|slot| slot.is_none()) {
            *slot = Some(Slot { scheme, color });
        }
    }

    /// The next color in order after `color`, or before it if not `forward`.
    fn next_color(&self, color: usize, forward: bool) -> usize {
        let step = if forward { 1 } else { COLORS_COUNT - 1 };
        (color + step) % COLORS_COUNT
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
    let keyboards = KEYBOARD_CONTROL_SCHEMES
        .iter()
        .enumerate()
        .filter(|(_, scheme)| keys.just_pressed(scheme.ability))
        .map(|(idx, _)| PlayerControlScheme::Keyboard(idx));

    let pads = gamepads
        .iter()
        .filter(|(_, pad)| pad.just_pressed(GAMEPAD_CONTROL_SCHEMES.ability))
        .map(|(entity, _)| PlayerControlScheme::Gamepad(entity));

    for scheme in keyboards.chain(pads) {
        if slots.can_join(scheme) {
            slots.join(scheme);
        }
    }
}

/// Joined players cycle through the free colors with move left/right.
fn change_colors(
    mut slots: ResMut<PlayerSlots>,
    keys: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    mut stick_directions: Local<[i8; MAX_PLAYERS]>,
) {
    for idx in 0..MAX_PLAYERS {
        let Some(slot) = slots.0[idx] else { continue };

        let (left, right) = match slot.scheme {
            PlayerControlScheme::Keyboard(scheme) => {
                let scheme = &KEYBOARD_CONTROL_SCHEMES[scheme];
                (keys.just_pressed(scheme.move_left), keys.just_pressed(scheme.move_right))
            }
            PlayerControlScheme::Gamepad(entity) => {
                let Ok(pad) = gamepads.get(entity) else { continue };
                let swipe = stick_swipe(pad.left_stick().x, &mut stick_directions[idx]);
                (
                    swipe < 0 || pad.just_pressed(GAMEPAD_CONTROL_SCHEMES.move_left),
                    swipe > 0 || pad.just_pressed(GAMEPAD_CONTROL_SCHEMES.move_right),
                )
            }
        };
        if left == right {
            continue;
        }
        slots.0[idx] = Some(Slot { color: slots.next_color(slot.color, right), ..slot });
    }
}

/// Returns -1 or 1 once when the stick is pushed left or right, otherwise 0.
/// It has to return close to the center before the same direction counts again.
fn stick_swipe(x: f32, direction: &mut i8) -> i8 {
    let new_direction = if x.abs() > 0.3 {
        x.signum() as i8
    } else if x.abs() <= 0.3 {
        0
    } else {
        *direction
    };

    let swiped = new_direction != *direction;
    *direction = new_direction;
    if swiped { new_direction } else { 0 }
}

fn update_slots(
    slots: Res<PlayerSlots>,
    mut cards: Query<(&SlotCard, &mut BorderColor)>,
    mut titles: Query<(&SlotTitle, &mut Text), Without<SlotStatus>>,
    mut statuses: Query<(&SlotStatus, &mut Text), Without<SlotTitle>>,
) {
    for (card, mut border) in &mut cards {
        *border = BorderColor::all(match slots.0[card.0] {
            Some(slot) => PLAYER_COLORS[slot.color],
            None => SLOT_INACTIVE,
        });
    }

    for (title, mut text) in &mut titles {
        text.0 = match slots.0[title.0] {
            Some(_) => format!("P{}", title.0 + 1),
            None => if title.0 != 0 && slots.0[title.0 - 1].is_none() { String::new() } else { String::from("Join") },
        };
    }

    for (status, mut text) in &mut statuses {
        text.0 = match slots.0[status.0] {
            Some(slot) => {
                let scheme = match slot.scheme {
                    PlayerControlScheme::Keyboard(idx) => format!("KEYBOARD {}", idx + 1),
                    PlayerControlScheme::Gamepad(_) => String::from("GAMEPAD"),
                };
                format!("{scheme}\n\n< {} >", COLOR_NAMES[slot.color])
            }
            None => join_prompt(&slots, status.0),
        };
    }
}

/// Subtitle of a free slot: the first one lists the ability keys that can still
/// join, the ones after it stay blank.
fn join_prompt(slots: &PlayerSlots, slot: usize) -> String {
    if slot != 0 && slots.0[slot - 1].is_none() {
        return String::new();
    }

    let mut buttons: Vec<String> = KEYBOARD_CONTROL_SCHEMES
        .iter()
        .enumerate()
        .filter(|(idx, _)| !slots.has_joined(PlayerControlScheme::Keyboard(*idx)))
        .map(|(_, scheme)| format!("{:?}", scheme.ability))
        .collect();
    buttons.push(String::from("Right Bumper"));

    buttons.join("\n-\n")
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
                TextColor(SLOT_INACTIVE),
                TextFont {
                    font_size: FontSize::Rem(1.25),
                    ..default()
                },
                TextLayout {
                    justify: Justify::Center,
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
                Text::new("SHAPE YOURSELF"),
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
                |_: On<Activate>, mut next: ResMut<NextState<GameState>>, slots: Res<PlayerSlots>| {
                    if slots.0.iter().filter(|x| x.is_some()).count() > 1 {
                        next.set(GameState::Arena);
                    }
                },
            );
            screen.spawn(ui::button("BACK")).observe(
                |_: On<Activate>, mut next: ResMut<NextState<GameState>>| {
                    next.set(GameState::Menu);
                },
            );
        });
}
