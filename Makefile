APPIMAGETOOL ?= appimagetool
APPIMAGE_RUNTIME ?=
APPIMAGE_ARCH := $(shell uname -m)
APPDIR := $(CURDIR)/target/po7-660-led.AppDir

.PHONY: all app module appimage

all: app module

app:
	cargo build --locked --features gui

module:
	$(MAKE) -C kernel

appimage: app
	install -D -m 755 packaging/AppRun "$(APPDIR)/AppRun"
	install -D -s -m 755 target/debug/po7-660-led "$(APPDIR)/usr/bin/po7-660-led"
	install -m 644 packaging/po7-660-led.desktop packaging/po7-660-led.svg "$(APPDIR)/"
	APPIMAGE_EXTRACT_AND_RUN=1 ARCH="$(APPIMAGE_ARCH)" "$(APPIMAGETOOL)" --no-appstream \
		$(if $(APPIMAGE_RUNTIME),--runtime-file "$(APPIMAGE_RUNTIME)") \
		"$(APPDIR)" "target/Predator-LED-Control-$(APPIMAGE_ARCH).AppImage"
