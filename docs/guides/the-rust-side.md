# The Rust side of a language

What Rust sees of a grammar, where your code goes, and every place Langmeld calls it.
[Make a program](make-a-program.md) shows the same parts in use.

## From grammar to your code

1. `language/main.langmeld` says what can be written.
2. `build.rs` checks it and writes a Rust type for each node into the build folder.
3. `langmeld::include_syntax!()` includes those types as the `syntax` module.
4. Your code matches on the types and gives them meaning.

For this rule:

```text
rule Let = "let" name:Name "=" value:Expr ";"
```

the build writes a type with a method for each label, and nothing for the literals:

```rust,ignore
let binding: syntax::Let;
binding.name();   // Option<syntax::Name>
binding.value();  // Option<syntax::Expr>
binding.range();  // where it is, from `langmeld::ast::AstNode`
```

| In the grammar | In Rust |
|----------------|---------|
| `rule Let = …` | `struct Let` |
| `rule Statement = Let \| Print` | `enum Statement` |
| `expr Expr { atom Number … }` | `enum Expr`, and a struct for each of its lines |
| `name:Name` | `fn name() -> Option<Name>` |
| `items:Item*` | `fn items()`, an iterator of `Item` |

The [generated code reference](../reference/generated-code.md) has every rule. The types
are not files in your project: your editor shows them through rust-analyzer, and
`cargo doc --open` lists them. The grammar gives the *shape* of programs only. What a
name or a number means, and which types go together, is your code.

## Where code goes

`langmeld init` writes this `src` folder:

| File | Holds |
|------|-------|
| `lib.rs` | The modules, and `syntax` |
| `checks.rs` | Problems found without running a program |
| `interp/mod.rs` | What running needs: state, problems, `run` |
| `interp/statements.rs` | What each statement does |
| `interp/expressions.rs` | What each expression gives |
| `cli.rs` | The program's commands |
| `main.rs` | Starts the program |

Only `syntax` is required; rename and split the rest as the language grows. A compiler
would have a `lower` or `emit` folder where this has `interp`.

## Adding to the language

To add `assert 1 + 1;`:

1. In the grammar, add `rule Assert = "assert" value:Expr ";"` and add `Assert` to
   `rule Statement`. `langmeld generate rule Assert` writes a first version of the rule.
2. `cargo build` now fails: the `match` in `interp/statements.rs` has no arm for
   `Statement::Assert`.
3. Write the arm, using `assert.value()`.
4. Add a case to `corpus/` and run the `test` command with `--update`.

`langmeld generate handler Assert` adds an empty function for a node to `src/handlers.rs`,
if you would rather start there. `langmeld check --exhaustive` lists the nodes that your
code never names.

## Text with holes

The node of a string with holes has no typed methods of its own.
`syntax::language().string_parts(node)` gives its parts in order: `StringPart::Text` with
the token as written, escapes included, and `StringPart::Hole` with the node of the
expression or rule, which its `cast` turns into the typed one.

## Where Langmeld calls your code

There is no trait for a whole language, and none for stages such as type checking or
code generation: those are ordinary functions over the `syntax` types, which you call
yourself. Langmeld calls your code only where its own commands and editor server need it.

### On `langmeld::cli::App`

| Method | Give it | Called by |
|--------|---------|-----------|
| `check_with` | A function from a parsed file to diagnostics | `check` and `lsp`, for files without syntax problems |
| `check_project_with` | A function from the project, what its names mean and a file to diagnostics, for checks that need other files, such as types | `check` and `lsp`, for files without syntax problems |
| `resolver` | A [`Resolver`](names-and-projects.md): names the language predefines, and names built in code | `check` and `lsp` |
| `stage` | A name, and a function from a parsed file to text | `test --stage NAME` |
| `command` | A `clap` command and a function of its matches | The user |
| `command_with_args` | A `clap` command and a function of a type that derives `clap::Args` | The user |
| `explanation` | A code and what it means | `explain CODE` |
| `project_file` | The name of the file in which your language's users configure a project | `check` and `lsp` |

### Traits

| Trait | Implement it to |
|-------|-----------------|
| `Visitor` (generated) | Handle every node, with the compiler holding you to all of them |
| `Resolver` | Say how names bind beyond what the grammar's `bind` block says |
| `LanguageHooks` | Add diagnostics when you start the editor server yourself, without `App` |
| `FileProvider` | Say where imported files are read from: memory, an archive, the network |
| `Transport` | Carry the editor server's messages over something other than standard input and output |

### In the grammar

`extern token` and `extern rule` declare text that a regular expression or a rule cannot
describe, and Rust code that you give when the language is loaded reads it. See
[`extern`](../reference/langmeld-format.md#extern).

## Helpers for meaning

With the `kit` feature, `langmeld::kit::interp` has `Env` (names in nested scopes),
`Value` and `Budget` (a limit on steps and depth). They are optional; nothing else uses
them.
