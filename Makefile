.PHONY: all app module

all: app module

app:
	cargo build --locked --features gui

module:
	$(MAKE) -C kernel
