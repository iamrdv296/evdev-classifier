mod common;
use common::mock::Mock;

use evdev_classifier::{DeviceKind, Fixture, parse_device_kind};
use std::fs;
use std::path::Path;

#[test]
fn fixtures_return_expected_value() {
    let fixtures_dir = Path::new("tests/fixtures");

    assert!(fixtures_dir.exists(), "Missing tests/fixtures directory");

    let mut entries: Vec<_> = fs::read_dir(fixtures_dir)
        .unwrap_or_else(|e| panic!("Failed to read fixtures directory: {}", e))
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.is_file() && path.extension().and_then(|s| s.to_str()) == Some("json"))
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
        actual_kind, expected_kind,
        "Fixture {:?} ({}) failed classification. Expected {:?}, got {:?}",
        path, name, fixture.expected_kind, actual_kind
    );
}
