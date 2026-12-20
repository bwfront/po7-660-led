APPIMAGETOOL ?= appimagetool
APPIMAGE_RUNTIME ?=
APPIMAGE_ARCH := $(shell uname -m)
APPDIR := $(CURDIR)/target/po7-660-led.AppDir

.PHONY: all app module appimage enable-startup

all: app module

app:
	cargo build --locked --features gui

module:
	$(MAKE) -C kernel

enable-startup: app
	sudo sh packaging/install-driver "$$(id -u)"
	install -D -m 755 target/debug/po7-660-led "$(HOME)/.local/bin/po7-660-led"
	install -D -m 644 packaging/po7-660-led-restore.service \
		"$${XDG_CONFIG_HOME:-$(HOME)/.config}/systemd/user/po7-660-led-restore.service"
	test -f "$${XDG_CONFIG_HOME:-$(HOME)/.config}/po7-660-led/colors" || target/debug/po7-660-led save
	systemctl --user daemon-reload
	systemctl --user enable --now po7-660-led-restore.service

appimage: app
	install -D -m 755 packaging/AppRun "$(APPDIR)/AppRun"
	install -D -s -m 755 target/debug/po7-660-led "$(APPDIR)/usr/bin/po7-660-led"
	install -m 644 packaging/po7-660-led.desktop packaging/po7-660-led.svg "$(APPDIR)/"
	APPIMAGE_EXTRACT_AND_RUN=1 ARCH="$(APPIMAGE_ARCH)" "$(APPIMAGETOOL)" --no-appstream \
		$(if $(APPIMAGE_RUNTIME),--runtime-file "$(APPIMAGE_RUNTIME)") \
		"$(APPDIR)" "target/Predator-LED-Control-$(APPIMAGE_ARCH).AppImage"
