mod common;
use common::mock::Mock;

use evdev::{AbsoluteAxisCode, BusType, InputId, KeyCode, PropType, RelativeAxisCode};
use evdev_classifier::DeviceKind;
use serde::Deserialize;
use std::fs;
use std::path::Path;

#[derive(Debug, Deserialize, Clone)]
struct Fixture {
    info: FixtureInfo,
    expected_kind: Vec<String>,
}

#[derive(Debug, Deserialize, Clone)]
struct FixtureInfo {
    name: String,
    input_id: FixtureInputId,
    keys: Vec<u16>,
    relative_axes: Vec<u16>,
    absolute_axes: Vec<u16>,
    properties: Vec<u16>,
}

#[derive(Debug, Deserialize, Clone)]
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

#[test]
fn fixtures_return_expected_value() {
    let fixtures_dir = Path::new("tests/fixtures");

    assert!(
        fixtures_dir.exists(),
        "Missing tests/fixtures directory"
    );

    let mut entries: Vec<_> = fs::read_dir(fixtures_dir)
        .unwrap_or_else(|e| panic!("Failed to read fixtures directory: {}", e))
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            path.is_file()
                && path.extension().and_then(|s| s.to_str()) == Some("json")
        })
        .collect();

    entries.sort();

    assert!(
        !entries.is_empty(),
        "No JSON fixtures found in tests/fixtures"
    );

    for path in entries {
        test_single_fixture(&path);
    }
}

fn test_single_fixture(path: &Path) {
    let fixture = load_fixture(path);
    verify_fixture_classification(&fixture, path);
}

fn load_fixture(path: &Path) -> Fixture {
    let content = fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("Failed to read fixture {:?}: {}", path, e));

    serde_json::from_str(&content)
        .unwrap_or_else(|e| panic!("Failed to deserialize fixture {:?}: {}", path, e))
}

fn verify_fixture_classification(fixture: &Fixture, path: &Path) {
    let name = fixture.info.name.clone();
    let mock_device = Mock::from_fixture(fixture.info.clone());

    let actual_kind = evdev_classifier::classify_device(&mock_device);

    let mut expected_kind = DeviceKind::empty();

    for kind_name in &fixture.expected_kind {
        expected_kind |= parse_device_kind(kind_name);
    }

    assert_eq!(
        actual_kind,
        expected_kind,
        "Fixture {:?} ({}) failed classification. Expected {:?}, got {:?}",
        path,
        name,
        fixture.expected_kind,
        actual_kind
    );
}