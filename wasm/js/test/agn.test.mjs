// Tests of @ricemath/agn. Usage: node wasm/js/test/agn.test.mjs <ricemath_agn.wasm>
// The tests read the repository files (header, spec, reference data) to compare; the package itself reads none.
// @ts-check
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import * as agn from "../index.js";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../..");
const text = (/** @type {string} */ p) => fs.readFileSync(path.join(root, p), "utf8");
const wasmPath = process.argv[2];
if (!wasmPath) {
  console.error("usage: node agn.test.mjs <ricemath_agn.wasm>");
  process.exit(2);
}
await agn.init(fs.readFileSync(wasmPath));

/** @type {Array<[string, () => void]>} */
const tests = [];
const test = (/** @type {string} */ name, /** @type {() => void} */ fn) => tests.push([name, fn]);
const camel = (/** @type {string} */ n) => n.replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase());
/** @type {Record<string, any>} */
const A = agn;

test("the JavaScript names are the public Rust functions", () => {
  // Rust: the functions of spec/functions/*.yaml (each has a file) and the calls of the C header.
  const specNames = fs.readdirSync(path.join(root, "spec/functions"))
    .filter((f) => f.endsWith(".yaml")).map((f) => f.slice(0, -5));
  const header = text("capi/include/ricemath_agn.h");
  const bases = new Set();
  for (const m of header.matchAll(/int32_t rm_agn_(\w+)\(/g)) {
    const n = /** @type {string} */ (m[1]);
    if (n.startsWith("settings_") || n.startsWith("wasm_") || n.endsWith("_propagate")) continue;
    bases.add(n.replace(/_(with|u|budget|batch)$/, ""));
  }
  for (const n of specNames) {
    const base = n.replace(/_batch$/, "");
    const want = camel(base) + (n.endsWith("_batch") ? "Batch" : "");
    assert.equal(typeof A[want], "function", `no JavaScript function for ${n}`);
  }
  for (const b of bases) assert.equal(typeof A[camel(b)], "function", `no JavaScript function for ${b}`);
  const fixed = new Set(["init", "memoryBlocks", "AgnError", "Settings", "CALLS"]);
  const enums = new Set(["GasLine", "Line", "Width", "Band", "Class", "Doublet", "Warning"]);
  for (const [k, v] of Object.entries(A)) {
    if (fixed.has(k) || enums.has(k)) continue;
    const base = k.replace(/(Budget|Batch)$/, "");
    assert.ok(typeof v === "function" && [...bases].some((b) => camel(b) === base), `unknown export ${k}`);
  }
});

test("reference rows: the JavaScript value is the value of the generator", () => {
  let rows = 0;
  for (const file of ["bolometric", "virial", "xray_radio"]) {
    for (const line of text(`tests/data/${file}.tsv`).split("\n").slice(1)) {
      const f = line.split("\t");
      if (f.length < 4 || f[1] !== "-") continue;
      const got = A[camel(/** @type {string} */ (f[0]))](...(/** @type {string} */ (f[2])).split(";").map(Number));
      const want = Number(f[3]);
      assert.ok(Math.abs(got - want) <= 1e-12 * Math.abs(want), `${f[0]}: ${got} against ${want}`);
      rows += 1;
    }
  }
  assert.ok(rows > 0);
});

test("object arguments and plain arguments give the same result", () => {
  const a = agn.eddingtonRatio(1e45, 1e8);
  const b = agn.eddingtonRatio({ luminosity_bol_erg_s: 1e45, mass_msun: 1e8 });
  const c = A.eddingtonRatio({ luminosityBolErgS: 1e45, massMsun: 1e8 });
  assert.equal(a, b);
  assert.equal(a, c);
  assert.equal(typeof a, "number");
});

test("an argument {value, stdDev} gives an uncertain result", () => {
  const plain = agn.eddingtonRatio(1e45, 1e8);
  const u = agn.eddingtonRatio({ luminosity_bol_erg_s: { value: 1e45, stdDev: 1e44 }, mass_msun: 1e8 });
  assert.equal(u.value, plain);
  assert.ok(Math.abs(u.stdDev / u.value - 0.1) < 1e-12);
  assert.equal(u.warning, null);
  const exact = agn.eddingtonRatio({ luminosity_bol_erg_s: 1e45, mass_msun: { value: 1e8 } });
  // Only the uncertainty of the default constants is left.
  assert.ok(exact.stdDev < 1e-8 * exact.value);
});

test("a budget has the three sources and the total", () => {
  const b = agn.hbetaLogRadiusLightDaysBudget({ luminosity_5100_erg_s: { value: 1e44, stdDev: 1e43 } });
  assert.ok(b.fromInputs > 0 && b.total >= b.fromInputs);
  assert.ok(Math.abs(b.total - Math.hypot(b.fromInputs, b.fromSettings, b.scatter)) < 1e-12);
});

test("an error has kind, argument name and reason, and memory comes back", () => {
  const before = agn.memoryBlocks();
  assert.throws(() => agn.eddingtonRatio(-1, 1e8), (/** @type {any} */ e) => {
    assert.ok(e instanceof agn.AgnError && e instanceof Error);
    assert.equal(e.kind, "OutOfRange");
    assert.equal(e.argument, "luminosity_bol_erg_s");
    assert.equal(typeof e.status, "number");
    return true;
  });
  assert.throws(() => agn.eddingtonRatio({ luminosity_bol_erg_s: { value: 1, stdDev: -1 }, mass_msun: 1 }),
    (/** @type {any} */ e) => e.kind === "BadStdDev");
  assert.throws(() => A.eddingtonRatio({ mass_msun: 1 }), (/** @type {any} */ e) => e.kind === "MissingArgument");
  assert.equal(agn.memoryBlocks(), before);
  agn.eddingtonRatio(1e45, 1e8);
  assert.equal(agn.memoryBlocks(), before);
});

test("Settings: get, set, setNamed, yaml, fingerprint", () => {
  const s = new agn.Settings();
  const base = s.fingerprint();
  assert.equal(s.get("constants.speed_of_light").value, 299792458);
  s.set("constants.speed_of_light", 3e8, 1);
  assert.deepEqual(s.get("constants.speed_of_light"), { value: 3e8, stdDev: 1 });
  assert.notEqual(s.fingerprint(), base);
  assert.ok(s.yaml().startsWith("agn:"));
  const again = agn.Settings.fromYaml(s.yaml());
  assert.equal(again.fingerprint(), s.fingerprint());
  assert.ok(agn.eddingtonRatio({ luminosity_bol_erg_s: 1e45, mass_msun: 1e8, settings: s }) > 0);
  s.setNamed("constants", "codata2022_iau2015");
  assert.equal(s.get("constants.speed_of_light").value, 299792458);
  assert.throws(() => s.get("no.such.key"), (/** @type {any} */ e) => e.kind === "UnknownKey");
  s.free();
  again.free();
  assert.throws(() => s.fingerprint(), (/** @type {any} */ e) => e.kind === "Freed");
});

test("Settings: config text of YAML and of environment lines", () => {
  const y = agn.Settings.fromYaml("agn:\n  constants.speed_of_light: 3e8\n");
  const e = agn.Settings.fromEnvText("PATH=/usr/bin\nRICEMATH_AGN_CONSTANTS__SPEED_OF_LIGHT=3e8\n");
  assert.equal(y.get("constants.speed_of_light").value, 3e8);
  assert.equal(e.fingerprint(), y.fingerprint());
  assert.throws(() => agn.Settings.fromYaml("agn:\n  nokey: 1\n"), (/** @type {any} */ x) =>
    x.kind === "UnknownKey" && x.line === 2);
  y.free();
  e.free();
});

test("an enum constant, a batch call and an array call", () => {
  assert.equal(agn.Line.halpha, 0);
  assert.equal(agn.niiClass(-0.3, 0.8), agn.niiClassBatch([-0.3], [0.8])[0]);
  const v = agn.eddingtonRatioBatch({ luminosity_bol_erg_s: [1e45, 2e45], mass_msun: [1e8, 1e8] });
  assert.ok(v instanceof Float64Array && v.length === 2);
  assert.equal(v[0], agn.eddingtonRatio(1e45, 1e8));
  assert.throws(() => agn.eddingtonRatioBatch([1e45, -1], [1e8, 1e8]), (/** @type {any} */ e) =>
    e.kind === "OutOfRange" && e.index === 1);
  assert.throws(() => agn.eddingtonRatioBatch([1], [1, 2]), (/** @type {any} */ e) => e.kind === "BadArgument");
  const p = agn.profileVelocities({ velocity_km_s: [-300, -100, 0, 100, 300], flux: [0, 1, 2, 1, 0] });
  assert.ok(Math.abs(p.v50KmS) < 1e-9);
  assert.equal(agn.memoryBlocks(), 0);
});

let failed = 0;
for (const [name, fn] of tests) {
  try {
    fn();
    console.log(`ok   ${name}`);
  } catch (e) {
    failed += 1;
    console.log(`FAIL ${name}\n${e instanceof Error ? e.stack : e}`);
  }
}
console.log(`${tests.length - failed} of ${tests.length} tests passed`);
process.exit(failed === 0 ? 0 : 1);
