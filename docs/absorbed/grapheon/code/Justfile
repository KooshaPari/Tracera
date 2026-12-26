# justfile for Grapheon
#
# Canonical task runner for the Grapheon claims-graph service.
# Mirrors the portage/justfile structure (set shell, set dotenv-load,
# default → list) plus deployment recipes for launchd on Tailscale.
#
# Usage:
#   just            # list recipes
#   just build      # cargo build --release
#   just test       # cargo test --workspace
#   just dev        # run server on 127.0.0.1:8080
#   just live-log   # tail launchd stdout/stderr
#   just deploy     # build + install to ~/CodeProjects/Phenotype/Data/grapheon/
#   just restart    # launchctl kickstart -k the Grapheon service
#
# https://github.com/casey/just

set shell := ["bash", "-uc"]
set dotenv-load := true
set positional-arguments := true

# ---------- meta ----------

# List all recipes
default:
    @just --list --unsorted

# Print environment + live service status
env:
    @echo "rust:      $(rustc --version 2>&1 || true)"
    @echo "cargo:     $(cargo --version 2>&1 || true)"
    @echo "node:      $(node --version 2>&1 || true)"
    @echo "pnpm:      $(pnpm --version 2>&1 || true)"
    @echo ""
    @echo "=== Service status ==="
    @launchctl list 2>&1 | grep grapheon || echo "  com.phenotype.grapheon not loaded"
    @echo ""
    @echo "=== Live endpoints ==="
    @echo "  Tailscale: http://100.112.14.98:8080/health"
    @echo "  Local:     http://127.0.0.1:8080/health"

# Show live endpoints + counts
status:
    @echo "=== Health ==="
    @curl -sS -m 3 http://127.0.0.1:8080/health 2>&1 || echo "  service down"
    @echo ""
    @echo "=== Evidence count ==="
    @curl -sS -m 3 http://127.0.0.1:8080/evidence 2>&1 \
        | python3 -c "import json,sys; d=json.load(sys.stdin); print(f'  count={d.get(\"count\",0)}')" \
        || echo "  service down"
    @echo ""
    @echo "=== Endpoints ==="
    @echo "  GET  /health"
    @echo "  GET  /evidence, /evidence/:id"
    @echo "  POST /api/v1/coverage-matrix, /impact, /confidence, /governance/spec-check, /blast-radius"
    @echo "  GET  /api/v1/trace/forward/:id, /trace/reverse/:id"
    @echo "  GET  /sdlc-pm/sprints, /org-intel/teams"

# ---------- install / build ----------

# Fetch all dependencies (lockfile-only)
fetch:
    cargo fetch

# Build all crates (debug)
build:
    cargo build --workspace

# Build release binary (binary lands in target/release/grapheon-server)
build-release:
    cargo build --release --bin grapheon-server

# Build all 3 binaries (server, edge, mcp)
build-all:
    cargo build --release --workspace

# Clean build artifacts + caches
clean:
    cargo clean
    rm -rf target/release/grapheon-server target/release/grapheon-edge target/release/grapheon-mcp
    rm -rf frontend/.cache frontend/dist

# ---------- test ----------

# Run all workspace tests (release + debug)
test:
    cargo test --workspace

# Run tests with nextest if installed
test-nextest:
    cargo nextest run --workspace

# Run a single test by name (e.g., `just test-name my_test`)
test-name name:
    cargo test --workspace -- {{name}}

# Run clippy on the entire workspace
lint:
    cargo clippy --workspace --all-targets -- -D warnings

# Check formatting
format:
    cargo fmt --check

# Auto-fix formatting
format-fix:
    cargo fmt

# ---------- development ----------

# Run server on 127.0.0.1:8080 (dev mode)
dev:
    DATABASE_URL="sqlite:///tmp/grapheon-dev.db" \
    GRAPHEON_BIND_ADDR="127.0.0.1:8080" \
    RUST_LOG=info \
    cargo run --bin grapheon-server

# Run with hot-reload (requires cargo-watch)
dev-watch:
    cargo watch -x run --bin grapheon-server

# ---------- fuzz / mutation / profiling ----------

# Run fuzz harness (nightly + cargo-fuzz required)
fuzz:
    cd crates/grapheon-server && cargo fuzz run ingest_fuzz -- -max_total_time=30

# Build fuzz target without running
fuzz-build:
    cd crates/grapheon-server && cargo fuzz build

# Mutation testing (requires cargo-mutants)
mutation:
    cargo mutants --in-place

# ---------- deployment (launchd on Tailscale) ----------

# Install release binary to deployment location
install: build-release
    @echo "Installing grapheon-server binary..."
    mkdir -p ~/CodeProjects/Phenotype/Data/grapheon
    cp target/release/grapheon-server ~/CodeProjects/Phenotype/Data/grapheon/grapheon-server
    chmod +x ~/CodeProjects/Phenotype/Data/grapheon/grapheon-server
    @echo "Installed: ~/CodeProjects/Phenotype/Data/grapheon/grapheon-server"

# Install + reload the launchd service
deploy: install
    @echo "Reloading com.phenotype.grapheon..."
    launchctl bootout gui/$$(id -u)/com.phenotype.grapheon 2>&1 || true
    sleep 1
    launchctl bootstrap gui/$$(id -u) ~/Library/LaunchAgents/com.phenotype.grapheon.plist 2>&1
    sleep 2
    @just status

# Restart the running service (without rebuilding)
restart:
    launchctl kickstart -k gui/$$(id -u)/com.phenotype.grapheon 2>&1
    sleep 2
    @echo "Restarted."
    @just status

# Stop the launchd service
stop:
    launchctl bootout gui/$$(id -u)/com.phenotype.grapheon 2>&1 || true
    @echo "Stopped."

# Tail the live service logs
live-log:
    tail -F ~/Library/Logs/grapheon/grapheon-stdout.log \
          ~/Library/Logs/grapheon/grapheon-stderr.log

# Tail just stdout
live-stdout:
    tail -F ~/Library/Logs/grapheon/grapheon-stdout.log

# Tail just stderr
live-stderr:
    tail -F ~/Library/Logs/grapheon/grapheon-stderr.log

# ---------- maintenance ----------

# Migrate tracera.db → grapheon.db (one-shot, idempotent)
migrate-db:
    @if [ -f ~/CodeProjects/Phenotype/Data/tracera/tracera.db ] && [ ! -f ~/CodeProjects/Phenotype/Data/grapheon/grapheon.db ]; then \
        mkdir -p ~/CodeProjects/Phenotype/Data/grapheon; \
        cp ~/CodeProjects/Phenotype/Data/tracera/tracera.db ~/CodeProjects/Phenotype/Data/grapheon/grapheon.db; \
        echo "Migrated tracera.db → grapheon.db"; \
    elif [ -f ~/CodeProjects/Phenotype/Data/grapheon/grapheon.db ]; then \
        echo "grapheon.db already exists; skipping."; \
    else \
        echo "No tracera.db to migrate; create a fresh grapheon.db via deploy."; \
    fi

# Run a curl request against the live service (e.g., `just curl /health`)
curl path:
    curl -sS -m 5 http://127.0.0.1:8080{{path}}

# ---------- utility aliases ----------

alias b := build
alias t := test
alias l := lint
alias f := format
alias c := lint
alias d := dev
alias s := status
