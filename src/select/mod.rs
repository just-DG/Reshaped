//! Shape selection screen: players join one of the slots by pressing the
//! ability key of their control scheme, pick a color with move left/right and
//! press the ability key again when ready.

mod controls;

use bevy::{math::ops::ceil, platform::collections::HashSet, prelude::*, ui_widgets::Activate};

use crate::{
    arena::player::{COLOR_NAMES, COLORS_COUNT, GAMEPAD_CONTROL_SCHEMES, KEYBOARD_CONTROL_SCHEMES, PLAYER_COLORS, PlayerControlScheme}, state::GameState, ui,
};
use controls::{button_name, controls_text, join_button_name, key_name};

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
                    (change_colors, join_players, update_readiness)
                        .chain()
                        .run_if(in_state(GameState::Select)),
                    update_slots.run_if(resource_changed::<PlayerSlots>),
                ).chain(),
            );
    }
}

#[derive(Component, Default)]
struct ReadyCheck {
    pub start_time: f32,
    start_timer: f32,
}

fn update_readiness(
    slots: Res<PlayerSlots>,
    mut ready: Single<(&mut ReadyCheck, &mut Text)>,
    time: Res<Time>,
    mut next: ResMut<NextState<GameState>>,
) {
    if slots.can_start() {
        if ready.0.start_timer > 0. {
            ready.1.0 = format!("Starting in {}", ceil(ready.0.start_timer));
            ready.0.start_timer -= time.delta_secs();
        } else {
            next.set(GameState::Arena);
        }
    } else {
        ready.0.start_timer = ready.0.start_time;
        if !slots.0.iter().flatten().all(|slot| slot.ready) || slots.0.iter().flatten().count() == 0 { 
            ready.1.0 = String::from("Waiting for players...");
        } else if slots.0.iter().flatten().count() == 1 {
            ready.1.0 = String::from("Not enough players...");
        } else {
            ready.1.0 = String::from("Not enough teams...");
        }
    }
}

/// A joined player's choices.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slot {
    pub scheme: PlayerControlScheme,
    pub color: usize,
    pub ready: bool,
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
            *slot = Some(Slot { scheme, color, ready: false });
        }
    }

    fn toggle_ready(&mut self, scheme: PlayerControlScheme) {
        if let Some(slot) = self.0.iter_mut().flatten().find(|slot| slot.scheme == scheme) {
            slot.ready = !slot.ready;
        }
    }

    /// At least two players with at least two different colors joined and everyone is ready.
    pub fn can_start(&self) -> bool {
        self.0.iter().flatten().count() > 1
        && self.0.iter().flatten().all(|slot| slot.ready)
        && self.0.iter().flatten().map(|x| x.color).collect::<HashSet<_>>().iter().count() > 1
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

#[derive(Component)]
struct SlotControls(usize);

#[derive(Component)]
struct SlotReady(usize);

fn reset_slots(mut slots: ResMut<PlayerSlots>) {
    *slots = PlayerSlots::default();
}

/// The join button joins first, then toggles ready.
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
        .filter(|(_, pad)| pad.just_pressed(GAMEPAD_CONTROL_SCHEMES.join))
        .map(|(entity, _)| PlayerControlScheme::Gamepad(entity));

    for scheme in keyboards.chain(pads) {
        if slots.has_joined(scheme) {
            slots.toggle_ready(scheme);
        } else if slots.can_join(scheme) {
            slots.join(scheme);
        }
    }
}

/// Joined players cycle through the colors with move left/right until ready.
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
        if slot.ready || left == right {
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
    } else if x.abs() <= 0.25 {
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
    mut titles: Query<(&SlotTitle, &mut Text)>,
    mut statuses: Query<(&SlotStatus, &mut Text, &mut TextColor), Without<SlotTitle>>,
    mut controls: Query<(&SlotControls, &mut Text, &mut Node), (Without<SlotTitle>, Without<SlotStatus>)>,
    mut readies: Query<
        (&SlotReady, &mut Text, &mut TextColor, &mut Node),
        (Without<SlotTitle>, Without<SlotStatus>, Without<SlotControls>),
    >,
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

    for (status, mut text, mut color) in &mut statuses {
        color.0 = match slots.0[status.0] {
            Some(slot) => PLAYER_COLORS[slot.color],
            None => SLOT_INACTIVE,
        };
        text.0 = match slots.0[status.0] {
            Some(slot) => format!("< {} >", COLOR_NAMES[slot.color]),
            None => join_prompt(&slots, status.0),
        };
    }

    for (control, mut text, mut node) in &mut controls {
        node.display = Display::None;
        if let Some(slot) = slots.0[control.0] {
            node.display = Display::Flex;
            text.0 = controls_text(slot.scheme);
        }
    }

    for (ready, mut text, mut color, mut node) in &mut readies {
        node.display = Display::None;
        if let Some(slot) = slots.0[ready.0] {
            node.display = Display::Flex;
            (text.0, color.0) = if slot.ready {
                (String::from("READY!"), PLAYER_COLORS[slot.color])
            } else {
                (format!("Press {} to be ready!", join_button_name(slot.scheme)), SLOT_INACTIVE)
            };
        }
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
        .map(|(_, scheme)| key_name(scheme.ability))
        .collect();
    buttons.push(button_name(GAMEPAD_CONTROL_SCHEMES.join));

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
            (
                SlotControls(idx),
                Text::default(),
                TextFont {
                    font_size: FontSize::Rem(1.),
                    ..default()
                },
            ),
            (
                SlotReady(idx),
                Text::default(),
                TextColor(SLOT_INACTIVE),
                TextFont {
                    font_size: FontSize::Rem(1.1),
                    ..default()
                },
                TextLayout::justify(Justify::Center),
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

            screen.spawn((
                ReadyCheck {
                    start_time: 5.,
                    ..default()
                },
                Text::new("Waiting for players..."),
                TextFont {
                    font_size: FontSize::Rem(3.),
                    ..default()
                },
            ));
            screen.spawn(ui::button("BACK")).observe(
                |_: On<Activate>, mut next: ResMut<NextState<GameState>>| {
                    next.set(GameState::Menu);
                },
            );
        });
}
