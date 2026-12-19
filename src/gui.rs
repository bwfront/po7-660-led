use std::cell::Cell;
use std::ffi::{OsStr, OsString};
use std::fs::OpenOptions;
use std::path::Path;
use std::process::ExitCode;
use std::rc::Rc;

use gtk4::gio::{self, SubprocessFlags};
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{
    Application, ApplicationWindow, Box as GtkBox, Button, ColorDialog, ColorDialogButton, Grid,
    Label, Orientation, ToggleButton,
};

use crate::{find_device, selected_zones, DRIVER, ZONES};

const PRESETS: [(&str, &str); 8] = [
    ("Red", "ff303f"),
    ("Orange", "ff8500"),
    ("Warm white", "ffd6a0"),
    ("White", "ffffff"),
    ("Green", "37d96d"),
    ("Turquoise", "00aec7"),
    ("Blue", "3478ff"),
    ("Violet", "a46bff"),
];

pub(super) fn run() -> ExitCode {
    let app = Application::builder()
        .application_id("io.github.po7660.LedControl")
        .build();
    app.connect_activate(build_window);
    if app.run_with_args(&["po7-660-led"]) == glib::ExitCode::SUCCESS {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn build_window(app: &Application) {
    let window = ApplicationWindow::builder()
        .application(app)
        .title("Predator LED Control")
        .default_width(510)
        .default_height(440)
        .build();
    let layout = GtkBox::new(Orientation::Vertical, 24);
    layout.set_margin_top(24);
    layout.set_margin_bottom(20);
    layout.set_margin_start(24);
    layout.set_margin_end(24);

    let header = GtkBox::new(Orientation::Horizontal, 12);
    let title = section_title("Predator PO7-660", "title-1");
    title.set_hexpand(true);
    header.append(&title);
    let all_off = Button::with_label("Turn all off");
    all_off.add_css_class("suggested-action");
    header.append(&all_off);
    layout.append(&header);

    let panels = GtkBox::new(Orientation::Horizontal, 24);
    panels.set_vexpand(true);
    layout.append(&panels);

    let zones = GtkBox::new(Orientation::Vertical, 8);
    zones.append(&section_title("Zones", "heading"));
    let all_zones = ToggleButton::with_label("All zones");
    all_zones.set_active(true);
    zones.append(&all_zones);
    let selection = Rc::new(Cell::new(None));
    let all_selection = selection.clone();
    all_zones.connect_toggled(move |button| {
        if button.is_active() {
            all_selection.set(None);
        }
    });

    let mut colors = Vec::new();
    for zone in ZONES {
        let button = ToggleButton::new();
        button.set_group(Some(&all_zones));
        let color = Label::new(Some("–"));
        let row = GtkBox::new(Orientation::Horizontal, 12);
        let label = Label::new(Some(&format!("Zone {zone}")));
        label.set_hexpand(true);
        label.set_xalign(0.0);
        row.append(&label);
        row.append(&color);
        button.set_child(Some(&row));
        let selection = selection.clone();
        button.connect_toggled(move |button| {
            if button.is_active() {
                selection.set(Some(zone));
            }
        });
        zones.append(&button);
        colors.push(color);
    }
    panels.append(&zones);

    let palette = GtkBox::new(Orientation::Vertical, 12);
    palette.set_hexpand(true);
    palette.append(&section_title("Color", "heading"));
    panels.append(&palette);

    let status_row = GtkBox::new(Orientation::Horizontal, 12);
    let status = Label::new(None);
    status.set_wrap(true);
    status.set_hexpand(true);
    status.set_xalign(0.0);
    status_row.append(&status);
    let refresh = Button::from_icon_name("view-refresh-symbolic");
    refresh.set_tooltip_text(Some("Refresh LED status"));
    status_row.append(&refresh);
    layout.append(&status_row);

    let ui = Controls {
        layout: layout.downgrade(),
        selection,
        colors,
        status,
    };
    build_palette(&palette, &ui);
    let ui_off = ui.clone();
    all_off.connect_clicked(move |_| ui_off.change("off", None, None));
    let ui_refresh = ui.clone();
    refresh.connect_clicked(move |_| ui_refresh.refresh());
    window.set_child(Some(&layout));
    window.present();
    ui.refresh();
}

fn section_title(text: &str, style: &str) -> Label {
    let label = Label::new(Some(text));
    label.set_xalign(0.0);
    label.add_css_class(style);
    label
}

fn swatch(label: &Label, rgb: &str) {
    if rgb == "000000" {
        label.set_text("Off");
        label.set_tooltip_text(None);
    } else {
        label.set_markup(&format!("<span foreground=\"#{rgb}\">●</span>"));
        label.set_tooltip_text(Some(&format!("#{rgb}")));
    }
}

fn build_palette(palette: &GtkBox, ui: &Controls) {
    let grid = Grid::builder()
        .column_spacing(8)
        .row_spacing(8)
        .column_homogeneous(true)
        .build();
    for (index, (name, rgb)) in PRESETS.into_iter().enumerate() {
        let button = Button::new();
        let row = GtkBox::new(Orientation::Horizontal, 8);
        let dot = Label::new(None);
        swatch(&dot, rgb);
        row.append(&dot);
        row.append(&Label::new(Some(name)));
        button.set_child(Some(&row));
        button.set_hexpand(true);
        let ui = ui.clone();
        button.connect_clicked(move |_| {
            ui.change("color", Some(rgb.to_owned()), ui.selection.get());
        });
        grid.attach(&button, (index % 2) as i32, (index / 2) as i32, 1, 1);
    }
    palette.append(&grid);

    let custom = GtkBox::new(Orientation::Horizontal, 8);
    let dialog = ColorDialog::builder()
        .title("Choose a custom LED color")
        .with_alpha(false)
        .build();
    let picker = ColorDialogButton::new(Some(dialog));
    picker.set_rgba(&gtk4::gdk::RGBA::new(0.0, 0.68, 0.78, 1.0));
    let ui_picker = ui.clone();
    picker.connect_rgba_notify(move |picker| {
        let rgba = picker.rgba();
        let channel = |value: f32| (value * 255.0).round() as u8;
        let color = format!(
            "{:02x}{:02x}{:02x}",
            channel(rgba.red()),
            channel(rgba.green()),
            channel(rgba.blue())
        );
        ui_picker.change("color", Some(color), ui_picker.selection.get());
    });
    custom.append(&picker);
    custom.append(&Label::new(Some("Custom color")));
    palette.append(&custom);
}

#[derive(Clone)]
struct Controls {
    layout: glib::WeakRef<GtkBox>,
    selection: Rc<Cell<Option<u8>>>,
    colors: Vec<Label>,
    status: Label,
}

impl Controls {
    fn set_sensitive(&self, sensitive: bool) {
        if let Some(layout) = self.layout.upgrade() {
            layout.set_sensitive(sensitive);
        }
    }

    fn refresh(&self) {
        self.set_sensitive(false);
        self.status.set_text("Reading LED status…");
        let ui = self.clone();
        run_cli(false, vec!["status".into()], move |result| {
            ui.set_sensitive(true);
            match result {
                Ok(value) => {
                    for (label, line) in ui.colors.iter().zip(value.lines()) {
                        if let Some(rgb) = status_color(line) {
                            swatch(label, rgb);
                        }
                    }
                    ui.status.set_text("LED status is up to date");
                }
                Err(error) => ui.status.set_text(error.trim()),
            }
        });
    }

    fn change(&self, command: &str, color: Option<String>, zone: Option<u8>) {
        let mut args = vec![OsString::from(command)];
        args.extend(color.map(OsString::from));
        if let Some(zone) = zone {
            args.push(zone.to_string().into());
        }
        let can_write = find_device(Path::new(DRIVER)).is_ok_and(|device| {
            selected_zones(zone).all(|number| {
                OpenOptions::new()
                    .write(true)
                    .open(device.join(format!("zone{number}")))
                    .is_ok()
            })
        });
        if !can_write && std::env::var_os("APPIMAGE").is_some() {
            self.status
                .set_text("Load the LED driver with write_uid set to your user ID.");
            return;
        }
        self.set_sensitive(false);
        self.status.set_text("Applying LED settings…");
        let ui = self.clone();
        run_cli(!can_write, args, move |result| match result {
            Ok(_) => ui.refresh(),
            Err(error) => {
                ui.set_sensitive(true);
                ui.status.set_text(error.trim());
            }
        });
    }
}

fn status_color(line: &str) -> Option<&str> {
    let (_, rgb) = line.split_once(": #")?;
    (rgb.len() == 6 && rgb.bytes().all(|byte| byte.is_ascii_hexdigit())).then_some(rgb)
}

fn run_cli(
    privileged: bool,
    args: Vec<OsString>,
    done: impl FnOnce(Result<String, String>) + 'static,
) {
    let mut command = Vec::new();
    if privileged {
        command.push(OsString::from("/usr/bin/pkexec"));
    }
    let executable = match std::env::current_exe() {
        Ok(path) => path,
        Err(error) => {
            done(Err(error.to_string()));
            return;
        }
    };
    command.push(executable.into_os_string());
    command.extend(args);
    let command: Vec<&OsStr> = command.iter().map(OsString::as_os_str).collect();
    let process = match gio::Subprocess::newv(
        &command,
        SubprocessFlags::STDOUT_PIPE | SubprocessFlags::STDERR_PIPE,
    ) {
        Ok(process) => process,
        Err(error) => {
            done(Err(error.to_string()));
            return;
        }
    };
    let exit = process.clone();
    process.communicate_utf8_async(None, gio::Cancellable::NONE, move |result| {
        let result = result
            .map_err(|error| error.to_string())
            .and_then(|(out, err)| {
                if exit.is_successful() {
                    Ok(out.unwrap_or_default().into())
                } else {
                    Err(err
                        .filter(|text| !text.trim().is_empty())
                        .map_or_else(|| "LED command failed.".to_owned(), Into::into))
                }
            });
        done(result);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_hex_colors_for_swatch_markup() {
        assert_eq!(status_color("Zone 1: #00aec7"), Some("00aec7"));
        assert_eq!(status_color("Zone 5: #000000"), Some("000000"));
        assert_eq!(status_color("Zone 2: #\"><em>"), None);
        assert_eq!(status_color("invalid"), None);
    }
}
