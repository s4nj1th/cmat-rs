BINARY = cmat-rs
PREFIX ?= /usr/local

.PHONY: all build run debug clean fmt install uninstall

all: build

build:
	cargo build --release

run: build
	./target/release/$(BINARY)

debug:
	cargo run

clean:
	cargo clean

fmt:
	cargo fmt

install: build
	install -Dm755 target/release/$(BINARY) $(DESTDIR)$(PREFIX)/bin/$(BINARY)

uninstall:
	rm -f $(DESTDIR)$(PREFIX)/bin/$(BINARY)
