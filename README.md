# PO7-660 LED control for Linux

Control the RGB lighting on the Acer Predator Orion 7000 **PO7-660** from the
command line. The Rust CLI uses a small Linux WMI kernel module that exposes
five RGB zones through sysfs. The module checks the Acer model before binding.

The WMI RGB commands were verified on a PO7-660 with BIOS 1.09. The zones are
numbered 1–5 because their physical locations have yet to be mapped.

## Build and use

### Desktop window

For the optional GTK interface, install GTK 4.10 or newer and its development
files, plus Polkit with a running desktop authentication agent.

```sh
cargo build --locked --features gui
make -C kernel
sudo insmod kernel/po7_660_led.ko
./target/debug/po7-660-led gui
```

Choose **Alle Zonen** or an individual zone, then click a preset or confirm a
custom color. **Alles aus** turns off all five zones regardless of the current
selection. Each zone displays the current RGB color read from the firmware.
The window runs as your desktop user.
Reading colors requires no authentication. Polkit authenticates each write
using the same executable's CLI. After rebuilding the module, unload any
older copy with `sudo rmmod po7_660_led` before loading the new one.

To let your current user change colors without repeated authentication, load
the module with your numeric user ID. This grants write access to the five
LED zone files only. The permission lasts until the module is unloaded.

```sh
sudo insmod kernel/po7_660_led.ko write_uid="$(id -u)"
./target/debug/po7-660-led gui
```

### Command line

You need Rust, a C toolchain, Make, and headers for your running Linux kernel.
Kernel module loading must be enabled by your system's module signing policy.

```sh
cargo build --locked
make -C kernel
sudo insmod kernel/po7_660_led.ko
sudo ./target/debug/po7-660-led status
sudo ./target/debug/po7-660-led off
```

Set all zones to a color or select a single zone by appending its number.

```sh
sudo ./target/debug/po7-660-led color 0a96fa
sudo ./target/debug/po7-660-led color ff8000 2
sudo ./target/debug/po7-660-led off 2
sudo ./target/debug/po7-660-led status 2
```

`off` sets the selected color to black. It does not change the active firmware
effect or remember the previous color. Use `status` to record the current colors
before changing them. Changes across several zones are applied in order. If a
zone fails, the CLI reports it and stops. A firmware effect can override the
selected color.

Use `sudo rmmod po7_660_led` to unload the module. The build does not install a
service or configure anything to run on boot. Whether colors survive a restart
depends on the firmware.

The RGB WMI protocol is based on the
[PO7-640 Linux Control Center](https://github.com/arn-c0de/PO7-640-Linux-Control-Center)
by arn-c0de. This driver sends only the RGB get and set methods.
