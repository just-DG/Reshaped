//! Turns control schemes into text for the player slots.

use bevy::prelude::*;

use crate::arena::player::{GAMEPAD_CONTROL_SCHEMES, KEYBOARD_CONTROL_SCHEMES, PlayerControlScheme};

/// One line per action, e.g. "Move    W A S D".
pub fn controls_text(scheme: PlayerControlScheme) -> String {
    let (movement, shoot, ability, swap) = match scheme {
        PlayerControlScheme::Keyboard(idx) => {
            let keys = &KEYBOARD_CONTROL_SCHEMES[idx];
            (
                key_group([keys.move_up, keys.move_left, keys.move_down, keys.move_right]),
                key_group([keys.shoot_up, keys.shoot_left, keys.shoot_down, keys.shoot_right]),
                key_name(keys.ability),
                key_name(keys.swap_weapon),
            )
        }
        PlayerControlScheme::Gamepad(_) => {
            let pad = &GAMEPAD_CONTROL_SCHEMES;
            let movement = button_group([pad.move_up, pad.move_left, pad.move_down, pad.move_right]);
            (
                format!("{movement} / Stick"),
                button_group([pad.shoot_up, pad.shoot_left, pad.shoot_down, pad.shoot_right]),
                button_name(pad.ability),
                button_name(pad.swap_weapon),
            )
        }
    };

    format!("Move    {movement}\nShoot   {shoot}\nAbility {ability}\nSwap    {swap}")
}

/// The button that joins and toggles ready.
pub fn join_button_name(scheme: PlayerControlScheme) -> String {
    match scheme {
        PlayerControlScheme::Keyboard(idx) => key_name(KEYBOARD_CONTROL_SCHEMES[idx].ability),
        PlayerControlScheme::Gamepad(_) => button_name(GAMEPAD_CONTROL_SCHEMES.join),
    }
}

pub fn key_name(key: KeyCode) -> String {
    let name = format!("{key:?}");
    if let Some(number) = name.strip_prefix("Numpad") {
        return format!("Num {number}");
    }
    ["Key", "Digit", "Arrow"]
        .iter()
        .find_map(|prefix| name.strip_prefix(prefix))
        .unwrap_or(&name)
        .to_string()
}

pub fn button_name(button: GamepadButton) -> String {
    match button {
        GamepadButton::LeftTrigger => String::from("Left Bumper"),
        GamepadButton::RightTrigger => String::from("Right Bumper"),
        GamepadButton::LeftTrigger2 => String::from("Left Trigger"),
        GamepadButton::RightTrigger2 => String::from("Right Trigger"),
        GamepadButton::South => String::from("South Button"),
        other => format!("{other:?}"),
    }
}

/// Names four keys given as up, left, down, right.
fn key_group(keys: [KeyCode; 4]) -> String {
    use KeyCode::*;
    if keys == [ArrowUp, ArrowLeft, ArrowDown, ArrowRight] {
        return String::from("Arrows");
    }

    let names = keys.map(key_name);
    // "Num 8 4 5 6" instead of repeating "Num" for every key.
    if names.iter().all(|name| name.starts_with("Num ")) {
        return format!("Num {}", names.map(|name| name.replace("Num ", "")).join(" "));
    }
    names.join(" ")
}

/// Names four buttons given as up, left, down, right.
fn button_group(buttons: [GamepadButton; 4]) -> String {
    use GamepadButton::*;
    match buttons {
        [DPadUp, DPadLeft, DPadDown, DPadRight] => String::from("D-Pad"),
        [North, West, South, East] => String::from("Face Buttons"),
        other => other.map(button_name).join(" "),
    }
}
