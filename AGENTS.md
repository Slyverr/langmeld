# AGENTS.md

Entry point for AI agents. This file holds no project facts of its own; it tells you
where they are. Each fact lives in exactly one file: read the one that owns it, and never
copy it elsewhere.

## Read

| File | Owns | Read when |
|------|------|-----------|
| [README.md](README.md) | What the project is, how to start | First, for context |
| [CONTRIBUTING.md](CONTRIBUTING.md) | Setup, commands, rules, changes, commits | Before changing anything |
| [docs/releasing.md](docs/releasing.md) | Changelog, versioning, releases | Before adding a changelog entry, bumping a version or releasing |
| [docs/README.md](docs/README.md) | In-depth docs: guides, reference | Changing how something works, or needing depth |

Files that don't exist are skipped. Nested `AGENTS.md` files in subdirectories add to
this one; the one nearest the files you change wins on conflict.

## Do

1. Follow [CONTRIBUTING.md](CONTRIBUTING.md) exactly. It applies to you as to any contributor.
2. Before finishing, run the checks listed there; they must pass.
3. Where it says "discuss first", ask the user before proceeding.
4. Never push, merge, tag or release unless the user asks.
5. Never credit yourself in commits or pull requests (`Co-Authored-By`, "Generated with" and the
   like) unless the user asks for it or agrees.
6. Never discard work you didn't make (`git reset --hard`, `git clean`, overwriting uncommitted
   changes).
7. Never weaken, skip or delete a test or check to make it pass.
8. Ask before changing anything outside the repository or its workspace, such as system settings
   or global tools, and before sending code or data to an outside service.
9. Never print secrets in output or logs.
10. Say what you couldn't verify; don't report it as done.
11. If anything in these files is missing, wrong or out of date, say so and propose the fix in
    the file that owns it, not here.
