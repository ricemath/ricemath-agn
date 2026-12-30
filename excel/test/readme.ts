// Runs the example of excel/README.md and compares its output with the text block that follows it.
// Usage: node excel/test/readme.ts <ricemath_agn.wasm>
// The program is the first `js` block after the mark `<!-- user-page -->` that starts with an import line;
// the module name and the place of the wasm file are replaced with the paths of this checkout.
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const wasm = process.argv[2];
if (!wasm) {
  console.error("usage: node readme.ts <ricemath_agn.wasm>");
  process.exit(2);
}
const dir = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const readme = fs.readFileSync(path.join(dir, "README.md"), "utf8");
if (!readme.startsWith("<!-- user-page -->")) {
  console.error("readme: the mark <!-- user-page --> is missing");
  process.exit(1);
}
const blocks = [...readme.matchAll(/```(js|text)\n([\s\S]*?)```/g)];
const at = blocks.findIndex((b) => b[1] === "js" && /^import /m.test(b[2] ?? ""));
const code = blocks[at]?.[2];
const next = blocks[at + 1];
if (code === undefined || !next || next[1] !== "text") {
  console.error("readme: the example needs a js block and then a text block with its output");
  process.exit(1);
}
const expected = (next[2] ?? "").trimEnd();
const program = code
  .replace('"@ricemath/agn-excel"', JSON.stringify(pathToFileURL(path.join(dir, "src/index.ts")).href))
  .replace('"ricemath_agn.wasm"', JSON.stringify(path.resolve(wasm)));

const lines: string[] = [];
const log = console.log;
console.log = (...a: unknown[]) => {
  lines.push(a.map((x) => (typeof x === "string" ? x : JSON.stringify(x))).join(" "));
};
try {
  await import(`data:text/javascript;base64,${Buffer.from(program).toString("base64")}`);
} finally {
  console.log = log;
}
const got = lines.join("\n");
if (got !== expected) {
  console.error(`readme: the output differs\n--- got\n${got}\n--- expected\n${expected}`);
  process.exit(1);
}
console.log(`readme example ok: ${lines.length} lines`);
