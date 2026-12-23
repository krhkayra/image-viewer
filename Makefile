
PREFIX      ?= /usr/local
BINDIR      := $(PREFIX)/bin
DATADIR     := $(PREFIX)/share
APPDIR      := $(DATADIR)/applications
ICONDIR     := $(DATADIR)/icons/hicolor/scalable/apps

APP_NAME    := image-viewer
DESKTOP     := image-viewer.desktop
ICON        := data/icons/image-viewer.svg
CARGO       ?= cargo

.PHONY: all build install uninstall clean

all: build

build:
	@if [ -n "$(SUDO_USER)" ]; then \
		USER_HOME=$$(getent passwd "$(SUDO_USER)" | cut -d: -f6); \
		sudo -u "$(SUDO_USER)" env HOME="$$USER_HOME" $(CARGO) build --release; \
	else \
		$(CARGO) build --release; \
	fi

install: build
	install -Dm755 target/release/$(APP_NAME) \
		"$(DESTDIR)$(BINDIR)/$(APP_NAME)"
	install -Dm644 $(DESKTOP) \
		"$(DESTDIR)$(APPDIR)/$(DESKTOP)"
	@if [ -f "$(ICON)" ]; then \
		install -Dm644 "$(ICON)" \
			"$(DESTDIR)$(ICONDIR)/$(APP_NAME).svg"; \
	else \
		echo "Icon not found; skipping icon installation."; \
	fi
	@if command -v update-desktop-database >/dev/null 2>&1; then \
		update-desktop-database "$(DESTDIR)$(APPDIR)" || true; \
	fi
	@if command -v gtk-update-icon-cache >/dev/null 2>&1; then \
		gtk-update-icon-cache -f -t "$(DESTDIR)$(DATADIR)/icons/hicolor" || true; \
	fi
	@echo "$(APP_NAME) installed successfully."

uninstall:
	rm -f "$(DESTDIR)$(BINDIR)/$(APP_NAME)"
	rm -f "$(DESTDIR)$(APPDIR)/$(DESKTOP)"
	rm -f "$(DESTDIR)$(ICONDIR)/$(APP_NAME).svg"
	@if command -v update-desktop-database >/dev/null 2>&1; then \
		update-desktop-database "$(DESTDIR)$(APPDIR)" || true; \
	fi
	@echo "$(APP_NAME) uninstalled successfully."

clean:
	$(CARGO) clean
