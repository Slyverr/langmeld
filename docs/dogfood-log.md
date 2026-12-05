# Dogfood log

Problems met while building real languages with Langmeld, one entry each. The log decides
what gets built next.

## Entry template

```md
### YYYY-MM-DD: <short title>

- **Language:** <the language being built>
- **Task:** <what was being done>
- **Problem:** <what got in the way>
- **Workaround:** <what was done instead, or "none">
- **Status:** open | fixed in <version> | will not fix
```

## Entries

### 2026-11-27: a line that ends in `>` continues

- **Language:** the stress-test language (`tests/stress`)
- **Task:** end `type: List<Map<K, V>>` with the end of the line
- **Problem:** a line ending in a binary operator continues on the next line, and `>` is a
  comparison operator, so the closing `>>` of a generic list swallows the line ending
- **Workaround:** end such lines with `;`
- **Status:** open

### 2026-11-27: a choice between lists of strings needs many tokens

- **Language:** the stress-test language (`tests/stress`)
- **Task:** allow `tags: "a" "b"` next to `when: a * 2`, told apart by two tokens
- **Problem:** a string with holes is several tokens, so the second token of a list of
  strings is not enough to tell it from an expression that starts with a string
- **Workaround:** lists hold names, numbers and durations only
- **Status:** open

### 2026-11-27: a list value and an expression value cannot share a rule

- **Language:** the stress-test language (`tests/stress`)
- **Task:** `tags: fast stable beta` and `when: -a + -b` as the values of one kind of line
- **Problem:** after an expression, `-` can continue it or start the next value, so a list
  of expressions is refused (`LM-G010`)
- **Workaround:** a list holds plain words, and the line is either that list or one
  expression, told apart by the second token
- **Status:** will not fix

### 2026-12-05: a program cannot check a file with the others it uses

- **Language:** Mill (`examples/mill`)
- **Task:** showing type problems in `check` and the editor
- **Problem:** `App::check_with` gives one file. The editor server has `project_diagnostics`, but `App` offers no way to give it one
- **Workaround:** the check reads the used files from the disk again for every file, so unsaved changes in other editor tabs are not seen
- **Status:** fixed in 0.9.0

### 2026-12-05: problems of another project show in the wrong file

- **Language:** Mill (`examples/mill`)
- **Task:** reporting from a `Project` made inside `check_with`
- **Problem:** file ids count from zero in each project, so a diagnostic was shown, without any error, in a different file
- **Workaround:** set `Diagnostic::file` to the id of the file given
- **Status:** fixed in 0.9.0

### 2026-12-05: generated code makes Clippy warn

- **Language:** Mill (`examples/mill`)
- **Task:** running Clippy on the example
- **Problem:** three token kinds in a row were written as `37 | 38 | 39`
- **Workaround:** none needed
- **Status:** fixed in 0.9.0

### 2026-12-05: the holes of a text have no accessor

- **Language:** Mill (`examples/mill`)
- **Task:** checking and lowering `"a {b} c"`
- **Problem:** the node of the string has no method for its parts or holes, so code walks its descendants and tokens by hand; a first attempt recursed until the stack overflowed
- **Workaround:** walk the children and tell quotes and braces apart by their text
- **Status:** fixed in 0.9.0

### 2026-12-05: `init --lib` ignores the versions of a workspace

- **Language:** Mill (`examples/mill`)
- **Task:** adding the example to this repository
- **Problem:** it writes `langmeld = { version = … }` even where the workspace lists `langmeld` in `[workspace.dependencies]`
- **Workaround:** edit the manifest
- **Status:** fixed in 0.9.0
