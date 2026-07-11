# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project

Clikeyrs is a terminal-based typing trainer for programmers. It parses a source file into semantic code blocks (via AST for Rust), formats them professionally, and serves them as typing practice in a ratatui TUI.

## Commands

The **Makefile is the single dev entrypoint** — prefer it over raw cargo invocations:

```bash
make check          # full CI-equivalent gate: fmt-check + clippy -D warnings + tests + architecture tests
make dev            # fast inner loop: format + lint + test
make test           # test suite only (deterministic, runs in <1s)
make arch           # architecture tests only (layering + external-crate confinement)
make coverage       # line-coverage gate, fails under 80% (excludes main.rs and the raw-terminal loop)
make coverage-html  # HTML report at target/llvm-cov/html/index.html
make audit          # cargo-audit + cargo-deny; skipped gracefully if not installed
make setup          # install optional tooling (cargo-llvm-cov, cargo-audit, cargo-deny)
make run FILE=src/main.rs ARGS="--debug"   # run the trainer
```

Single test: `cargo test <test_name>`; one module: `cargo test --lib parsers`.

**Always finish a change with `make check`.** Clippy warnings are errors and the codebase is rustfmt-formatted — a bare `cargo clippy`/`cargo fmt --check` must stay clean.

```bash
# Run the app (it's a TUI — takes over the terminal)
cargo run -- <file> --debug          # non-interactive: prints first 5 parsed/formatted blocks and exits
cargo run -- <file> --debug-verbose  # prints ALL blocks — use this to validate parsing/formatting changes
cargo run -- <file> --seed 12345     # reproducible block shuffle
```

`--debug` / `--debug-verbose` are the primary verification tool for parser and formatter changes, since the normal path launches an interactive terminal session.

Machine note: this toolchain is distro Rust (no rustup), so the Makefile points cargo-llvm-cov at system `llvm-cov`/`llvm-profdata` automatically.

## Architecture

Data flow (the whole system is this pipeline):

```
File → Language detection → AST Parser (syn) → Formatter (prettyplease) → Dictionary → TrainingSession → Terminal UI
     ↘ (non-Rust / no AST parser) → Legacy Parser (CommonParser) → Dictionary → ...
```

Both pipelines are orchestrated in `src/main.rs`. Rust gets the full AST pipeline; Python/JS/Go fall back to the legacy regex/token-based `CommonParser`.

### Layers and their contracts

- **`core/`** — shared types: `Language` enum (add new languages here), `AstBlock`/`AstBlockType` (AST pipeline), `SemanticBlock`/`Token` (legacy pipeline), `Statistics`/`TrainingResult`.
- **`parsers/`** — extraction only, no formatting. Two parallel abstractions:
  - `AstParser` trait (`ast_parser.rs`) + `AstRustParser` (`ast_rust.rs`, uses `syn`) — the modern path. Produces raw `AstBlock`s with tokenized (ugly) source text; formatting is deliberately someone else's job.
  - `LanguageParser` trait (`traits.rs`) + `CommonParser` — the legacy fallback path.
  - `ParserFactory` (`mod.rs`) creates both; `Parser` is a concrete enum (not trait objects) to avoid object-safety issues.
- **`formatters/`** — `CodeFormatter` trait; `RustFormatter` uses `prettyplease`, `FallbackFormatter` returns source unchanged. `create_formatter(language)` is the factory.
- **`dictionary/`** — `Dictionary` holds blocks (built via `from_formatted_blocks` for the AST path or `from_parse_result` for legacy), filters by size, and creates `TrainingSession`s with `SessionConfig` (duration, seed, targets).
- **`ui/`** — ratatui/crossterm TUI. `ModernTerminalTrainer` (exported as `TerminalTrainer`) drives sessions; `theme/` and `widgets/` are the extension points. Has its own `UiError` separate from the top-level `clikeyrs::Error` in `lib.rs`.

### Non-obvious design points

- **Control-flow blocks are wrapped in synthetic functions.** Loops, ifs, and match expressions extracted from function bodies are wrapped like `fn practice_for_loop() { ... }` so they're valid Rust that `prettyplease` can format. Keep this invariant when touching extraction.
- **Signature/body separation.** For each function the AST parser emits both a signature-only block (empty body) and the complete function as separate practice units.
- **100% formatting success is an explicit goal.** Every AST block must come out of the formatter formatted (verify with `--debug-verbose`); no "formatting failed" blocks should appear.
- **No `Date`/randomness surprises:** shuffle uses `fastrand` with an optional `--seed` for reproducible sessions.

### Adding a new language (AST path)

1. Add variant to `Language` in `src/core/mod.rs` (extension mapping + name).
2. Implement `AstParser` for it in `src/parsers/`.
3. Implement `CodeFormatter` in `src/formatters/` using the language's standard formatter.
4. Register in `ParserFactory::create_ast_parser` and `formatters::create_formatter`.

## Conventions

- Tests are inline `#[cfg(test)]` modules in the same file as the code; formatter tests compare full multiline strings.
- **Tests must be deterministic**: anything using shuffle/randomness takes a fixed seed (`SessionConfig::with_seed`); no wall-clock timing assertions, no network, no real terminal (widgets are tested by rendering into a `ratatui` `Buffer`).
- **Architecture rules are enforced by `tests/architecture.rs`** (run via `make arch`): the layering is `core ← parsers/formatters ← dictionary ← ui` (config → core only); `ratatui`/`crossterm` are confined to `ui`, `syn`/`quote`/`prettyplease` to `parsers`/`formatters`. If you add a legitimate new dependency edge, update `ALLOWED_DEPS`/`CONFINED_CRATES` in that file deliberately — don't work around the test.
- Coverage gate is 80% lines (`make coverage`), excluding `src/main.rs` and `src/ui/terminal/mod.rs` (interactive-only surfaces). New logic should come with tests that keep the gate green.
- Every module directory has its own `README.md` with implementation patterns and constraints — read the relevant one before significant changes there, and update it when behavior changes (this is a stated project standard).
