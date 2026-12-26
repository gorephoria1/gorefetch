PREFIX ?= /usr/local
BINDIR = $(PREFIX)/bin

all:
	cargo build --release

install:
	mkdir -p $(DESTDIR)$(BINDIR)
	cp target/release/gorefetch $(DESTDIR)$(BINDIR)/gorefetch
	chmod +x $(DESTDIR)$(BINDIR)/gorefetch

uninstall:
	rm -f $(DESTDIR)$(BINDIR)/gorefetch

clean:
	cargo clean

.PHONY: all install uninstall clean

