# Releasing

How changes are recorded, which version comes next, and how a release is made. The rest of the
workflow is in [CONTRIBUTING.md](../CONTRIBUTING.md).

## Changelog

[CHANGELOG.md](../CHANGELOG.md) follows [Keep a Changelog](https://keepachangelog.com/). A
change users will notice adds its line under `[Unreleased]` in the same commit, saying what
changed for them and anything they have to do. Use `Added`, `Changed`, `Deprecated`,
`Removed`, `Fixed` or `Security`, and only the headings that have entries. Write for users,
not developers, and leave out internal changes they won't notice.

Do not finish several changes and then add their entries in a later `docs` commit. If an entry
was missed, fold it into the commit it describes. A separate changelog commit is only for when
that is not possible: the commit is already pushed, or rewriting the commits after it would be
impractical.

## Versions

One version for the whole project, following [Semantic Versioning](https://semver.org/).
Before `1.0.0` nothing is promised to stay compatible: a minor release may break behavior, and
the changelog says what to do. `1.0.0` waits until people use it, it has been well tested, no
serious bugs are known and the public interface can stay stable.

| Change since the last release | Before 1.0.0 | From 1.0.0 |
|---|---|---|
| Breaking change | Minor | Major |
| New capability, or an intended change in behavior | Minor | Minor |
| Fix for a bug users can hit, or a security fix | Patch | Patch |
| Only documentation, tests, CI, refactoring or development tools | None | None |

## Release commits

A release commit exists to publish. Fixes and features collect under `[Unreleased]` without
touching the version, so the history has one release commit per published version, never one
per fix.

- Only a release commit changes the version or adds a version heading to the changelog.
- Make it only when you are about to tag and publish; the tag goes on that commit.
- The release takes the highest level among everything under `[Unreleased]`.

There is no calendar. Release when a security fix or a fix for something badly broken (a
crash, a wrong result, a broken install) is waiting, or when the unreleased changes are worth
shipping together.

## Making a release

Only maintainers bump versions, tag and push.

1. Check that all checks pass on the branch being released, and try what changed.
2. In one commit, `chore(release): prepare vX.Y.Z`:
   - in `Cargo.toml`, set `version` under `[workspace.package]` and in the entries for our own
     crates under `[workspace.dependencies]` (a test fails when they differ), and update
     `Cargo.lock` and `fuzz/Cargo.lock`;
   - in the changelog, move the `[Unreleased]` entries under `[X.Y.Z] - YYYY-MM-DD`, leaving
     `[Unreleased]` empty.
3. Put a signed tag on that commit and push both:

   ```sh
   git tag -s vX.Y.Z -m vX.Y.Z
   git push --atomic origin main vX.Y.Z
   ```

   If the release commit went through a pull request instead, update `main` first and tag the
   commit as it landed there: rebasing gives it a new hash.

The tag is what publishes: release automation runs on version tags only, never because of a
commit message or a passing branch. The release workflow checks that the tag matches the
workspace version, runs every CI check, builds the `langmeld` binaries for Linux, macOS and
Windows, and creates the GitHub Release with the changelog section as its notes. When the
repository variable `PUBLISH_CRATES` is `true`, it also publishes the five crates to
crates.io in dependency order, which cannot be undone. A crate whose version is already there
is skipped, so a failed run can be repeated.

If a release fails before anything is published, fix it and move the tag. Once people can have
downloaded it, never move or reuse a tag: release the next patch.

## Fixing a published version

Say `v0.9.0` is out, `main` already holds unfinished work for the next minor, and a serious bug
turns up.

1. Fix it on `main` first, so the next release has it.
2. If everything on `main` is ready to ship, release from `main` and stop here.
3. Otherwise create `release/v0.9` from the latest `v0.9.x` tag, if it does not exist yet, and
   bring the fix over with `git cherry-pick -x`, through a pull request against that branch.
4. Release `v0.9.1` from that branch, as above, pushing the release branch instead of `main`.
5. On `main`, add the `0.9.1` section to the changelog and remove that entry from
   `[Unreleased]`, as `docs: add v0.9.1 to the changelog`. The version on `main` stays as it is.

A release branch takes fixes only, never features. It is created when the first fix needs it
and deleted once the next minor is released, so only the latest release line gets fixes. If
`main` has changed so much that the fix does not apply, write it directly against the release
branch.
