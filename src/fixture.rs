use crate::DeviceKind;
use serde::{Deserialize, Serialize};

/// A serialized snapshot of an input device and its expected classifications.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct Fixture {
    pub info: FixtureInfo,
    pub expected_kind: Vec<String>,
}

/// The capabilities needed to reconstruct a device for classification tests.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct FixtureInfo {
    pub name: String,
    pub input_id: FixtureInputId,
    pub keys: Vec<u16>,
    pub relative_axes: Vec<u16>,
    pub absolute_axes: Vec<u16>,
    pub properties: Vec<u16>,
}

/// The raw Linux input ID fields for a device.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub struct FixtureInputId {
    pub bus_type: u16,
    pub vendor: u16,
    pub product: u16,
    pub version: u16,
}

/// Parses a serialized device-kind name.
///
/// Returns None for names that are not recognized by this crate. This
/// allows callers to report invalid fixture data without panicking.
pub fn parse_device_kind(name: &str) -> Option<DeviceKind> {
    Some(match name {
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
        _ => return None,
    })
}

/// Converts a single known device-kind flag to its serialized name.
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_known_device_kinds() {
        assert_eq!(parse_device_kind("KEYBOARD"), Some(DeviceKind::KEYBOARD));
        assert_eq!(
            parse_device_kind("POWER_BUTTON"),
            Some(DeviceKind::POWER_BUTTON)
        );
    }

    #[test]
    fn rejects_unknown_device_kinds() {
        assert_eq!(parse_device_kind("NOT_A_DEVICE_KIND"), None);
    }
}
