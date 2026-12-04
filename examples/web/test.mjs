// Drives the server built for the browser, from Node, without a browser.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readdir, readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";

import init, { check, compile, LanguageServer } from "./www/pkg/web.js";

await init({ module_or_path: await readFile(new URL("./www/pkg/web_bg.wasm", import.meta.url)) });
const server = new LanguageServer();
const send = (message) =>
  server.handle(JSON.stringify({ jsonrpc: "2.0", ...message })).map((reply) => JSON.parse(reply));
const uri = "file:///main.calc";

const [started] = send({ id: 1, method: "initialize", params: { capabilities: {} } });
assert.equal(started.result.capabilities.positionEncoding, "utf-16");

const [published] = send({
  method: "textDocument/didOpen",
  params: {
    textDocument: { uri, languageId: "calc", version: 1, text: 'fn f() {\r\n  "😀" 1 / 0;\r\n}\r\n' },
  },
});
const [problem] = published.params.diagnostics;
assert.equal(problem.code, "LM-P001");
assert.deepEqual(problem.range.start, { line: 1, character: 7 });

send({
  method: "textDocument/didChange",
  params: { textDocument: { uri, version: 2 }, contentChanges: [{ text: "fn f() {\n  1 / 0;\n}\nle" }] },
});
const [symbols] = send({ id: 2, method: "textDocument/documentSymbol", params: { textDocument: { uri } } });
assert.deepEqual(symbols.result.map((s) => s.name), ["f"]);
const [folds] = send({ id: 3, method: "textDocument/foldingRange", params: { textDocument: { uri } } });
assert.deepEqual(folds.result.map((f) => [f.startLine, f.endLine]), [[0, 1]]);
const [completion] = send({
  id: 4,
  method: "textDocument/completion",
  params: { textDocument: { uri }, position: { line: 3, character: 2 } },
});
assert.ok(completion.result.some((item) => item.label === "let"), JSON.stringify(completion));
// A runtime error points at its source, counted as the page counts text.
const program = 'print("😀");\nprint(1 + nope);\n';
const ran = compile(program);
assert.equal(ran.output, "😀\n");
assert.equal(program.slice(ran.start, ran.end), "nope", ran.error);

const [found] = check("let = 1;");
assert.equal(found.code, "LM-P001");

// The WebAssembly build answers as a native build does, for every case of Calc's corpus
// and for programs that count text or stop in different ways.
const corpus = new URL("../calc/corpus/", import.meta.url);
const programs = [
  program,
  'print("😀é");\r\nlet = 1;\r\n',
  "print(1 / 0);",
  "fn f(n) { f(n + 1) }\nprint(f(0));",
  "print(" + "(".repeat(2000) + "1" + ")".repeat(2000) + ");",
];
for (const name of await readdir(corpus)) {
  const text = await readFile(new URL(name, corpus), "utf8");
  for (const found of text.matchAll(/^=== .*\n([\s\S]*?)^---$/gm)) programs.push(found[1]);
}
const native = JSON.parse(
  execFileSync("cargo", ["run", "--quiet", "--locked", "-p", "calc-web", "--example", "native"], {
    cwd: fileURLToPath(new URL("../..", import.meta.url)),
    input: JSON.stringify(programs),
    maxBuffer: 64 * 1024 * 1024,
  }),
);
programs.forEach((text, index) => {
  const problems = check(text).map(({ code, message, warning, start, end }) => ({
    code, message, warning, start, end,
  }));
  const { output, error, start, end } = compile(text);
  assert.deepEqual({ problems, output, error, start, end }, native[index], JSON.stringify(text));
});

console.log(`the browser server answers as expected, and ${programs.length} programs as natively`);
