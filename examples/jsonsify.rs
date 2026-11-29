use evdev_classifier::{
    classify_device, kind_to_str, DeviceDiscovery, DeviceKind, Fixture, FixtureInfo,
    FixtureInputId,
};
use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

const DEFAULT_OUTPUT_DIR: &str = "tests/fixtures";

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
    let output_dir = parse_output_dir()?;
    fs::create_dir_all(&output_dir)?;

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

    println!("Found {} device(s).", discovery.devices.len());
    println!("Output directory: {}", output_dir.display());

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

        let keys = dev
            .supported_keys()
            .map(|set| set.iter().map(|key| key.0).collect())
            .unwrap_or_default();

        let relative_axes = dev
            .supported_relative_axes()
            .map(|set| set.iter().map(|axis| axis.0).collect())
            .unwrap_or_default();

        let absolute_axes = dev
            .supported_absolute_axes()
            .map(|set| set.iter().map(|axis| axis.0).collect())
            .unwrap_or_default();

        let properties = dev.properties().iter().map(|property| property.0).collect();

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

        let file_path = unique_output_path(&output_dir, name, i + 1);
        let json_content =
            serde_json::to_string_pretty(&fixture).map_err(io::Error::other)?;

        fs::write(&file_path, json_content)?;
        println!("Saved fixture to {}", file_path.display());

        generated += 1;
    }

    println!("\n----------------------------------------");
    println!(
        "Done! Generated {generated} fixture(s) in {}.",
        output_dir.display()
    );

    Ok(())
}

fn parse_output_dir() -> io::Result<PathBuf> {
    let mut args = env::args_os().skip(1);
    let mut output_dir = PathBuf::from(DEFAULT_OUTPUT_DIR);

    while let Some(arg) = args.next() {
        if arg == "--help" || arg == "-h" {
            println!(
                "Usage: cargo run --example jsonsify -- [--output-dir <directory>]\n\n\
                 Options:\n\
                 --output-dir <directory>  Directory where JSON snapshots are written\n\
                 -h, --help                Print this help"
            );
            std::process::exit(0);
        }

        if arg == "--output-dir" {
            let Some(path) = args.next() else {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "missing directory after --output-dir",
                ));
            };
            output_dir = PathBuf::from(path);
        } else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("unknown argument: {}", arg.to_string_lossy()),
            ));
        }
    }

    Ok(output_dir)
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
        println!("You can enter multiple space-separated numbers (e.g. '1 4').");
        println!("\nWarning: automatic classification is not independent ground truth.");
        println!("Review automatically selected kinds before using fixtures as regression tests.");

        print!("Enter choice [default: auto]: ");
        io::stdout().flush()?;

        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        let input = input.trim();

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

            println!("Using automatic classification: {kinds:?}");
            return Ok(Some(kinds));
        }

        if input == "0" {
            return Ok(None);
        }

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
                        "Invalid option '{idx}'. Choose between 1 and {}.",
                        ALL_DEVICE_KINDS.len()
                    );
                    valid = false;
                    break;
                }
                Err(_) => {
                    println!("Invalid input '{part}'. Expected a number.");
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
    let safe_name: String = name
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect();

    let mut cleaned_name = String::new();
    let mut last_underscore = false;

    for character in safe_name.chars() {
        if character == '_' {
            if !last_underscore {
                cleaned_name.push(character);
            }
            last_underscore = true;
        } else {
            cleaned_name.push(character);
            last_underscore = false;
        }
    }

    let cleaned_name = cleaned_name.trim_matches('_');
    let base_name = if cleaned_name.is_empty() {
        format!("device_{device_index}")
    } else {
        format!("{device_index}_{cleaned_name}")
    };

    let mut suffix = 1;

    loop {
        let filename = if suffix == 1 {
            format!("{base_name}.json")
        } else {
            format!("{base_name}_{suffix}.json")
        };

        let path = output_dir.join(filename);
        if !path.exists() {
            return path;
        }

        suffix += 1;
    }
}
