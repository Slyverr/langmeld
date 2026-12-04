#!/usr/bin/env bash
# Starts a new language, writes its web package, builds it, runs its example from Node
# and prints the gzipped size of the module. Run it in the development shell.
set -euo pipefail

root=$(cd "$(dirname "$0")/../.." && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

cargo build --quiet --locked -p langmeld-cli
langmeld="${CARGO_TARGET_DIR:-$root/target}/debug/langmeld"
cd "$work"
"$langmeld" init tiny --langmeld-path "$root/crates/langmeld"
"$langmeld" package web tiny --langmeld-path "$root/crates/langmeld"
CARGO_TARGET_DIR="$root/target/scaffold-web" bash "$work/tiny/web/build.sh"
cd "$work/tiny"
node --input-type=module -e '
  import assert from "node:assert/strict";
  import { readFile } from "node:fs/promises";
  const pkg = process.cwd() + "/web/www/pkg/";
  const { default: init, check, compile } = await import(pkg + "web.js");
  await init({ module_or_path: await readFile(pkg + "web_bg.wasm") });
  const ran = compile(await readFile("examples/hello.tiny", "utf8"));
  assert.equal(ran.error, "");
  assert.notEqual(ran.output, "");
  assert.ok(check("let =").length > 0);
  console.log("the web package of a new language runs its example");
'
bash "$root/tests/web/size.sh" "a new language" web/www/pkg/web_bg.wasm
