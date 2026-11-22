use std::{
    fs,
    path::{Path, PathBuf},
};

use clap::Parser;
use dialoguer::MultiSelect;
use evdev_classifier::{DeviceDiscovery, DeviceInfo, DeviceKind, classifier::PROMINENCE};
use serde::{Deserialize, Serialize};

#[derive(Parser, Debug)]
#[command(
    name = "evdev-get-devices",
    version,
    about = "Discover available evdev devices"
)]
struct Args {
    /// Directory or device path to search
    #[arg(short, long)]
    path: Option<PathBuf>,

    /// Directory where output will be stored
    #[arg(short, long, default_value = ".")]
    output: PathBuf,
}

/// A snapshot of the capabilities supported by an input device.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceSnapshot {
    pub name: Option<String>,
    pub keys: Vec<u16>,
    pub relative_axes: Vec<u16>,
    pub absolute_axes: Vec<u16>,
    pub properties: Vec<u16>,
}

/// A device snapshot paired with its expected classifications.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClassifiedDevice {
    pub info: DeviceSnapshot,
    pub expected_kind: Vec<String>,
}

impl<T: DeviceInfo + ?Sized> From<&T> for DeviceSnapshot {
    fn from(info: &T) -> Self {
        Self {
            name: info.name().map(str::to_owned),
            keys: sorted(
                info.supported_keys()
                    .map(|keys| keys.iter().map(|key| key.code()).collect())
                    .unwrap_or_default(),
            ),
            relative_axes: sorted(
                info.supported_relative_axes()
                    .map(|axes| axes.iter().map(|axis| axis.0).collect())
                    .unwrap_or_default(),
            ),
            absolute_axes: sorted(
                info.supported_absolute_axes()
                    .map(|axes| axes.iter().map(|axis| axis.0).collect())
                    .unwrap_or_default(),
            ),
            properties: sorted(
                info.properties()
                    .iter()
                    .map(|property| property.0)
                    .collect(),
            ),
        }
    }
}

/// Sort capability codes for consistent dataset output.
fn sorted(mut codes: Vec<u16>) -> Vec<u16> {
    codes.sort_unstable();
    codes
}

/// Return the individual flag names contained in a device kind.
fn kind_names(kind: DeviceKind) -> Vec<String> {
    kind.iter_names().map(|(name, _)| name.to_owned()).collect()
}

/// Ask which classifications apply to a device.
fn ask_kind(name: &str) -> Result<Option<Vec<String>>, Box<dyn std::error::Error>> {
    let labels: Vec<String> = PROMINENCE
        .iter()
        .map(|&kind| kind_names(kind).join("|"))
        .collect();

    let selected = MultiSelect::new()
        .with_prompt(format!(
            "Device type for \"{name}\" (select all that apply)
                Space to select/unselect
                Enter to go to next
                Esc to go back"
        ))
        .items(&labels)
        .interact_opt()?;

    let Some(selected) = selected else {
        return Ok(None);
    };

    let kind = selected
        .into_iter()
        .map(|index| PROMINENCE[index])
        .fold(DeviceKind::empty(), |current, selected| current | selected);

    Ok(Some(kind_names(kind)))
}

/// Capture a device snapshot and its expected classifications.
fn classify_device<D: DeviceInfo>(
    device: &D,
) -> Result<Option<ClassifiedDevice>, Box<dyn std::error::Error>> {
    let info = DeviceSnapshot::from(device);

    let expected_kind = ask_kind(info.name.as_deref().unwrap_or("<unnamed>"))?;

    Ok(expected_kind.map(|expected_kind| ClassifiedDevice {
        info,
        expected_kind,
    }))
}

/// Save collected device samples as a JSON array.
fn save_devices(
    devices: &[ClassifiedDevice],
    output_dir: &Path,
) -> Result<PathBuf, Box<dyn std::error::Error>> {
    fs::create_dir_all(output_dir)?;

    let file = output_dir.join("devices.json");

    fs::write(&file, serde_json::to_vec_pretty(devices)?)?;

    Ok(file)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    let discovery = DeviceDiscovery::from_path(args.path.as_deref())?;

    println!("Found {} device(s).", discovery.devices.len());

    let mut classified = Vec::new();
    let mut index = 0;
    
    while index < discovery.devices.len() {
        match classify_device(&discovery.devices[index])? {
            Some(device) => {
                classified.push(device);
                index += 1;
            }
            None => {
                if index > 0 {
                    index -= 1;
                    classified.pop();
                }
            }
        }
    }

    let file = save_devices(&classified, &args.output)?;

    println!("Saved {} device(s) to {}", classified.len(), file.display());

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"
    [
        {
            "info": {
                "name": "Test Keyboard",
                "keys": [1, 2, 3],
                "relative_axes": [],
                "absolute_axes": [],
                "properties": [0]
            },
            "expected_kind": ["KEYBOARD", "MEDIA_KEYS"]
        },
        {
            "info": {
                "name": null,
                "keys": [],
                "relative_axes": [],
                "absolute_axes": [],
                "properties": []
            },
            "expected_kind": []
        }
    ]
    "#;

    #[test]
    fn deserialize_dataset() {
        let devices: Vec<ClassifiedDevice> = serde_json::from_str(SAMPLE).unwrap();

        assert_eq!(devices.len(), 2);
        assert_eq!(devices[0].info.name.as_deref(), Some("Test Keyboard"));
        assert_eq!(devices[0].expected_kind, ["KEYBOARD", "MEDIA_KEYS"]);
        assert!(devices[1].expected_kind.is_empty());
    }

    #[test]
    fn serialize_and_deserialize_dataset() {
        let devices: Vec<ClassifiedDevice> = serde_json::from_str(SAMPLE).unwrap();

        let json = serde_json::to_string(&devices).unwrap();

        let deserialized: Vec<ClassifiedDevice> = serde_json::from_str(&json).unwrap();

        assert_eq!(devices, deserialized);
    }

    #[test]
    fn deserialize_empty_dataset() {
        let devices: Vec<ClassifiedDevice> = serde_json::from_str("[]").unwrap();

        assert!(devices.is_empty());
    }

    #[test]
    fn sort_capabilities() {
        assert_eq!(sorted(vec![30, 1, 12, 2]), vec![1, 2, 12, 30]);
    }
}
