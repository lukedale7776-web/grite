# AGENTS.md

grite is a git-native issue tracker: issues are an append-only event log stored in `refs/grite/*`, merged with CRDT semantics, and materialized into a local sled database.

## Commands

These match `.github/workflows/ci.yml`:

- Format check: `cargo fmt --all -- --check`
- Lint: `cargo clippy --all-targets --all-features -- -D warnings`
- Test: `cargo test --all --verbose`
- Build: `cargo build --release --all`

CI runs tests on ubuntu-latest and macos-latest. Debug logging: `RUST_LOG=debug cargo run --bin grite -- issue list`.

## Project layout

- `crates/libgrite-core`: event types, hashing, projections, sled store, signing, context (symbol) extraction
- `crates/libgrite-git`: WAL commits, ref sync, snapshots, distributed lease locks
- `crates/libgrite-ipc`: IPC message schemas (rkyv), daemon lock, client/server
- `crates/libgrite-cli`: library API for driving grite from Rust (many functions are still `todo!()`, see #36)
- `crates/grite`: the `grite` CLI binary (clap definitions in `src/cli.rs`, commands in `src/commands/`)
- `crates/grite-daemon`: optional background daemon
- `crates/grite-bench`: TUI benchmark for concurrent agent writes
- `docs/`: design and reference docs (data model, WAL, locking, CLI JSON contract, roadmap)
- `documentation/`: MkDocs site sources
- `packaging/`, `scripts/`, `install.sh`: distribution (npm, pip, gem, Chocolatey, Homebrew)

## Conventions

- JSON output and errors follow `docs/cli-json.md`: an envelope with `schema_version`, `ok`, and `data` or `error.code`. Error codes there are documented as stable; do not rename them.
- Exit codes come from `GriteError::exit_code` in `crates/libgrite-core/src/error.rs` (0 ok, 2 invalid args, 3 not found, 4 conflict, 5 environment, 6 IPC, 1 other). `docs/cli-json.md` does not list 6 yet.
- Errors are `GriteError` (thiserror); return them rather than panicking. Add suggestions in `GriteError::suggestions` for user-facing errors.
- Design principles from `CONTRIBUTING.md`: git is the source of truth, never write tracked files in the user's working tree, the daemon is optional, merges are deterministic.
- Format with `cargo fmt`, keep clippy clean, add tests for new behaviour, keep commits focused.

## What not to touch

- `.github/workflows/release.yml`, `scripts/release.sh` and `packaging/`: publishing needs maintainer secrets. Release problems are tracked in #35.
- `Cargo.lock`: only change it when you add or bump a dependency your PR needs.
- `docs/hash-vectors.md` and hashing/WAL encoding code: changing these breaks compatibility with existing repositories. Open an issue first.
- README claims and install instructions: open an issue instead of editing them.
- `.claude/skills/grite/SKILL.md` and the AGENTS.md template in `crates/*/src/agents_md.rs` are what grite installs into other repositories; change them only as part of an issue that asks for it.

## Picking work

- Look for issues labelled `agent-ready`: https://github.com/tokenshore/grite/issues?q=is%3Aissue+is%3Aopen+label%3Aagent-ready
- Project board: https://github.com/orgs/tokenshore/projects/1
- Comment on the issue to claim it before starting. One issue per PR.
- Run the format, lint and test commands above before opening a PR, and say in the PR how you tested.
