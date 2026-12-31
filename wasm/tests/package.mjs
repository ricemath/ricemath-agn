// Test of the npm package @ricemath/agn as a user gets it: `npm pack`, install the archive in a temporary
// folder, import the package there, call init() with no argument, compare one result with the Rust bits.
// Usage: RICEMATH_AGN_RESULTS=<rust_bits.tsv> node --test wasm/tests/package.mjs
// Needs wasm/js/ricemath_agn.wasm (wasm/build-npm.sh). The rust_bits.tsv file is the one that
// `RM_AGN_BITS_OUT=<file> cargo test -p ricemath-agn-wasm` writes.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");
const pkgDir = path.join(root, "wasm/js");
const resultsPath = process.env.RICEMATH_AGN_RESULTS;
const camel = (n) => n.replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase());

const tmp = fs.mkdtempSync(path.join(os.tmpdir(), "agn-npm-"));
test.after(() => fs.rmSync(tmp, { recursive: true, force: true }));
const run = (cmd, args, cwd) => execFileSync(cmd, args, { cwd, encoding: "utf8", stdio: ["ignore", "pipe", "inherit"] });

const manifest = JSON.parse(fs.readFileSync(path.join(pkgDir, "package.json"), "utf8"));
let archive = null;
function pack() {
  if (archive === null) {
    assert.ok(fs.existsSync(path.join(pkgDir, "ricemath_agn.wasm")), "run wasm/build-npm.sh first");
    const dest = path.join(tmp, "pack");
    fs.mkdirSync(dest);
    run("npm", ["pack", "--pack-destination", dest, "--ignore-scripts", "--silent"], pkgDir);
    archive = path.join(dest, fs.readdirSync(dest)[0]);
  }
  return archive;
}

test("the manifest is publishable", () => {
  assert.equal(manifest.name, "@ricemath/agn");
  assert.notEqual(manifest.private, true);
  assert.deepEqual(manifest.publishConfig, { access: "public" });
  assert.equal(manifest.repository.directory, "wasm/js");
  assert.equal(manifest.repository.url, "git+https://github.com/ricemath/ricemath-agn.git");
  assert.equal(manifest.engines.node, ">=22");
  assert.ok(manifest.files.includes("ricemath_agn.wasm"));
  const cargo = fs.readFileSync(path.join(root, "Cargo.toml"), "utf8");
  const version = /^version = "([^"]+)"/m.exec(cargo.slice(cargo.indexOf("[package]")))?.[1];
  assert.equal(manifest.version, version, "the version is the version of Cargo.toml");
});

test("the archive holds the wasm file and no file outside the list", () => {
  const names = run("tar", ["-tzf", pack()], tmp).split("\n").filter(Boolean).map((n) => n.replace(/^package\//, ""));
  assert.ok(names.includes("ricemath_agn.wasm"), "the archive has the wasm file");
  const allowed = new Set([...manifest.files, "package.json"]);
  const extra = names.filter((n) => !allowed.has(n));
  assert.deepEqual(extra, [], "files outside the list of package.json");
  for (const file of manifest.files) assert.ok(names.includes(file), `the archive lacks ${file}`);
});

test("the installed archive works with init() and no argument, outside the repository", () => {
  assert.ok(resultsPath, "set RICEMATH_AGN_RESULTS to the Rust bits file");
  const rust = new Map();
  for (const line of fs.readFileSync(resultsPath, "utf8").split("\n").filter(Boolean)) {
    const f = line.split("\t");
    rust.set(f[0], f.slice(1));
  }
  // The first plain row of the reference file that the Rust test recorded.
  const rows = fs.readFileSync(path.join(root, "tests/data/bolometric.tsv"), "utf8").split("\n");
  let pick = null;
  for (let n = 1; n < rows.length && pick === null; n++) {
    const f = rows[n].split("\t");
    const want = rust.get(`bolometric:${n + 1}`);
    if (f.length >= 3 && f[1] === "-" && want && want[0] === f[0]) {
      pick = { name: camel(f[0]), args: f[2].split(";").map(Number), bits: want[1] };
    }
  }
  assert.ok(pick, "a recorded row");

  const app = path.join(tmp, "app");
  fs.mkdirSync(app);
  fs.writeFileSync(path.join(app, "package.json"), JSON.stringify({ name: "app", private: true, type: "module" }));
  run("npm", ["install", "--offline", "--no-audit", "--no-fund", "--ignore-scripts", pack()], app);
  fs.writeFileSync(path.join(app, "check.mjs"), `
import { init } from "@ricemath/agn";
import * as agn from "@ricemath/agn";
await init();
const value = agn[${JSON.stringify(pick.name)}](...${JSON.stringify(pick.args)});
const bits = new BigUint64Array(new Float64Array([value]).buffer)[0];
console.log(bits.toString(16).padStart(16, "0"));
`);
  const got = run(process.execPath, ["check.mjs"], app).trim();
  assert.equal(got, pick.bits, `${pick.name} bits`);
  assert.ok(!app.startsWith(root), "the folder is outside the repository");
});
