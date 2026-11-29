use crate::DeviceKind;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Fixture {
    pub info: FixtureInfo,
    pub expected_kind: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct FixtureInfo {
    pub name: String,
    pub input_id: FixtureInputId,
    pub keys: Vec<u16>,
    pub relative_axes: Vec<u16>,
    pub absolute_axes: Vec<u16>,
    pub properties: Vec<u16>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct FixtureInputId {
    pub bus_type: u16,
    pub vendor: u16,
    pub product: u16,
    pub version: u16,
}

pub fn parse_device_kind(name: &str) -> DeviceKind {
    match name {
        "KEYBOARD" => DeviceKind::KEYBOARD,
        "POWER_BUTTON" => DeviceKind::POWER_BUTTON,
        "SLEEP_BUTTON" => DeviceKind::SLEEP_BUTTON,
        "MEDIA_KEYS" => DeviceKind::MEDIA_KEYS,
        "PEN_TABLET" => DeviceKind::PEN_TABLET,
        "TOUCH_SCREEN" => DeviceKind::TOUCH_SCREEN,
        "TOUCH_PAD" => DeviceKind::TOUCH_PAD,
        "MOUSE" => DeviceKind::MOUSE,
        "POINTING_STICK" => DeviceKind::POINTING_STICK,
        "GAMEPAD" => DeviceKind::GAMEPAD,
        "JOYSTICK" => DeviceKind::JOYSTICK,
        "ACCELEROMETER" => DeviceKind::ACCELEROMETER,
        _ => panic!("Unknown device kind: {name}"),
    }
}

pub fn kind_to_str(kind: DeviceKind) -> &'static str {
    match kind {
        DeviceKind::KEYBOARD => "KEYBOARD",
        DeviceKind::POWER_BUTTON => "POWER_BUTTON",
        DeviceKind::SLEEP_BUTTON => "SLEEP_BUTTON",
        DeviceKind::MEDIA_KEYS => "MEDIA_KEYS",
        DeviceKind::PEN_TABLET => "PEN_TABLET",
        DeviceKind::TOUCH_SCREEN => "TOUCH_SCREEN",
        DeviceKind::TOUCH_PAD => "TOUCH_PAD",
        DeviceKind::MOUSE => "MOUSE",
        DeviceKind::POINTING_STICK => "POINTING_STICK",
        DeviceKind::GAMEPAD => "GAMEPAD",
        DeviceKind::JOYSTICK => "JOYSTICK",
        DeviceKind::ACCELEROMETER => "ACCELEROMETER",
        _ => "UNKNOWN",
    }
}
