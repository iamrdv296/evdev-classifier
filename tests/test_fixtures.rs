mod common;
use common::mock::Mock;

use evdev::{AbsoluteAxisCode, BusType, InputId, KeyCode, PropType, RelativeAxisCode};
use evdev_classifier::{DeviceKind, classify_device};
use serde::Deserialize;
use std::fs;
use std::path::Path;

#[derive(Debug, Deserialize)]
struct Fixture {
    info: FixtureInfo,
    expected_kind: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct FixtureInfo {
    name: String,
    input_id: FixtureInputId,
    keys: Vec<u16>,
    relative_axes: Vec<u16>,
    absolute_axes: Vec<u16>,
    properties: Vec<u16>,
}

#[derive(Debug, Deserialize)]
struct FixtureInputId {
    bus_type: u16,
    vendor: u16,
    product: u16,
    version: u16,
}

impl Mock {
    fn from_fixture(fixture: FixtureInfo) -> Self {
        let keys = fixture.keys.into_iter().map(KeyCode).collect();

        let rel = fixture
            .relative_axes
            .into_iter()
            .map(RelativeAxisCode)
            .collect();

        let abs = fixture
            .absolute_axes
            .into_iter()
            .map(AbsoluteAxisCode)
            .collect();

        let props = fixture.properties.into_iter().map(PropType).collect();

        let input_id = InputId::new(
            BusType(fixture.input_id.bus_type),
            fixture.input_id.vendor,
            fixture.input_id.product,
            fixture.input_id.version,
        );

        Self::from(Some(keys), Some(rel), Some(abs), props, input_id)
    }
}

fn parse_device_kind(name: &str) -> DeviceKind {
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
