# Contributing

Thanks for helping with Langmeld. Bug reports, ideas, documentation fixes, translations and
code are all welcome, and you don't need to be an expert: a clear report of what didn't work
already helps. For anything large, open an issue first so we can agree on the approach before
you build it.

Langmeld is experimental and at an early stage, so expect things to change. For what the
project is, see [README.md](README.md).

This file is how work is done here, for people and AI agents alike. Changelog, version and
release rules are in [docs/releasing.md](docs/releasing.md).

## Setup

Requires [rustup](https://rustup.rs/), which installs the toolchain pinned in
`rust-toolchain.toml`, and a C linker (`cc`). With [Nix](https://nixos.org/) flakes enabled,
`nix develop` provides both, plus the other development tools; [direnv](https://direnv.net/)
users can run `direnv allow` instead.

```sh
git clone https://github.com/Slyverr/langmeld.git
cd langmeld
cargo fetch --locked
```

Verify it works by running the tests (below).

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

## Layout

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

## Rules

- Follow existing patterns; the formatter and linter have the final word.
- Group source files by what they are about. When a folder collects unrelated concerns, give
  each its own subfolder, named after it; don't make a folder for a single file, and split a
  file that has come to cover more than one thing.
- One concern per change, without unrelated refactors.
- Add tests for new behavior.
- Discuss first: new dependencies, changes to public interfaces or file formats, CI and build
  configuration, deleting files, anything security-related.
- Never commit secrets, edit generated files by hand, or rewrite published history.
- **Done:** a change is done when it has been shown working, not only when its tests pass.
- **Maintainer-owned:** the grammar that describes `.langmeld` files and the public API of
  the `langmeld` crate. Others propose changes to them; the maintainer writes or approves
  them.

## Code conventions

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

## Changes

1. Branch from `main`: `<type>/<short-description>`, for example `feat/export-csv` or
   `fix/login-crash`. Fork the repository first if you can't push to it. A fix for a
   published version may target a `release/vX.Y` branch (see
   [releasing](docs/releasing.md)).
2. Run `cargo xtask check` (see [Setup](#setup)). CI runs on every pull request and must pass before
   merging. For a pull request that changes only documentation it skips the jobs that cannot be
   affected, and still runs the tests, which read some of the documents.
3. Update the README, the [docs](docs/README.md) or this file if behavior, setup, usage or
   commands changed, and the changelog if users will notice the change.
4. Open a pull request: what changed and why, the checks you ran, and whether it needs no
   release, a patch or a minor one. Fill in the
   [pull request template](.github/pull_request_template.md), also when you open it from the
   command line.

## Documentation

- The [README](README.md) stays short: intro, install, quickstart.
- Anything deeper goes in [docs/](docs/README.md), which explains its structure and rules.
- Docs change with the code: update affected docs in the same branch, including this file
  when setup, commands or structure change.

## Merging

- Every change reaches `main` or a release branch through a pull request, including
  maintainers' own. The first commit and release commits are the only exceptions.
- The checks must pass before merging.
- Merge by rebasing, never squashing, so each commit lands as written and history stays linear.
- A maintainer reviews contributors' pull requests. Maintainers' own need no approval.

## Commits

[Conventional Commits](https://www.conventionalcommits.org/): `type(scope): summary`, with
`feat`, `fix`, `perf`, `refactor`, `test`, `docs`, `build`, `ci` or `chore`. Add `!` after
the type or scope for a breaking change. Each commit is one complete change that leaves the
project working; give each crate its own commit when that stays true.

If you forgot part of the change you just committed, and that commit is not pushed, add it to
that commit (`git commit --amend`) instead of making a new one; for an earlier unpushed
commit, use `git commit --fixup` and squash it in. Keep unrelated work separate, and never
rewrite a commit that has been pushed.

The scope says where the change is, in at most two parts, `area/part`, and never three:

- **Area:** a crate by its full name, or a top-level folder such as `examples` or `docs`.
- **Part:** one feature or module inside that area.

Pick it from what the commit touches:

1. One part of one area: both, as in `fix(langmeld-cli/web): …`.
2. Several parts of one area: the area alone, as in `feat(langmeld-cli): …`.
3. Several areas: the one the change is about, if the others only follow it; otherwise no
   scope.
4. Repository-wide files and settings: no scope.

Name areas and features, not file paths.

The body is optional. Add one when the commit covers several changes, when the summary does
not explain why, or when someone has to do something after it. Wrap it at about 72
characters, and don't list the files touched or repeat the title:

```text
fix(area/part): say what the change does, in the imperative

A short paragraph on what was wrong or missing, and how this solves it.

- One line for each notable change
- Another one

Anything else worth knowing: trade-offs, limits, what to do after
updating. Leave this out if there is nothing to add.

Fixes #12
```

The last lines are references: `Fixes #12` closes the issue, `Refs #12` only links it, and a
breaking change adds `BREAKING CHANGE: what users must do`. Commit messages carry no
co-author or tool credit lines.

## Reporting problems

Use the bug report or feature request form. Say what you expected, what happened, how to
reproduce it, and your version. Report security issues
[privately](https://github.com/Slyverr/langmeld/security/advisories/new), never in a public
issue.

## License

Contributions are accepted under the project's licenses, [MIT](LICENSE-MIT) or
[Apache-2.0](LICENSE-APACHE), at your option.
