
use evdev_classifier::{
    classify_device, kind_to_str, DeviceDiscovery, DeviceKind, Fixture, FixtureInfo,
    FixtureInputId,
};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

const ALL_DEVICE_KINDS: &[DeviceKind] = &[
    DeviceKind::KEYBOARD,
    DeviceKind::POWER_BUTTON,
    DeviceKind::SLEEP_BUTTON,
    DeviceKind::MEDIA_KEYS,
    DeviceKind::PEN_TABLET,
    DeviceKind::TOUCH_SCREEN,
    DeviceKind::TOUCH_PAD,
    DeviceKind::MOUSE,
    DeviceKind::POINTING_STICK,
    DeviceKind::GAMEPAD,
    DeviceKind::JOYSTICK,
    DeviceKind::ACCELEROMETER,
];

fn main() -> io::Result<()> {
    let output_dir = Path::new(".");
    
    println!("Discovering input devices on system...");
    let discovery = DeviceDiscovery::from_path(None)?;

    if discovery.devices.is_empty() {
        println!("No input devices found in /dev/input (or permission denied).");

        if !discovery.skipped.is_empty() {
            println!(
                "Skipped {} devices due to permission errors.",
                discovery.skipped.len()
            );
        }

        return Ok(());
    }

    println!("Found {} devices:", discovery.devices.len());

    let mut generated = 0;

    for (i, dev) in discovery.devices.iter().enumerate() {
        let name = dev.name().unwrap_or("Unknown Device");
        let phys = dev.physical_path().unwrap_or("unknown path");
        let auto_kind = classify_device(dev);

        println!("\n----------------------------------------");
        println!("[{}] Name: {}", i + 1, name);
        println!("    Physical Path: {}", phys);
        println!("    Auto-classified kind: {:?}", auto_kind);

        let input_id = dev.input_id();

        // Collect device capabilities
        let keys: Vec<u16> = dev
            .supported_keys()
            .map(|s| s.iter().map(|k| k.0).collect())
            .unwrap_or_default();

        let relative_axes: Vec<u16> = dev
            .supported_relative_axes()
            .map(|s| s.iter().map(|r| r.0).collect())
            .unwrap_or_default();

        let absolute_axes: Vec<u16> = dev
            .supported_absolute_axes()
            .map(|s| s.iter().map(|a| a.0).collect())
            .unwrap_or_default();

        let properties: Vec<u16> =
            dev.properties().iter().map(|p| p.0).collect();

        // Ask the user for the expected device kinds
        let selected_kinds = match select_device_kinds(auto_kind)? {
            Some(kinds) => kinds,
            None => {
                println!("Skipped.");
                continue;
            }
        };

        let fixture = Fixture {
            info: FixtureInfo {
                name: name.to_string(),
                input_id: FixtureInputId {
                    bus_type: input_id.bus_type().0,
                    vendor: input_id.vendor(),
                    product: input_id.product(),
                    version: input_id.version(),
                },
                keys,
                relative_axes,
                absolute_axes,
                properties,
            },
            expected_kind: selected_kinds,
        };

        // Generate a unique filename
        let file_path = unique_output_path(output_dir, name, i + 1);

        // Serialize fixture
        let json_content = serde_json::to_string_pretty(&fixture)
            .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;

        // Save fixture
        fs::write(&file_path, json_content)?;

        println!("Saved fixture to {:?}", file_path);

        generated += 1;
    }

    println!("\n----------------------------------------");
    println!("Done! Generated {} fixture(s) in the current directory.", generated);

    Ok(())
}

fn select_device_kinds(
    auto_kind: DeviceKind,
) -> io::Result<Option<Vec<String>>> {
    loop {
        println!("\nSelect device kind(s) for this device:");
        println!("Available options:");

        for (idx, &kind) in ALL_DEVICE_KINDS.iter().enumerate() {
            println!("  {:2}. {}", idx + 1, kind_to_str(kind));
        }

        println!("  0. Skip this device");

        println!(
            "\nPress Enter to use automatic classification: {:?}",
            auto_kind
        );

        println!(
            "You can enter multiple space-separated numbers (e.g. '1 4')."
        );

        println!(
            "\nWarning: automatic classification is not independent ground truth."
        );
        println!("Review automatically selected kinds before using fixtures as regression tests.");

        print!("Enter choice [default: auto]: ");
        io::stdout().flush()?;

        let mut input = String::new();
        io::stdin().read_line(&mut input)?;

        let input = input.trim();

        // Empty input: use automatic classification
        if input.is_empty() {
            let kinds: Vec<String> = ALL_DEVICE_KINDS
                .iter()
                .filter(|&&kind| auto_kind.contains(kind))
                .map(|&kind| kind_to_str(kind).to_string())
                .collect();

            if kinds.is_empty() {
                println!(
                    "Automatic classification returned no kinds. \
                     Please select manually or skip this device."
                );
                continue;
            }

            println!("Using automatic classification: {:?}", kinds);
            return Ok(Some(kinds));
        }

        // Skip device
        if input == "0" {
            return Ok(None);
        }

        // Parse and validate every selection
        let mut indices = Vec::new();
        let mut valid = true;

        for part in input.split_whitespace() {
            match part.parse::<usize>() {
                Ok(idx) if (1..=ALL_DEVICE_KINDS.len()).contains(&idx) => {
                    if !indices.contains(&idx) {
                        indices.push(idx);
                    }
                }
                Ok(0) => {
                    println!("Option 0 cannot be combined with other selections.");
                    valid = false;
                    break;
                }
                Ok(idx) => {
                    println!(
                        "Invalid option '{}'. Choose between 1 and {}.",
                        idx,
                        ALL_DEVICE_KINDS.len()
                    );
                    valid = false;
                    break;
                }
                Err(_) => {
                    println!("Invalid input '{}'. Expected a number.", part);
                    valid = false;
                    break;
                }
            }
        }

        if !valid {
            continue;
        }

        let kinds = indices
            .into_iter()
            .map(|idx| kind_to_str(ALL_DEVICE_KINDS[idx - 1]).to_string())
            .collect::<Vec<_>>();

        if kinds.is_empty() {
            println!("No kinds selected. Please try again.");
            continue;
        }

        return Ok(Some(kinds));
    }
}

fn unique_output_path(
    output_dir: &Path,
    name: &str,
    device_index: usize,
) -> PathBuf {
    // Sanitize device name
    let safe_name: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect();

    // Collapse consecutive underscores
    let mut cleaned_name = String::new();
    let mut last_underscore = false;

    for c in safe_name.chars() {
        if c == '_' {
            if !last_underscore {
                cleaned_name.push(c);
            }
            last_underscore = true;
        } else {
            cleaned_name.push(c);
            last_underscore = false;
        }
    }

    let cleaned_name = cleaned_name.trim_matches('_');

    let base_name = if cleaned_name.is_empty() {
        format!("device_{}", device_index)
    } else {
        format!("{}_{}", device_index, cleaned_name)
    };

    // Find an unused filename
    let mut suffix = 1;

    loop {
        let filename = if suffix == 1 {
            format!("{}.json", base_name)
        } else {
            format!("{}_{}.json", base_name, suffix)
        };

        let path = output_dir.join(filename);

        if !path.exists() {
            return path;
        }

        suffix += 1;
    }
}
