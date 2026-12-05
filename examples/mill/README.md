# Mill

A statically typed language with records, functions, files that use each other and text
with holes. It is the example that shows what a language of some size looks like on
Langmeld.

```sh
cargo run -p mill -- run examples/mill/examples/main.mill
cargo run -p mill -- check examples/mill/examples     # mistakes.mill has mistakes on purpose
```

A program:

```text
use 'shapes.mill'

let room = new Rect(corner: new Point(x: 0, y: 0), width: 4, height: 3)
print("area: {area(room)}")
```

## How it is built

| Step | Where |
|------|-------|
| What can be written, and how names bind | `language/main.langmeld` |
| Reading the files a program uses | `src/load.rs` |
| Types | `src/types.rs`, `src/check/` |
| Lowering to instructions that know where they were written | `src/ir.rs`, `src/ir/lower.rs` |
| Running | `src/vm.rs` |
| Commands, and the stages `test` checks | `src/cli.rs` |

Not covered: units, computed names, global names, and fields in go-to-definition. What got
in the way while building it is in the [dogfood log](../../docs/dogfood-log.md).
