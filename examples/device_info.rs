
use evdev::{Device, EventType};
use evdev_classifier::{classifier::PROMINENCE, classify_device, kind_to_str};
use std::{
    collections::HashMap,
    env,
    error::Error,
    path::Path,
};

fn main() {
    if let Err(e) = run() {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = env::args_os().collect();

    if args.len() < 2 {
        eprintln!("Usage: cargo run --example device_info -- <path_to_input_device>");
        eprintln!("Example: cargo run --example device_info -- /dev/input/event0");
        return Err("Missing device path".into());
    }

    let path = Path::new(&args[1]);

    println!("Opening device at: {} ...", path.display());

    let device = Device::open(path)?;

    print_device_info(&device, path);

    Ok(())
}

fn print_device_info(device: &Device, path: &Path) {
    print_identity(device, path);
    print_classification(device);
    print_capability_summary(device);

    print_events(device);
    print_properties(device);
    print_keys(device);
    print_absolute_axes(device);
    print_relative_axes(device);
    print_leds(device);
    print_sounds(device);
}

fn print_identity(device: &Device, path: &Path) {
    let input_id = device.input_id();

    println!("\n========================================");
    println!("Device Identification");
    println!("========================================");

    println!("Name          : {}", device.name().unwrap_or("Unknown Device"));
    println!("Path          : {}", path.display());
    println!("Physical Path : {}", device.physical_path().unwrap_or("Unknown physical path"));
    println!("Unique Name   : {}", device.unique_name().unwrap_or("Unknown unique name"));

    println!(
        "Input ID      : Bus=0x{:04x}, Vendor=0x{:04x}, Product=0x{:04x}, Version=0x{:04x}",
        input_id.bus_type().0,
        input_id.vendor(),
        input_id.product(),
        input_id.version()
    );
}

fn print_classification(device: &Device) {
    let kind = classify_device(device);

    println!("\n----------------------------------------");
    println!("Classification");
    println!("----------------------------------------");

    if kind.is_empty() {
        println!("Detected      : None (no known device kind matched)");
        println!("Raw Bitflag   : 0x{:x}", kind.bits());
        return;
    }

    let matched: Vec<_> = PROMINENCE
        .iter()
        .filter(|&&k| kind.contains(k))
        .filter_map(|&k| Some(kind_to_str(k)))
        .collect();

    println!("Detected      : {}", matched.join(" | "));
    println!("Raw Bitflag   : 0x{:x}", kind.bits());
}

fn print_capability_summary(device: &Device) {
    println!("\n----------------------------------------");
    println!("Capability Summary");
    println!("----------------------------------------");

    println!(
        "Properties        : {}",
        device.properties().iter().count()
    );

    println!(
        "Keys & Buttons    : {}",
        device.supported_keys().map_or(0, |s| s.iter().count())
    );

    println!(
        "Absolute Axes     : {}",
        device.supported_absolute_axes().map_or(0, |s| s.iter().count())
    );

    println!(
        "Relative Axes     : {}",
        device.supported_relative_axes().map_or(0, |s| s.iter().count())
    );

    println!(
        "LEDs              : {}",
        device.supported_leds().map_or(0, |s| s.iter().count())
    );

    println!(
        "Sounds            : {}",
        device.supported_sounds().map_or(0, |s| s.iter().count())
    );
}

fn print_codes<T>(
    title: &str,
    codes: Vec<T>,
    raw_code: impl Fn(&T) -> u16,
)
where
    T: std::fmt::Debug,
{
    println!("\n----------------------------------------");
    println!("{} ({})", title, codes.len());
    println!("----------------------------------------");

    if codes.is_empty() {
        println!("  (none)");
        return;
    }

    for code in codes {
        println!("  - {:?} ({})", code, raw_code(&code));
    }
}

fn print_events(device: &Device) {
    print_codes(
        "Event Types",
        device.supported_events().iter().collect(),
        |event: &EventType| event.0,
    );
}

fn print_properties(device: &Device) {
    print_codes(
        "Properties",
        device.properties().iter().collect(),
        |prop| prop.0,
    );
}

fn print_keys(device: &Device) {
    let keys = device
        .supported_keys()
        .map(|s| s.iter().collect())
        .unwrap_or_default();

    print_codes("Keys & Buttons", keys, |key| key.0);
}

fn print_relative_axes(device: &Device) {
    let axes = device
        .supported_relative_axes()
        .map(|s| s.iter().collect())
        .unwrap_or_default();

    print_codes("Relative Axes", axes, |axis| axis.0);
}

fn print_absolute_axes(device: &Device) {
    let axes: Vec<_> = device
        .supported_absolute_axes()
        .map(|s| s.iter().collect())
        .unwrap_or_default();

    println!("\n----------------------------------------");
    println!("Absolute Axes ({})", axes.len());
    println!("----------------------------------------");

    if axes.is_empty() {
        println!("  (none)");
        return;
    }

    let abs_info_map: HashMap<_, _> = device
        .get_absinfo()
        .map(|iter| iter.collect())
        .unwrap_or_default();

    for axis in axes {
        if let Some(info) = abs_info_map.get(&axis) {
            println!(
                "  - {:?} (code: {})",
                axis,
                axis.0
            );

            println!("      Value      : {}", info.value());
            println!("      Minimum    : {}", info.minimum());
            println!("      Maximum    : {}", info.maximum());
            println!("      Fuzz       : {}", info.fuzz());
            println!("      Flat       : {}", info.flat());
            println!("      Resolution : {}", info.resolution());
        } else {
            println!("  - {:?} (code: {})", axis, axis.0);
            println!("      (axis information unavailable)");
        }
    }
}

fn print_leds(device: &Device) {
    let leds = device
        .supported_leds()
        .map(|s| s.iter().collect())
        .unwrap_or_default();

    print_codes("LEDs", leds, |led| led.0);
}

fn print_sounds(device: &Device) {
    let sounds = device
        .supported_sounds()
        .map(|s| s.iter().collect())
        .unwrap_or_default();

    print_codes("Sounds", sounds, |sound| sound.0);
}
