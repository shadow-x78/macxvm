# ─────────────────────────────────────────────
# MacXVM - native Rust client (Apache-2.0)
# https://github.com/shadow-x78/macxvm
# ─────────────────────────────────────────────

CARGO ?= cargo
BIN_DIR ?= $(HOME)/.local/bin

build:
	$(CARGO) build --release -p macxvm-cli -p macxvm-daemon -p macxvm-ui -p macxvm-xtask

install: build
	mkdir -p $(BIN_DIR)
	install -m 0755 target/release/macxvm $(BIN_DIR)/macxvm
	install -m 0755 target/release/macxvm-daemon $(BIN_DIR)/macxvm-daemon
	install -m 0755 target/release/macxvm-ui $(BIN_DIR)/macxvm-ui
	install -m 0755 target/release/macxvm-xtask $(BIN_DIR)/macxvm-xtask

test:
	$(CARGO) test --workspace

fmt:
	$(CARGO) fmt --all

lint:
	$(CARGO) fmt --all -- --check
	$(CARGO) clippy --workspace --all-targets -- -D warnings

check: lint test
	bash scripts/check-versions.sh
	bash -n scripts/*.sh
	sha256sum -c patches/SHA256SUMS
	$(CARGO) run -q -p macxvm-cli -- backend build --dry-run

doctor:
	$(CARGO) run -q -p macxvm-cli -- doctor

backend:
	$(CARGO) run -q -p macxvm-xtask -- backend build --yes

backend-verify:
	$(CARGO) run -q -p macxvm-xtask -- backend verify

notices:
	$(CARGO) run -q -p macxvm-xtask -- notices

package:
	$(CARGO) run -q -p macxvm-xtask -- package --format all

rpm:
	$(CARGO) run -q -p macxvm-xtask -- package --format rpm

deb:
	$(CARGO) run -q -p macxvm-xtask -- package --format deb

clean:
	$(CARGO) clean
	rm -rf target/package
