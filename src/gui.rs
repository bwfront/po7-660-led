use std::ffi::{OsStr, OsString};
use std::fs::OpenOptions;
use std::path::Path;
use std::process::ExitCode;

use gtk4::gio::{self, SubprocessFlags};
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{
    Application, ApplicationWindow, Box as GtkBox, Button, ColorDialog, ColorDialogButton,
    DropDown, Label, Orientation,
};

use crate::{find_device, selected_zones, DRIVER};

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
        .default_width(430)
        .default_height(420)
        .build();
    let layout = GtkBox::new(Orientation::Vertical, 16);
    layout.set_margin_top(24);
    layout.set_margin_bottom(24);
    layout.set_margin_start(24);
    layout.set_margin_end(24);

    let title = Label::new(Some("Predator PO7-660"));
    title.add_css_class("title-1");
    title.set_xalign(0.0);
    layout.append(&title);

    let zones = DropDown::from_strings(&[
        "All zones",
        "Zone 1",
        "Zone 2",
        "Zone 3",
        "Zone 4",
        "Zone 5",
    ]);
    layout.append(&zones);

    let controls = GtkBox::new(Orientation::Horizontal, 8);
    let dialog = ColorDialog::builder()
        .title("Choose LED color")
        .with_alpha(false)
        .build();
    let picker = ColorDialogButton::new(Some(dialog));
    picker.set_rgba(&gtk4::gdk::RGBA::new(0.04, 0.59, 0.98, 1.0));
    let apply = Button::with_label("Apply color");
    apply.add_css_class("suggested-action");
    let off = Button::with_label("Turn off");
    let refresh = Button::with_label("Refresh");
    controls.append(&picker);
    controls.append(&apply);
    controls.append(&off);
    controls.append(&refresh);
    layout.append(&controls);

    let status = Label::new(Some("Reading LED zones…"));
    status.set_xalign(0.0);
    status.set_yalign(0.0);
    status.set_wrap(true);
    status.set_selectable(true);
    status.set_vexpand(true);
    layout.append(&status);

    let ui = Controls {
        row: controls,
        zones,
        status,
    };
    let ui_apply = ui.clone();
    apply.connect_clicked(move |_| {
        let rgba = picker.rgba();
        let channel = |value: f32| (value * 255.0).round() as u8;
        let color = format!(
            "{:02x}{:02x}{:02x}",
            channel(rgba.red()),
            channel(rgba.green()),
            channel(rgba.blue())
        );
        ui_apply.change("color", Some(color));
    });
    let ui_off = ui.clone();
    off.connect_clicked(move |_| ui_off.change("off", None));
    let ui_refresh = ui.clone();
    refresh.connect_clicked(move |_| ui_refresh.refresh());
    window.set_child(Some(&layout));
    window.present();
    ui.refresh();
}

#[derive(Clone)]
struct Controls {
    row: GtkBox,
    zones: DropDown,
    status: Label,
}

impl Controls {
    fn refresh(&self) {
        self.row.set_sensitive(false);
        let ui = self.clone();
        run_cli(false, vec!["status".into()], move |result| {
            ui.show(result);
        });
    }

    fn change(&self, command: &str, color: Option<String>) {
        let mut args = vec![OsString::from(command)];
        args.extend(color.map(OsString::from));
        let zone = u8::try_from(self.zones.selected())
            .ok()
            .filter(|&value| value != 0);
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
        self.row.set_sensitive(false);
        let ui = self.clone();
        run_cli(!can_write, args, move |result| match result {
            Ok(_) => ui.refresh(),
            Err(error) => ui.show(Err(error)),
        });
    }

    fn show(&self, result: Result<String, String>) {
        let value = result.unwrap_or_else(|error| error);
        self.status.set_text(value.trim());
        self.row.set_sensitive(true);
    }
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
