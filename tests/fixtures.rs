mod common;

use common::mock::Mock;
use evdev_classifier::{DeviceKind, Fixture, FixtureInfo, FixtureInputId, parse_device_kind};
use std::fs;
use std::path::Path;

#[test]
fn fixtures_return_expected_value() {
    let fixtures_dir = Path::new("tests/fixtures");

    // Real-device snapshots are optional. CI and clean clones must work
    // without requiring contributors to have particular hardware.
    if !fixtures_dir.exists() {
        return;
    }

    let mut entries: Vec<_> = fs::read_dir(fixtures_dir)
        .unwrap_or_else(|e| panic!("Failed to read fixtures directory: {e}"))
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.is_file() && path.extension().and_then(|s| s.to_str()) == Some("json"))
        .collect();

    entries.sort();

    // Hardware snapshots are collected by running jsonsify. A clean clone
    // may not contain any yet, so ordinary CI does not depend on input hardware.
    for path in entries {
        test_single_fixture(&path);
    }
}

fn test_single_fixture(path: &Path) {
    let fixture = load_fixture(path);
    verify_fixture_classification(&fixture, path);
}

fn load_fixture(path: &Path) -> Fixture {
    let content =
        fs::read_to_string(path).unwrap_or_else(|e| panic!("Failed to read fixture {path:?}: {e}"));

    serde_json::from_str(&content)
        .unwrap_or_else(|e| panic!("Failed to deserialize fixture {path:?}: {e}"))
}

fn verify_fixture_classification(fixture: &Fixture, path: &Path) {
    assert!(
        !fixture.expected_kind.is_empty(),
        "Fixture {path:?} ({}) has no expected classifications",
        fixture.info.name
    );

    let actual_kind = evdev_classifier::classify_device(&Mock::from_fixture(fixture.info.clone()));

    let expected_kind =
        fixture
            .expected_kind
            .iter()
            .fold(DeviceKind::empty(), |expected, kind_name| {
                let kind = parse_device_kind(kind_name).unwrap_or_else(|| {
                    panic!(
                        "Fixture {path:?} ({}) contains unknown device kind {kind_name:?}",
                        fixture.info.name
                    )
                });
                expected | kind
            });

    // A snapshot records the classifications that must remain true.
    // Other valid classifications may be added as the classifier grows.
    assert!(
        actual_kind.contains(expected_kind),
        "Fixture {path:?} ({}) failed classification. Expected at least {:?}, got {:?}",
        fixture.info.name,
        fixture.expected_kind,
        actual_kind
    );
}

#[test]
fn fixture_expected_kinds_can_be_a_subset_of_actual_kinds() {
    let fixture = Fixture {
        info: FixtureInfo {
            name: "Synthetic power button with volume key".to_string(),
            input_id: FixtureInputId {
                bus_type: 3,
                vendor: 0,
                product: 0,
                version: 0,
            },
            // KEY_POWER (116) and KEY_VOLUMEUP (115).
            keys: vec![116, 115],
            relative_axes: vec![],
            absolute_axes: vec![],
            properties: vec![],
        },
        expected_kind: vec!["POWER_BUTTON".to_string()],
    };

    verify_fixture_classification(&fixture, Path::new("<synthetic>"));
}

#[test]
fn deserialization_works() {
    let fixture = Fixture {
        info: FixtureInfo {
            name: "Test Fixture".to_string(),
            input_id: FixtureInputId {
                bus_type: 0,
                vendor: 0,
                product: 0,
                version: 0,
            },
            keys: vec![],
            relative_axes: vec![],
            absolute_axes: vec![],
            properties: vec![],
        },
        expected_kind: vec![
            "EXPECTED_1".to_string(),
            "EXPECTED_2".to_string(),
        ],
    };

    let json = serde_json::to_string_pretty(&fixture).unwrap();
    let deserialized: Fixture = serde_json::from_str(&json).unwrap();

    assert_eq!(deserialized, fixture);
}