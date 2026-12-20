use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[cfg(feature = "gui")]
mod gui;
mod startup;

const DRIVER: &str = "/sys/bus/wmi/drivers/po7_660_led";
const GUID: &str = "7A4DDFE7-5B5D-40B4-8595-4408E0CC7F56";
const ZONES: std::ops::RangeInclusive<u8> = 1..=5;
const USAGE: &str = "Usage: po7-660-led status [ZONE]\n\
                            po7-660-led off [ZONE]\n\
                            po7-660-led color RRGGBB [ZONE]\n\
                            po7-660-led save\n\
                            po7-660-led restore\n\
                     ZONE is 1–5. Omit it to select every zone.";

#[derive(Debug, PartialEq, Eq)]
enum Action<'a> {
    Status,
    Set(&'a str),
    Save,
    Restore,
}

fn valid_color(color: &str) -> bool {
    color.len() == 6 && color.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn parse<'a>(args: &[&'a str]) -> Result<(Action<'a>, Option<u8>), &'static str> {
    let (action, rest) = match args {
        ["status", rest @ ..] => (Action::Status, rest),
        ["off", rest @ ..] => (Action::Set("000000"), rest),
        ["color", color, rest @ ..] => {
            let color = color.strip_prefix('#').unwrap_or(color);
            if !valid_color(color) {
                return Err("Color must contain exactly six hexadecimal digits.");
            }
            (Action::Set(color), rest)
        }
        ["save"] => return Ok((Action::Save, None)),
        ["restore"] => return Ok((Action::Restore, None)),
        _ => return Err("Expected status, off, color, save, or restore."),
    };
    match rest {
        [] => Ok((action, None)),
        [zone] => zone
            .parse::<u8>()
            .ok()
            .filter(|number| ZONES.contains(number))
            .map(|number| (action, Some(number)))
            .ok_or("Zone must be a number from 1 to 5."),
        _ => Err("Expected at most one zone."),
    }
}

fn find_device(driver: &Path) -> io::Result<PathBuf> {
    let mut device = None;
    for entry in fs::read_dir(driver)? {
        let entry = entry?;
        if !entry.file_name().to_string_lossy().starts_with(GUID) {
            continue;
        }
        let path = entry.path();
        let leds = path.join("leds");
        let path = if leds.is_dir() { leds } else { path };
        if device.replace(path).is_some() {
            return Err(io::Error::other("Multiple Acer WMI devices are bound."));
        }
    }
    device.ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "No Acer WMI device is bound."))
}

fn read_color(path: &Path) -> io::Result<String> {
    let value = fs::read_to_string(path)?;
    Ok(value.trim().to_owned())
}

fn selected_zones(zone: Option<u8>) -> std::ops::RangeInclusive<u8> {
    zone.map_or(ZONES, |number| number..=number)
}

fn run(device: &Path, action: &Action<'_>, zone: Option<u8>) -> Result<(), String> {
    for number in selected_zones(zone) {
        let path = device.join(format!("zone{number}"));
        let apply = || -> io::Result<String> {
            if let Action::Set(color) = action {
                fs::write(&path, color)?;
            }
            let value = read_color(&path)?;
            if let Action::Set(color) = action {
                if !value.eq_ignore_ascii_case(color) {
                    return Err(io::Error::other(format!(
                        "expected #{color}, firmware reported #{value}"
                    )));
                }
            }
            Ok(value)
        };
        let value = apply().map_err(|error| format!("Zone {number}: {error}"))?;
        println!("Zone {number}: #{value}");
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    #[cfg(feature = "gui")]
    if matches!(args.as_slice(), ["gui"]) {
        return gui::run();
    }
    if matches!(args.as_slice(), ["-h" | "--help" | "help"]) {
        println!("{USAGE}");
        #[cfg(feature = "gui")]
        println!("       po7-660-led gui");
        return ExitCode::SUCCESS;
    }
    let (action, zone) = match parse(&args) {
        Ok(parsed) => parsed,
        Err(error) => {
            eprintln!("{error}\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    let result = find_device(Path::new(DRIVER))
        .map_err(|error| format!("Cannot find the LED driver at {DRIVER}: {error}"))
        .and_then(|device| match action {
            Action::Save => startup::save(&device)
                .map_err(|error| format!("Cannot save the startup profile: {error}")),
            Action::Restore => startup::restore(&device),
            Action::Status => run(&device, &action, zone),
            Action::Set(_) => {
                run(&device, &action, zone)?;
                startup::remember(&device).map_err(|error| {
                    format!("Colors changed, but the startup profile could not be saved: {error}")
                })
            }
        });
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_commands_for_all_or_one_zone() {
        assert_eq!(parse(&["status"]), Ok((Action::Status, None)));
        assert_eq!(parse(&["off", "5"]), Ok((Action::Set("000000"), Some(5))));
        assert_eq!(
            parse(&["color", "#aB12fF", "1"]),
            Ok((Action::Set("aB12fF"), Some(1)))
        );
    }

    #[test]
    fn rejects_invalid_commands_colors_and_zones() {
        for args in [
            &["on"][..],
            &["color", "12345"],
            &["color", "12x456"],
            &["color", "ááá"],
            &["off", "6"],
            &["status", "0"],
            &["off", "1", "2"],
        ] {
            assert!(parse(args).is_err(), "{args:?}");
        }
    }
}
