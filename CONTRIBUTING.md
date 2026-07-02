# Contributing to Konayuki

Thanks for your interest in contributing! Konayuki is a small project with a
deliberately small scope: it queues audio files and plays them. Bug fixes and
polish are always welcome; larger features should start as an issue so we can
discuss whether they fit.

## Language policy

Everything in this repository is written in **English**: code, comments, commit
messages, issues, pull requests, and documentation. The UI is English-only and
the project does not use i18n — please don't submit translation infrastructure.

## Development setup

The only supported development environment is the Nix dev shell:

```console
$ nix develop
$ cargo run
```

The shell hook compiles the GSettings schema into `.schemas/` and points
`GSETTINGS_SCHEMA_DIR` at it. Running `cargo run` outside `nix develop` will
panic at startup because `gio::Settings::new()` cannot find the schema.

With [direnv](https://direnv.net/), `direnv allow` enables the `.envrc`
(`use flake`) so the shell loads automatically.

Verify your changes before opening a PR:

```console
$ cargo fmt --check
$ cargo clippy -- -D warnings
$ cargo test
$ nix build
```

## Coding conventions

- **Rust style**: `rustfmt` defaults, enforced with `cargo fmt`. Keep
  `cargo clippy` clean.
- **UI is built in Rust code directly** — no Blueprint, no `.ui` XML files.
- **Architecture**: the GStreamer player stays decoupled from the UI; they talk
  through a mediator (`PlayerState`) with signals. Don't wire widgets straight
  to the pipeline.
- **App id**: the GSettings schema id, desktop file name, `APP_ID` constant,
  and icon name must all stay `io.github.Restoration.Konayuki`.
- **Dependencies**: adding a crate is a design decision — open an issue first.
- **MSRV**: tracks the current `rustc` in nixpkgs unstable; no separate pin.
- Update `Cargo.lock` in the same commit as any `Cargo.toml` change, or CI's
  `nix build` will fail.

## Commit style

- Small, atomic commits: one logical change per commit.
- Subject line in the imperative mood, ≤ 72 characters, no trailing period
  (e.g. `Add seek bar to the player controls`).
- Add a body when the *why* isn't obvious from the diff.
- Reference issues in the body (`Fixes #12`) where applicable.

## Versioning and changelog

- Releases follow [Semantic Versioning](https://semver.org/); tags are
  `v<version>` (e.g. `v0.1.0`).
- User-visible changes go in `CHANGELOG.md`, which follows
  [Keep a Changelog](https://keepachangelog.com/) — add your entry under
  `Unreleased` in the same PR.

## License

By contributing you agree that your work is licensed under
GPL-3.0-or-later, the project license.
