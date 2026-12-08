CARGO ?= $(shell command -v cargo 2>/dev/null || echo $(HOME)/.cargo/bin/cargo)
NPM ?= npm

.PHONY: install build ui run dev test clean

install:
	$(CARGO) fetch
	$(NPM) --prefix ui install

ui:
	$(NPM) --prefix ui run build

build: ui
	$(CARGO) build -p simmer-server

run:
	$(CARGO) run -p simmer-server

dev:
	./scripts/dev.sh

test:
	$(CARGO) test --workspace

clean:
	rm -rf target ui/dist ui/node_modules
