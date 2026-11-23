
use std::{
    fs,
    path::{Path, PathBuf},
};

use clap::Parser;
use dialoguer::MultiSelect;
use evdev_classifier::{
    classifier::PROMINENCE, DeviceDiscovery, DeviceInfo, DeviceKind,
};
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

/// Identification information provided by the input subsystem.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceId {
    pub bus_type: u16,
    pub vendor: u16,
    pub product: u16,
    pub version: u16,
}

impl From<evdev::InputId> for DeviceId {
    fn from(id: evdev::InputId) -> Self {
        Self {
            bus_type: id.bus_type().0,
            vendor: id.vendor(),
            product: id.product(),
            version: id.version(),
        }
    }
}

/// A snapshot of the capabilities supported by an input device.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceSnapshot {
    pub name: Option<String>,
    pub input_id: DeviceId,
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
            input_id: info.input_id().into(),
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

/// Format hardware identification information for display.
fn format_device_id(id: &DeviceId) -> String {
    format!(
        "Bus: {:04X} | VID: {:04X} | PID: {:04X} | Version: {:04X}",
        id.bus_type, id.vendor, id.product, id.version
    )
}

/// Ask which classifications apply to a device.
fn ask_kind(
    info: &DeviceSnapshot,
) -> Result<Option<Vec<String>>, Box<dyn std::error::Error>> {
    let labels: Vec<String> = PROMINENCE
        .iter()
        .map(|&kind| kind_names(kind).join("|"))
        .collect();

    let name = info.name.as_deref().unwrap_or("<unnamed>");
    let id = format_device_id(&info.input_id);

    let selected = MultiSelect::new()
        .with_prompt(format!(
            "Device: {name}\n\
             {id}\n\
             Select all applicable device types\n\
             Space to select/unselect\n\
             Enter to continue\n\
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

    let expected_kind = ask_kind(&info)?;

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
                "input_id": {
                    "bus_type": 3,
                    "vendor": 1118,
                    "product": 1,
                    "version": 1
                },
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
                "input_id": {
                    "bus_type": 0,
                    "vendor": 0,
                    "product": 0,
                    "version": 0
                },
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
        assert_eq!(devices[0].info.input_id.vendor, 1118);
        assert_eq!(devices[0].info.input_id.product, 1);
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

    #[test]
    fn format_input_id() {
        let id = DeviceId {
            bus_type: 0x03,
            vendor: 0x046D,
            product: 0xC52B,
            version: 0x0111,
        };

        assert_eq!(
            format_device_id(&id),
            "Bus: 0003 | VID: 046D | PID: C52B | Version: 0111"
        );
    }
}

// IMPROVE THE MENU LATER