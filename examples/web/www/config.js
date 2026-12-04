// What the playground opens with.
export default {
  id: "calc",
  name: "Calc",
  extension: "calc",
  program: `// Errors show as you type. Try Ctrl+Space on an empty line.
fn square(n) {
  n * n
}

let area = square(12);
print(area / 0);
`,
};
