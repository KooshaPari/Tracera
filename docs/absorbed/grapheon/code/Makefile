# Makefile — thin shim that defers to justfile (preferred task runner)
# Install just: https://github.com/casey/just

.DEFAULT_GOAL := help
.PHONY: help build build-release test lint format deploy install restart status

help:
	@echo "Grapheon — use 'just' for the canonical interface."
	@echo "Available targets:"
	@echo "  make build       # cargo build --workspace"
	@echo "  make build-release"
	@echo "  make test        # cargo test --workspace"
	@echo "  make lint        # cargo clippy"
	@echo "  make format      # cargo fmt --check"
	@echo "  make deploy      # install + reload launchd"
	@echo "  make install     # install binary only"
	@echo "  make restart"
	@echo "  make status"
	@just --list

build build-release test lint format deploy install restart status:
	@just $(MAKECMDGOALS)
