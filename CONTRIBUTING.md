# Contributing to Langmeld

Thanks for your interest in Langmeld! Contributions of every size are welcome, from a typo
fix or a bug report to a new feature.

Langmeld is experimental and at an early stage, so expect things to change. For what the
project is, see [README.md](README.md).

## Ways to contribute

- **Report a bug:** see [Reporting issues](#reporting-issues).
- **Suggest an idea:** open an issue before building it, so the approach can be agreed.
- **Improve the docs:** fix whatever is unclear, missing or out of date.
- **Write code:** start with [Setup](#setup), then follow the [Workflow](#workflow).

## Contents

| To | Read |
|----|------|
| Get started | [Setup](#setup), [Commands](#commands), [Project structure](#project-structure) |
| Make a change | [Workflow](#workflow), [Rules](#rules), [Code conventions](#code-conventions) |
| Submit it | [Commits](#commits), [Changelog](#changelog), [Documentation](#documentation), [Pull requests](#pull-requests) |
| Publish a version | [Releases](#releases) (maintainers) |

This file is the source of truth for how work is done in Langmeld, by humans and AI agents
alike.

## Setup

You need [rustup](https://rustup.rs/), which installs the toolchain pinned in
`rust-toolchain.toml`, and a C linker (`cc`). With [Nix](https://nixos.org/) flakes enabled,
`nix develop` provides both, plus the other development tools; [direnv](https://direnv.net/)
users can run `direnv allow` instead.

```sh
git clone https://github.com/Slyverr/langmeld.git
cd langmeld
cargo fetch --locked
```

Verify it works by running the tests (see Commands).

## Commands

| Task | Command |
|------|---------|
| Setup | `cargo fetch --locked` |
| Build | `cargo build --workspace --locked` |
| Run | `cargo run -p langmeld-cli --locked` |
| Test | `cargo nextest run --workspace --locked` (doc tests: `cargo test --workspace --doc --locked`) |
| Lint | `cargo clippy --workspace --all-targets --locked -- -D warnings` |
| Format | `cargo fmt --all` (check only: add `--check`) |
| WASM check | `cargo build -p langmeld-syntax -p langmeld-meta -p langmeld-ide -p calc-web --target wasm32-unknown-unknown --locked` |
| Mutation tests | `cargo mutants` (needs time; the nightly run does it and only reports) |
| **Check (local)** | `cargo xtask check`: format, lint, tests and WASM build in under two minutes |
| Pull-request set | `cargo xtask ci`: the same with more test cases, plus doc tests, WASM tests in Node, and an end-to-end test that starts a language of every layout of programs and builds it |

## Project structure

| Path | Contains |
|------|----------|
| `crates/langmeld/` | Facade: the only crate users depend on |
| `crates/langmeld-syntax/` | Core types, lexer, grammar, parser engine, syntax tree |
| `crates/langmeld-meta/` | `.langmeld` format, `langmeld.toml`, code generation |
| `crates/langmeld-ide/` | Binding, projects, language server, editor packaging |
| `crates/langmeld-cli/` | The `langmeld` binary and the CLI kit |
| `examples/` | Languages built with Langmeld, each with its own tests |
| `tests/` | Corpus files, the runner that checks them, `stress/`, a language that holds the format to its promises, `typed/`, a language that holds the generated Rust types to theirs, and `editors/`, the checks that run an editor and a browser, which the pull request workflow runs (see its README) |
| `fuzz/` | Fuzz targets (nightly Rust; its own workspace) |
| `xtask/` | The `cargo xtask` commands (its own workspace) |
| `docs/` | In-depth documentation |
| `.github/` | Issue and pull request templates |
| `.github/workflows/` | CI on every pull request, and the longer nightly run |
| `nix/` | The Nix development shell, loaded by `flake.nix` |

## Workflow

1. Open or pick an issue for anything non-trivial, so the approach can be agreed first.
2. Branch from `main`: `<type>/<short-description>` (e.g. `feat/export-csv`,
   `fix/login-crash`). Fork the repository first if you can't push to it.
3. Keep changes focused: one concern per branch, no unrelated refactors.
4. Before pushing, run `cargo xtask check` (see Commands).
5. Update [CHANGELOG.md](CHANGELOG.md) in the same commit as a user-facing change (see
   Changelog).
6. Update docs affected by the change (see Documentation).
7. Open a pull request (see Pull requests).

## Rules

- **Always:** follow existing patterns in the code you touch; add tests for new behavior.
- **Discuss first:** new dependencies, changes to public APIs or file formats, CI/build
  configuration, deleting files, anything security-related.
- **Never:** commit secrets or credentials; edit generated files by hand; rewrite `main`
  or a published tag.
- **Done:** a change is done when it has been shown working, not only when its tests pass.
- **Maintainer-owned:** the grammar that describes `.langmeld` files, the public API of the
  `langmeld` crate, and the learning exercise in `spike/`. Others propose changes to them;
  the maintainer writes or approves them.

## Code conventions

- Follow the existing style; the formatter and linter are the final word.
- Never panic on user input. Use `expect` only for real invariants, and state the reason.
- `unsafe` code is forbidden by the workspace lints.
- `langmeld-syntax`, `langmeld-meta` and `langmeld-ide` must keep building for
  `wasm32-unknown-unknown`: no threads, time or stdio, and no filesystem except where
  `langmeld-meta` reads files from disk, which is left out of that build.
- For the lexer, parser, validation and binding, write the test before the implementation.
- Don't add speculative options, crates or public items. Keep items `pub(crate)` unless
  they are meant to be public API.
- Define each version number in one place.
- Examples, tests and docs use invented names and languages of their own, never those of
  other projects.
- Public APIs need documentation, and code blocks in docs must compile.
- `examples/` holds languages built with Langmeld only, each showing what the framework can
  do. Prefer a few that show a lot over many small ones.

## Commits

Use [Conventional Commits](https://www.conventionalcommits.org/). The title says where the
change took effect:

| Change | Title | Example |
|--------|-------|---------|
| Inside one area | `<type>(<area>/<scope>): <summary>` | `feat(langmeld-syntax/lexer): add nested comments` |
| Repository | `<type>(<scope>): <summary>` | `chore(release): prepare v0.2.0` |
| Repository, no clear scope | `<type>: <summary>` | `docs: fix broken links` |

- `<area>` is a crate's full name or a top-level folder, such as `examples` or `docs`, and
  `<scope>` is the part of it that the work targets.
- Types: `feat`, `fix`, `docs`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`.
- The body is optional. Add one when the reason isn't obvious: say what was wrong or
  missing and why it matters, then what changed. Leave a blank line after the title, wrap
  at 72 characters, and use plain sentences or short bullets. Don't list the files touched
  or repeat the title.
- Commit messages carry no co-author or tool credit lines.
- Breaking changes: add `!` before the colon (`feat(langmeld-syntax/parser)!: ...`) and
  explain in the body.
- Every commit builds. Give each crate its own commit when that stays true.
- Before a pull request is merged, fold each fix for its own work into the commit it fixes.

## Changelog

[CHANGELOG.md](CHANGELOG.md) follows [Keep a Changelog](https://keepachangelog.com/).

- Add an entry under `## [Unreleased]` for every user-facing change, in the matching
  section: `Added`, `Changed`, `Deprecated`, `Removed`, `Fixed`, `Security`. Create a
  section only when it gets its first entry; never leave empty ones.
- Put the entry in the commit that makes the change, not in a batch at the end. If it was
  forgotten, fold it into that commit, or add a `docs(changelog): ...` commit if you would
  rather not rewrite the branch.
- Write for users, not developers: what changed and why it matters, one line each.
- Skip internal-only changes (refactors, CI, tests) unless they affect users.

## Documentation

- The [README](README.md) stays short: intro, install, quickstart.
- Anything deeper goes in [docs/](docs/README.md), which explains its structure and rules.
- Docs change with the code: update affected docs in the same branch, including this file
  when setup, commands or structure change.

## Pull requests

Fill in the [pull request template](.github/pull_request_template.md); GitHub adds it to a
new pull request. A pull request opened from the command line must use it too.

Every change reaches `main` through a pull request, however small. Once every check passes,
it is merged with **Rebase and merge**, which keeps each commit and a linear history.

## Releases

Only maintainers release. Contributors add their line under `## [Unreleased]` and leave
version numbers and tags alone.

Versions follow [Semantic Versioning](https://semver.org/): MAJOR for breaking changes,
MINOR for features, PATCH for fixes. While the version is 0.x, a breaking change bumps
MINOR.

### When to release

Release a minor or major version when its features are ready. Release a patch at once for
an urgent fix: a crash, a wrong result, a security problem or a broken install. Other fixes
wait under `## [Unreleased]` until together they are worth an upgrade, or until the next
minor version. Changes that users would not notice, such as tests, CI or refactoring, need
no release.

### How to release

The release is one commit, `chore(release): prepare vX.Y.Z`, at the end of the pull request
that holds the last changes. If those changes are already merged and nothing else is
pending, open a pull request with only this commit.

1. In [CHANGELOG.md](CHANGELOG.md), rename `## [Unreleased]` to
   `## [X.Y.Z] - YYYY-MM-DD` and add a fresh empty `## [Unreleased]` above it.
2. In `Cargo.toml`, set `version` under `[workspace.package]` and in the entries for our own
   crates under `[workspace.dependencies]` (a test fails when they differ). Update
   `Cargo.lock` and `fuzz/Cargo.lock` too.
3. Commit, and merge the pull request once every check passes.
4. Update `main`, then put a signed tag on the release commit and push it. Merging gives
   commits new hashes, so tag the one on `main`, not the one on the branch.

   ```sh
   git switch main && git pull --ff-only
   git log -1 --oneline                  # the chore(release) commit, or find its hash
   git tag -s vX.Y.Z <hash> -m vX.Y.Z
   git push origin vX.Y.Z
   ```

Pushing the tag runs the release workflow. It checks that the tag matches the workspace
version, builds the `langmeld` binaries for Linux, macOS and Windows, and creates the GitHub
Release with the changelog section as its notes. When the repository variable
`PUBLISH_CRATES` is `true`, it also publishes the five crates to crates.io in dependency
order, which cannot be undone. A crate whose version is already there is skipped, so a
failed run can be repeated.

## Reporting issues

Open an issue with the bug report or feature request form. For a bug, include what you
expected, what happened, steps to reproduce, and your version and environment. Report
security issues
[privately](https://github.com/Slyverr/langmeld/security/advisories/new), not in public
issues.
