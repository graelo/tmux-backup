# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.9.0] - 2026-12-11

### Security

- Update `serde_json` to 1.0.157 to resolve RUSTSEC-2026-0649 (deserializing
  `RawValue` from a `Map` skips JSON validation) and RUSTSEC-2026-0650
  (parsing `Value` from untrusted input can overflow the stack)
- Replace the unmaintained `chrono` crate with `jiff` to resolve
  RUSTSEC-2026-0543. Backup filenames keep their six-digit local-time
  timestamp, so existing archives stay readable, and age reports and
  compaction windows keep their local-time semantics

### Changed

- Update patch-level dependencies and bump `jiff` to 1.1
- Migrate to the new `tmux-lib` API and require tmux 3.8 or later.
- Restore reports an invalid archived window layout as an error instead of
  panicking. The archive format is unchanged.
- **Breaking (internal)**: `Backup::creation_date`, `Autosave::modified_at` and
  the `age` methods now use `jiff::civil::DateTime` instead of chrono's
  `NaiveDateTime`, and `Error` gains a `Time` variant

## [0.8.0] - 2026-10-27

### Added

- The catalog binding opens a simple `display-popup` (50% width and height,
  closing on any key press) instead of a full session inside the popup

### Changed

- Update patch-level dependencies

### Security

- Update the zstd stack (`zstd` 0.14.3, `zstd-safe` 8.2.0, `zstd-sys` 2.1.2)
  to resolve RUSTSEC-2026-0391 (data leak on a reused zstd context),
  RUSTSEC-2026-0398 (out-of-bounds `Vec` length in `Seekable::decompress`),
  RUSTSEC-2026-0403 (uninitialized memory exposed when decompression of a
  legacy frame fails) and RUSTSEC-2026-0410 (memory corruption in the
  wasm32 allocator shim)

## [0.7.0] - 2026-10-11

### Added

- Add a `tmux-backup(1)` manpage and `make man` validation target

### Fixed

- Autosave reports reached the wrong tmux client whenever a second client was
  attached. They were addressed with `display-message -t`, which is a target
  *pane*; selecting a client needs `-c`
- Autosave read the selected client through a hand-written tmux format that
  no longer matched what tmux-lib parses, so it failed outright

### Changed

- Update `tmux-lib` to 0.7, which requires tmux 3.4 or later
- `save` and `autosave` run over one tmux control connection rather than
  forking a tmux client per command and per pane, falling back to forking
  when no control client can attach. **Breaking:** `save` takes the client to
  record, which the caller resolves before attaching, because tmux may name
  an attached control client as the current one
- **Breaking:** drop the async runtime. `save`, `autosave`, `restore` and the
  `Catalog` methods are plain functions, and the `smol`, `async-fs` and
  `futures` dependencies are gone, taking 33 crates out of the build. The
  concurrency is unchanged: the metadata query overlaps the pane captures, and
  each pane is captured, and each session restored, on its own thread
- Migrate to the synchronous tmux-lib API: every tmux call is now a method on
  a `Tmux` handle created once per run. Pane captures keep their per-pane
  parallelism, and each session restore now runs as one blocking sequence
  rather than task-hopping between tmux calls
- Stop invoking tmux directly. Naming the current client, listing clients and
  displaying a message to a chosen client are tmux-lib operations now, so this
  crate spawns no tmux process of its own
- Consolidate local verification in the `Makefile`: `make check` is the
  pre-push gate, `make check-all` is the pre-PR gate, and `make coverage`
  generates an HTML coverage report
- Reduce the crate documentation to a short README pointer; the full end-user
  documentation now lives only in `README.md`

### Security

- Align CI with github-actions-playbook v1.9: switch the Rust toolchain
  install to the pinned `actions-rust-lang/setup-rust-toolchain` v2.0.0 with
  `cache: false` (explicit `actions/cache` steps keep doing the caching), drop
  the now-unneeded zizmor `superfluous-actions` suppressions, and trust the
  Homebrew tap before tapping it in the release workflow
- Drop the dead `[build-dependencies]` (`clap`, `clap_complete` — completion
  generation moved into the binary long ago) and the `homepage` field
  redundant with `repository`: nightly cargo warns about both
  (`cargo::unused_dependencies`, `cargo::redundant_homepage`), which the
  toolchain action's `build-warnings: deny` turns into CI failures

### Documentation

- A backup taken on tmux 3.8 cannot be restored on an earlier tmux. tmux 3.8
  records every window's layout in a new format that earlier versions reject,
  so the restore fails with `invalid layout`, after creating the sessions and
  their panes but before arranging them

## [0.6.0] - 2026-08-09

### Added

- `autosave` command for scheduler-driven rolling recovery archives,
    atomically replacing `autosave.tar.zst` with optional Tmux error reporting
- Catalog status for the separate autosave archive; it is excluded from
    retention and compaction, and default restore selects the newer ordinary
    backup or autosave

## [0.5.20] - 2026-05-21

### Changed

- Release workflow: pass `--prerelease="${IS_PRERELEASE}"` as a single quoted
  bool expansion (gh accepts `--prerelease=true|false` via cobra/pflag),
  dropping the prior `PRERELEASE_FLAG` ternary + unquoted expansion. No
  shellcheck SC2086 trip, no word-splitting tricks

## [0.5.19] - 2026-05-21

### Changed

- Release workflow: accept pre-release tags (`v*.*.*-rc*`, `-beta*`, etc.) in
  addition to stable `vX.Y.Z` tags
- Hoist hardcoded values in the Homebrew formula bump job into workflow `env`
  vars for easier maintenance

## [0.5.18] - 2026-05-21

### Changed

- Align matrix jobs across CI workflows with the github-actions-playbook
  conventions (consistent job/step naming, tighter scope)
- Bump dependencies (Cargo patches and GitHub Actions SHA pins via Renovate)

### Fixed

- Release workflow: replace the broken `mislav/bump-homebrew-formula-action`
  with Homebrew's built-in `brew bump-formula-pr`. The third-party action
  rejected GitHub's new HTTP 303 codeload redirects, breaking the tap bump
  on every release (upstream issue
  [mislav/bump-homebrew-formula-action#340](https://github.com/mislav/bump-homebrew-formula-action/issues/340))

### Security

- Pin explicit `permissions` blocks on jobs that use
  `create-github-app-token`, applying least-privilege to release and
  Renovate workflows

## [0.5.17] - 2026-05-13

### Changed

- Bump MSRV to 1.95; apply `LazyLock`, let-chains, and other Rust 1.80–1.95
  features
- Switch the test runner to `cargo-nextest` (with a dedicated `ci` profile)
- Add `install-binary.sh` so the tmux plugin can fetch the standalone release
  binary on demand
- Adopt the github-actions-playbook layout for CI: prefixed workflow names
  (`ci-*`, `schedule-*`, `_*`), reusable supply-chain audits, conventional
  job/step names, and a tighter compatibility matrix
- Update `tmux-lib` to 0.5
- Bump dependencies

### Security

- Pin every cargo invocation in CI to `--locked` so a stale `Cargo.lock`
  fails the build instead of silently resolving fresh dependencies
- Renovate now respects `minimumReleaseAge: 3 days` and uses a GitHub App
  identity (`graelo-ci-bot`) with grouped patch/minor automerge

### Fixed

- Clippy: drop useless borrows in format args
- Renovate schedule fixed to run weekly on Fridays

## [0.5.16] - 2026-04-17

### Changed

- Linux release binaries are now statically linked against musl
  (`x86_64-unknown-linux-musl`, `aarch64-unknown-linux-musl`), so they run on
  old distros without glibc version constraints
- Linux archives are flattened to unpack a bare `tmux-backup` binary, matching
  the macOS layout and sibling projects
- Release artifacts retention shortened to 1 day

### Fixed

- Renovate vulnerability alerts are now enabled
- Renovate `gitAuthor` matches the GitHub App bot identity
- Correct pinned-version comments for `actions/cache` and
  `bump-homebrew-formula-action`

## [0.5.15] - 2026-04-13

### Security

- Replace long-lived PATs with short-lived GitHub App tokens for release
  automation (Homebrew tap bump, Renovate)

## [0.5.14] - 2026-04-12

### Security

- Add SLSA build provenance attestation to release artifacts
- Skip the cargo cache on pushes to `main` to prevent cache poisoning

## [0.5.13] - 2026-04-11

### Changed

- Bump to Rust edition 2024 and MSRV 1.88
- Switch dependency updates from Dependabot to Renovate (runs Fridays)
- Bump dependencies

### Security

- Harden GitHub Actions workflows: pin third-party actions to commit SHAs,
  scope per-job permissions with least privilege, move secrets from action
  inputs to `env` blocks, and scope release/renovate secrets to dedicated
  GitHub Environments
- Add zizmor and poutine for workflow and CI/CD supply-chain static analysis,
  extracted into reusable workflows
- Remove cache from release workflow to prevent cache poisoning

### Fixed

- Clippy lint on Rust 1.88 (`const_is_empty` assertion in tests)
- Use `gh api` / `GH_TOKEN` for GitHub API calls (no implicit PAT usage)

## [0.5.12] - 2026-03-23

### Fixed

- Release workflow tweaks; re-release of 0.5.11 with no functional changes

## [0.5.11] - 2026-03-23

### Changed

- Drop `cargo-audit` from CI (coverage overlaps with `cargo-pants`)
- Bump `bump-homebrew-formula-action` to v4
- Bump dependencies

## [0.5.10] - 2025-12-20

### Added

- Test coverage for window/pane logic

### Fixed

- More robust window creation during restore

## [0.5.9] - 2025-12-19

### Changed

- Bump MSRV to 1.78
- Drop the Windows CI build
- Bump common GitHub Actions (`actions/checkout`, `actions/cache`)
- Bump dependencies

## [0.5.8] - 2025-11-23

### Changed

- **Breaking (internal)**: migrate from `async-std` to `smol`; upgrade to
  `tmux-lib` 0.4
- Improve `essentials` and `large-scope` CI workflows
- Update `deny.toml`

### Fixed

- Unelide a lifetime flagged by newer clippy

## [0.5.7] - 2024-08-14

### Fixed

- Release workflow: drop deprecated `::set-output`; tighten convco config

## [0.5.6] - 2024-08-14

### Fixed

- Upgrade release-related actions; drop remaining deprecated `::set-output`
- Correct `.convco` config

## [0.5.5] - 2024-08-14

### Added

- `.convco` config so the release changelog follows project conventions

### Changed

- Bump GitHub Actions versions
- Bump dependencies

## [0.5.4] - 2023-08-29

### Changed

- Bump MSRV to 1.70
- Bump dependencies

### Fixed

- Archive filename timestamps now carry microseconds only (narrower format,
  no collision edge cases)

## [0.5.3] - 2023-05-15

### Changed

- Bump dependencies

### Fixed

- Align `catalog` column names

## [0.5.2] - 2023-04-02

### Changed

- Bump MSRV to 1.64
- Switch CI to `dtolnay/rust-toolchain`
- Bump dependencies

## [0.5.1] - 2022-12-10

### Changed

- Clean up `Cargo.toml`
- Bump dependencies

### Fixed

- Clippy warnings surfaced on nightly

## [0.5.0] - 2022-11-11

### Changed

- **Breaking**: backup filenames now include a microsecond-precision timestamp
- Update docs to reflect the longer timestamp
- Bump dependencies

## [0.4.1] - 2022-11-08

### Changed

- Extract `tmux-lib` into a separate crate
- Use more idiomatic clap 4 attributes
- Cleaner, shorter CI workflow structure; don't run `cargo-outdated`/pants on
  non-Linux; download the `cargo-audit` binary directly
- Bump dependencies

## [0.4.0] - 2022-11-05

### Added

- `init` subcommand (renamed from `generate-tmux-plugin-config`) —
  **breaking rename**
- Catalog dirpath display strips `$HOME` when present

### Changed

- Documentation updates (MSRV 1.60 noted)

### Fixed

- Translate the tmux config hook to bash

## [0.3.1] - 2022-10-30

### Added

- `generate-tmux-plugin-config` subcommand to bootstrap tmux integration

### Changed

- Reorder config elements for clarity
- Split tmux buffer cleanup from capture (internal refactor)
- Docs and `tmux-backup.tmux` script updated
- Bump dependencies

## [0.3.0] - 2022-10-26

### Added

- Configurable number of trailing empty lines dropped on save

### Changed

- **Breaking**: bump MSRV to 1.60 (clap v4 requirement)
- **Breaking**: config layout — strategies moved; drop the short option for
  the classic strategy
- Pane capture trims lines and inserts a final ANSI reset code
- zsh panes no longer capture the trailing prompt line
- Inline format args; satisfy clippy pedantic
- Docs and `tmux-backup.tmux` script updated

## [0.2.0] - 2022-09-21

### Changed

- **Breaking**: archive metadata format is now JSON
- Bump dependencies

### Fixed

- Don't attempt to fetch new metadata when restoring outside of tmux

## [0.1.1] - 2022-09-10

### Added

- `tmux-backup.tmux` plugin script for direct tmux integration
- Installation docs

### Fixed

- Release changelog now includes hidden sections

## [0.1.0] - 2022-09-09

### Changed

- Use `nom` throughout tmux-layout parsing; describe nom errors
- Bump dependencies

### Fixed

- Docs: add Rust Edition badge; clean up CI (drop 1.59 matrix entry, silence
  unused steps)

## [0.0.1] - 2022-08-26

Initial public release.

### Added

- Concurrent async capture of tmux sessions, windows, and panes
- Archive saving with zstd-compressed pane content, JSON metadata, and an
  archive format version
- Restore of sessions, windows, pane layouts (parsed with `nom`), and pane
  content including ANSI escape codes
- `catalog` subcommand: `list`, `describe`, `compact` with a classic
  compaction strategy; display columns include filesize and backup age
- Shell completion via `clap_complete`; dirpath completion via `value_hint`
- `save --compact` option
- Strategy configuration via environment variables
- `show_options()` and `session_path` capture through tmux

[Unreleased]: https://github.com/graelo/tmux-backup/compare/v0.9.0...HEAD
[0.9.0]: https://github.com/graelo/tmux-backup/compare/v0.8.0...v0.9.0
[0.8.0]: https://github.com/graelo/tmux-backup/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/graelo/tmux-backup/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/graelo/tmux-backup/compare/v0.5.20...v0.6.0
[0.5.20]: https://github.com/graelo/tmux-backup/compare/v0.5.19...v0.5.20
[0.5.19]: https://github.com/graelo/tmux-backup/compare/v0.5.18...v0.5.19
[0.5.18]: https://github.com/graelo/tmux-backup/compare/v0.5.17...v0.5.18
[0.5.17]: https://github.com/graelo/tmux-backup/compare/v0.5.16...v0.5.17
[0.5.16]: https://github.com/graelo/tmux-backup/compare/v0.5.15...v0.5.16
[0.5.15]: https://github.com/graelo/tmux-backup/compare/v0.5.14...v0.5.15
[0.5.14]: https://github.com/graelo/tmux-backup/compare/v0.5.13...v0.5.14
[0.5.13]: https://github.com/graelo/tmux-backup/compare/v0.5.12...v0.5.13
[0.5.12]: https://github.com/graelo/tmux-backup/compare/v0.5.11...v0.5.12
[0.5.11]: https://github.com/graelo/tmux-backup/compare/v0.5.10...v0.5.11
[0.5.10]: https://github.com/graelo/tmux-backup/compare/v0.5.9...v0.5.10
[0.5.9]: https://github.com/graelo/tmux-backup/compare/v0.5.8...v0.5.9
[0.5.8]: https://github.com/graelo/tmux-backup/compare/v0.5.7...v0.5.8
[0.5.7]: https://github.com/graelo/tmux-backup/compare/v0.5.6...v0.5.7
[0.5.6]: https://github.com/graelo/tmux-backup/compare/v0.5.5...v0.5.6
[0.5.5]: https://github.com/graelo/tmux-backup/compare/v0.5.4...v0.5.5
[0.5.4]: https://github.com/graelo/tmux-backup/compare/v0.5.3...v0.5.4
[0.5.3]: https://github.com/graelo/tmux-backup/compare/v0.5.2...v0.5.3
[0.5.2]: https://github.com/graelo/tmux-backup/compare/v0.5.1...v0.5.2
[0.5.1]: https://github.com/graelo/tmux-backup/compare/v0.5.0...v0.5.1
[0.5.0]: https://github.com/graelo/tmux-backup/compare/v0.4.1...v0.5.0
[0.4.1]: https://github.com/graelo/tmux-backup/compare/v0.4.0...v0.4.1
[0.4.0]: https://github.com/graelo/tmux-backup/compare/v0.3.1...v0.4.0
[0.3.1]: https://github.com/graelo/tmux-backup/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/graelo/tmux-backup/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/graelo/tmux-backup/compare/v0.1.1...v0.2.0
[0.1.1]: https://github.com/graelo/tmux-backup/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/graelo/tmux-backup/compare/v0.0.1...v0.1.0
[0.0.1]: https://github.com/graelo/tmux-backup/releases/tag/v0.0.1
