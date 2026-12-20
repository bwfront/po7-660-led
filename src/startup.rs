use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::{read_color, run, valid_color, Action, ZONES};

fn profile_path() -> Option<PathBuf> {
    let config = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))?;
    Some(config.join("po7-660-led/colors"))
}

fn required_profile() -> io::Result<PathBuf> {
    profile_path().ok_or_else(|| io::Error::other("Cannot locate your configuration directory."))
}

fn parse_profile(contents: &str) -> io::Result<[&str; 5]> {
    contents
        .lines()
        .collect::<Vec<_>>()
        .try_into()
        .ok()
        .filter(|colors: &[&str; 5]| colors.iter().all(|color| valid_color(color)))
        .ok_or_else(|| io::Error::other("The startup profile must contain five RGB colors."))
}

fn store_profile(path: &Path, contents: &str) -> io::Result<()> {
    let directory = path
        .parent()
        .ok_or_else(|| io::Error::other("Invalid profile path."))?;
    fs::create_dir_all(directory)?;
    let temporary = directory.join(format!(".colors-{}", std::process::id()));
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)?;
    let result = file
        .write_all(contents.as_bytes())
        .and_then(|()| file.sync_all())
        .and_then(|()| fs::rename(&temporary, path));
    if result.is_err() {
        let _ = fs::remove_file(temporary);
    }
    result
}

fn save_to(device: &Path, path: &Path) -> io::Result<()> {
    let mut contents = String::new();
    for zone in ZONES {
        let color = read_color(&device.join(format!("zone{zone}")))?;
        contents.push_str(&color);
        contents.push('\n');
    }
    parse_profile(&contents)?;
    store_profile(path, &contents)
}

pub(super) fn save(device: &Path) -> io::Result<()> {
    save_to(device, &required_profile()?)
}

pub(super) fn remember(device: &Path) -> io::Result<()> {
    if let Some(path) = profile_path() {
        if path.try_exists()? {
            save_to(device, &path)?;
        }
    }
    Ok(())
}

pub(super) fn restore(device: &Path) -> Result<(), String> {
    let contents = required_profile()
        .and_then(fs::read_to_string)
        .map_err(|error| format!("Cannot read the startup profile: {error}"))?;
    let colors = parse_profile(&contents).map_err(|error| error.to_string())?;
    for (zone, color) in ZONES.zip(colors) {
        run(device, &Action::Set(color), Some(zone))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_all_zones_before_restoring() {
        let valid = "000000\nff303f\n00aec7\nffd6a0\nffffff\n";
        assert_eq!(
            parse_profile(valid).ok(),
            Some(["000000", "ff303f", "00aec7", "ffd6a0", "ffffff"])
        );
        assert!(parse_profile("000000\n").is_err());
        assert!(parse_profile(&format!("{valid}000000\n")).is_err());
        assert!(parse_profile(&valid.replace("ff303f", "ff303g")).is_err());
    }
}
