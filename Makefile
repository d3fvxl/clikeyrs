# clikeyrs dev harness — single entrypoint for all dev tasks.
# Run `make help` for a target list. `make check` is the full CI-equivalent gate.

SHELL := bash
.DEFAULT_GOAL := help

# cargo-installed tools (cargo-llvm-cov etc.) live in ~/.cargo/bin
export PATH := $(HOME)/.cargo/bin:$(PATH)

# Coverage gate (line coverage %). Interactive-only surfaces are excluded below.
COVERAGE_MIN ?= 80
# The CLI entrypoint and the raw-terminal event loop cannot run headless;
# everything else is covered by the gate.
COVERAGE_EXCLUDE := ^src/main\.rs$$|^src/ui/terminal/mod\.rs$$

# cargo-llvm-cov needs LLVM tools. With a rustup toolchain it finds them via
# `llvm-tools-preview`; on distro toolchains (e.g. Arch) fall back to system LLVM.
LLVM_COV ?= $(shell command -v llvm-cov 2>/dev/null)
LLVM_PROFDATA ?= $(shell command -v llvm-profdata 2>/dev/null)
COV_ENV := $(if $(LLVM_COV),LLVM_COV=$(LLVM_COV) LLVM_PROFDATA=$(LLVM_PROFDATA),)

.PHONY: help check dev fmt fmt-check lint test arch coverage coverage-html audit setup run clean

help: ## List available targets
	@grep -E '^[a-zA-Z_-]+:.*?## ' $(MAKEFILE_LIST) | awk 'BEGIN {FS = ":.*?## "}; {printf "  \033[36m%-15s\033[0m %s\n", $$1, $$2}'

check: fmt-check lint test arch ## Full gate: formatting + lints + tests + architecture (CI-equivalent)

dev: fmt lint test ## Fast inner loop: format, lint, test

fmt: ## Format the codebase
	cargo fmt

fmt-check: ## Fail if the codebase is not rustfmt-formatted
	cargo fmt --check

lint: ## Clippy on all targets; warnings are errors
	cargo clippy --all-targets --locked -- -D warnings

test: ## Run the full test suite (deterministic: no network, no wall-clock, seeded RNG)
	cargo test --locked

arch: ## Architecture tests: layering + external-crate confinement
	cargo test --locked --test architecture

coverage: ## Line-coverage gate (>= $(COVERAGE_MIN)%); needs cargo-llvm-cov (make setup)
	@command -v cargo-llvm-cov >/dev/null || { echo "cargo-llvm-cov not installed — run 'make setup'"; exit 1; }
	$(COV_ENV) cargo llvm-cov --locked --summary-only \
		--ignore-filename-regex '$(COVERAGE_EXCLUDE)' \
		--fail-under-lines $(COVERAGE_MIN)

coverage-html: ## Coverage report at target/llvm-cov/html/index.html
	@command -v cargo-llvm-cov >/dev/null || { echo "cargo-llvm-cov not installed — run 'make setup'"; exit 1; }
	$(COV_ENV) cargo llvm-cov --locked --html \
		--ignore-filename-regex '$(COVERAGE_EXCLUDE)'
	@echo "open target/llvm-cov/html/index.html"

audit: ## Static analyzers (optional): cargo-audit + cargo-deny if installed
	@if command -v cargo-audit >/dev/null; then cargo audit; else echo "skip: cargo-audit not installed (make setup)"; fi
	@if command -v cargo-deny >/dev/null; then cargo deny check advisories bans sources; else echo "skip: cargo-deny not installed (make setup)"; fi

setup: ## Install optional dev tooling (coverage + analyzers)
	cargo install cargo-llvm-cov --locked
	cargo install cargo-audit --locked
	cargo install cargo-deny --locked

run: ## Run the trainer on a file: make run FILE=src/main.rs [ARGS="--debug"]
	cargo run --locked -- $(FILE) $(ARGS)

clean: ## Remove build artifacts
	cargo clean
