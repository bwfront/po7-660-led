# Predator PO7-660 LED Control

Control the case and fan lighting on the **Acer Predator Orion 7000 PO7-660**
from Linux. The GTK window offers one-click color presets, a custom color
picker, and a **Turn all off** button. You can apply colors to all five zones or
adjust them individually. The same controls are available from the terminal.

The RGB interface was tested on a **PO7-660 with BIOS 1.09** using Linux
`7.3.6-17-omarchy`. The driver binds only to the PO7-660. The five zone
numbers are firmware zones whose physical locations may need to be identified
by setting one zone at a time.

## Quick start

You need Rust and Cargo, Make, a C compiler, and kernel headers that match
`uname -r`. Your system must allow the locally built kernel module to load.
For the desktop app, also install GTK **4.10 or later** and its development
files.

```sh
git clone https://github.com/bwfront/po7-660-led.git
cd po7-660-led
make -j2
sudo insmod kernel/po7_660_led.ko write_uid="$(id -u)"
./target/debug/po7-660-led gui
```

The build produces `target/debug/po7-660-led` and `kernel/po7_660_led.ko`.
Use `make app` or `make module` to rebuild just one of them.

`write_uid` gives your user write access to this module's five LED controls.
You authenticate when loading the module. Color changes then run as your
desktop user for as long as that instance of the module is loaded. If you load
the module without `write_uid`, the GUI requests administrator access through
Polkit for writes. Reading the current colors is available to normal users.

## Desktop controls

- **All zones** applies the next color to every zone. Select **Zone 1–5** to
  change just one. Each row displays the color read back from the firmware.
- Click a preset to apply it immediately. With **Custom color**, the app applies
  the color when you confirm the picker.
- **Turn all off** sets every zone to black, regardless of which zone is selected.
- The refresh button reads the current colors again.

## AppImage

Install [appimagetool](https://github.com/AppImage/appimagetool/releases), then
run `make appimage`. You can pass its path explicitly with
`make appimage APPIMAGETOOL=/path/to/appimagetool`. To supply a local
AppImage runtime, add `APPIMAGE_RUNTIME=/path/to/runtime`.

The output is `target/Predator-LED-Control-<architecture>.AppImage`. It
includes the desktop app and uses your system's GTK 4 libraries. Build and
load the kernel module separately with `make module` and the `write_uid`
command from the quick start. Launch the AppImage to open the desktop window.
If FUSE is unavailable, run it with `--appimage-extract-and-run`.

## Command line

For the CLI without GTK, build with `cargo build --locked`. The following
commands assume the module is already loaded with your user ID:

| Command | Result |
| --- | --- |
| `./target/debug/po7-660-led status` | Read all five zones |
| `./target/debug/po7-660-led status 2` | Read zone 2 |
| `./target/debug/po7-660-led color 00aec7` | Set all zones to turquoise |
| `./target/debug/po7-660-led color ff8000 2` | Set zone 2 to orange |
| `./target/debug/po7-660-led off` | Set all zones to black |
| `./target/debug/po7-660-led off 2` | Set zone 2 to black |

Use six hexadecimal digits for colors. If you want to restore the previous
colors after turning the LEDs off, record them with `status` first. The tool
changes the color and brightness fields. Firmware lighting effects can
override those colors, and persistence across reboots depends on the BIOS.

## Restore colors after a reboot

On systems with systemd, install DKMS and the headers for your running kernel.
Then run `make enable-startup` as your desktop user. The setup installs the
driver through DKMS, configures it to load at boot, and enables a per-user
service that restores your saved colors at login. DKMS rebuilds the module for
kernel updates when matching headers are available.

Setup captures your current colors the first time. Once the profile exists,
color changes from the GUI, AppImage, and CLI update it automatically when run
as your desktop user. Use `po7-660-led save` to capture a profile manually or
`po7-660-led restore` to apply it immediately. The profile lives at
`$XDG_CONFIG_HOME/po7-660-led/colors`, or under `~/.config` by default.

To keep the LEDs dark after login, click **Turn all off** once after setup.
The firmware may still light the PC before Linux starts. To stop applying the
profile at login, run
`systemctl --user disable --now po7-660-led-restore.service`.

## Troubleshooting

- **Build reports missing kernel headers.** Check
  `ls -ld "/lib/modules/$(uname -r)/build"` and install headers for that kernel.
- **Driver is missing or already loaded.** Check `lsmod | grep po7_660_led`.
  After rebuilding the module or changing its options, unload the old instance
  with `sudo rmmod po7_660_led`, then repeat the `insmod` command above.
- **The GUI still asks for a password.** Reload the module with `write_uid`
  set to the UID of the desktop user who opens the window.
- **Secure Boot rejects the module.** Follow your distribution's procedure for
  signing and trusting locally built kernel modules.

## Development

```sh
cargo fmt --all -- --check
cargo test --locked --all-features
cargo clippy --locked --all-features --all-targets -- -D warnings
make -j2
```

The Rust CLI and GTK app use sysfs to talk to a small Linux WMI kernel module.
The module exposes only the RGB read and write operations for the five zones.
The protocol work is based on arn-c0de's
[PO7-640 Linux Control Center](https://github.com/arn-c0de/PO7-640-Linux-Control-Center).

Licensed under [GPL-2.0-or-later](LICENSE).
