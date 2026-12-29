PREFIX ?= $(HOME)/.local
BINDIR ?= $(PREFIX)/bin
OUT = target/release
SYSTEM := $(shell uname -s)

.PHONY: all install uninstall
all:
	cargo build --locked --release
ifeq ($(SYSTEM),Darwin)
	xcrun swiftc -O -import-objc-header macos/Renderer.h macos/main.swift $(OUT)/libterminal_vibes.a -o $(OUT)/terminal-vibes-mac
endif

install: all
	install -d "$(DESTDIR)$(BINDIR)"
	install -m 755 $(OUT)/terminal-vibes "$(DESTDIR)$(BINDIR)/terminal-vibes"
ifeq ($(SYSTEM),Darwin)
	install -m 755 $(OUT)/terminal-vibes-mac "$(DESTDIR)$(BINDIR)/terminal-vibes-mac"
endif

uninstall:
ifeq ($(SYSTEM),Darwin)
	@if [ -x "$(DESTDIR)$(BINDIR)/terminal-vibes-mac" ]; then "$(DESTDIR)$(BINDIR)/terminal-vibes-mac" stop; fi
	rm -f "$(DESTDIR)$(BINDIR)/terminal-vibes-mac"
endif
	rm -f "$(DESTDIR)$(BINDIR)/terminal-vibes"
