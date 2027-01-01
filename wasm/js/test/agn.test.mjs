// Tests of @ricemath/agn. Usage: node wasm/js/test/agn.test.mjs <ricemath_agn.wasm>
// The tests read the repository files (header, spec, reference data) to compare; the package itself reads none.
// @ts-check
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import * as agn from "../index.js";
import { bindingNames, numberForm } from "./header_names.mjs";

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
  const bases = bindingNames(header);
  const specs = new Set(specNames);
  for (const n of specNames) {
    if (numberForm(n, specs)) continue;
    const base = n.replace(/_batch$/, "");
    const want = camel(base) + (n.endsWith("_batch") ? "Batch" : "");
    assert.equal(typeof A[want], "function", `no JavaScript function for ${n}`);
  }
  for (const b of bases) assert.equal(typeof A[camel(b)], "function", `no JavaScript function for ${b}`);
  const fixed = new Set(["init", "memoryBlocks", "AgnError", "Settings", "CALLS"]);
  const enums = new Set(["GasLine", "Line", "Width", "Band", "Class", "Doublet", "Warning"]);
  for (const [k, v] of Object.entries(A)) {
    if (fixed.has(k) || enums.has(k)) continue;
    const names = [k, k.replace(/(Budget|Batch|F32|Ratio)$/, "")];
    assert.ok(typeof v === "function" && [...bases].some((b) => names.includes(camel(b))), `unknown export ${k}`);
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

// --- Number forms: f32 and ratio (docs/number-forms.tsv is the list) ---
const rows = text("docs/number-forms.tsv").trim().split("\n").map((l) => l.split("\t"));
const head = /** @type {string[]} */ (rows.shift());
const col = (/** @type {string} */ n) => head.indexOf(n);
const listed = rows.filter((r) => !/_with$/.test(r[col("function")] ?? ""));
const readme = text("wasm/js/README.md");
const KEYS = ["heckman04_oiii", "netzer19_5100", "vp06_hbeta_fwhm_l5100", "kh13_msigma", "bentz13_rl_all",
  "k01_maxsb_nii", "cavagnolo10_14"];

/** The exact ratio of a decimal literal such as `1.0e12` or `30.5`. */
function exact(/** @type {string} */ lit) {
  const m = /^(-?)(\d[\d_]*)(?:\.(\d+))?(?:[eE]([+-]?\d+))?$/.exec(lit);
  if (!m) throw new Error(`not a number: ${lit}`);
  const frac = m[3] ?? "";
  let num = BigInt((m[2] ?? "").replaceAll("_", "") + frac) * (m[1] ? -1n : 1n);
  let den = 10n ** BigInt(frac.length);
  const e = Number(m[4] ?? 0);
  if (e >= 0) num *= 10n ** BigInt(e); else den *= 10n ** BigInt(-e);
  return { num, den };
}

const LIT = String.raw`-?\d[\d_]*(?:\.\d+)?(?:[eE][+-]?\d+)?`;
const TOKEN = new RegExp(`^${LIT}(?: / ${LIT})?$`);
const isReal = (/** @type {any} */ x) => typeof x === "string" && TOKEN.test(x);
const toNum = (/** @type {string} */ x) => {
  const [a, b] = x.split(" / ");
  return Number(/** @type {string} */ (a).replaceAll("_", "")) / (b === undefined ? 1 : Number(b.replaceAll("_", "")));
};
const toExact = (/** @type {string} */ x) => {
  const [a, b] = x.split(" / ");
  const n = exact(/** @type {string} */ (a));
  const d = b === undefined ? { num: 1n, den: 1n } : exact(b);
  return { num: n.num * d.den, den: n.den * d.num };
};

/** The arguments of the example: codes are 0, keys are found by trying, real numbers are literals. */
function example(/** @type {string} */ fn, /** @type {string} */ form, /** @type {string} */ sample) {
  const lits = sample.split(",").map((t) => t.trim()).filter((t) => TOKEN.test(t));
  const params = /** @type {any} */ (agn.CALLS)[fn][form].p.filter((/** @type {string[]} */ q) => q[1] !== "s");
  const reals = params.filter((/** @type {string[]} */ q) => q[1] === "f" || q[1] === "r" || q[1] === "d").length;
  const mine = lits.slice(lits.length - reals);
  let at = 0;
  const args = /** @type {any[][]} */ ([]);
  for (const [, kind] of params) {
    if (kind === "i") args.push([0]);
    else if (kind === "t") args.push(KEYS);
    else args.push([/** @type {string} */ (mine[at++])]);
  }
  return args;
}

/** Calls `f` with each choice of the lists of candidates (the first that does not throw). */
function firstWorking(/** @type {any[][]} */ args, /** @type {(a: any[]) => any} */ make, /** @type {(a: any[]) => any} */ f) {
  const keyAt = args.findIndex((a) => a.length > 1);
  const tries = keyAt < 0 ? [args.map((a) => a[0])] : KEYS.map((k) => args.map((a, i) => (i === keyAt ? k : a[0])));
  let last;
  for (const t of tries) {
    try {
      const plain = f(make(t));
      return { args: t, plain };
    } catch (e) {
      last = e;
    }
  }
  throw last;
}

test("number forms: each form of the list has a call, or the page says why not", () => {
  let checked = 0;
  for (const r of listed) {
    const fn = /** @type {string} */ (r[col("function")]);
    for (const [form, ending] of [["f32", "F32"], ["ratio", "Ratio"]]) {
      const has = typeof A[camel(fn) + ending] === "function";
      if (r[col(/** @type {string} */ (form))] === "-") {
        assert.ok(!has, `${camel(fn) + ending} is not in the list`);
      } else if (!has) {
        assert.ok(readme.includes("`" + camel(fn) + ending + "`"), `${fn}: no ${ending} form and no reason on the page`);
      } else checked += 1;
    }
  }
  assert.ok(checked > 100, `only ${checked} forms`);
});

test("number forms: one call of each f32 and ratio form with the example of the list", () => {
  let calls = 0;
  for (const r of rows) {
    const fn = /** @type {string} */ (r[col("function")]);
    if (/_with$/.test(fn) || r[col("example")] === "") continue;
    const sample = /** @type {string} */ (r[col("example")]);
    for (const [form, ending] of [["f32", "F32"], ["ratio", "Ratio"]]) {
      if (r[col(/** @type {string} */ (form))] === "-" || typeof A[camel(fn) + ending] !== "function") continue;
      const lists = example(fn, /** @type {string} */ (form), sample);
      if (form === "f32") {
        const { args, plain } = firstWorking(lists, (t) => t, (t) => A[camel(fn)](...t.map((x, i) =>
          (lists[i] ?? []).length > 1 || !isReal(x) ? x : Math.fround(toNum(x)))));
        const got = A[camel(fn) + ending](...args.map((x) => (isReal(x) ? Math.fround(toNum(x)) : x)));
        const kind = /** @type {any} */ (agn.CALLS)[fn].f32.o;
        assert.equal(got, kind === "f" ? Math.fround(plain) : plain, fn);
      } else {
        const { args, plain } = firstWorking(lists, (t) => t, (t) => A[camel(fn)](...t.map((x) =>
          (isReal(x) ? toNum(x) : x))));
        const got = A[camel(fn) + ending](...args.map((x) => (isReal(x) ? toExact(x) : x)));
        if (typeof got === "object") assert.ok(Math.abs(Number(got.num) / Number(got.den) - plain) <= 1e-12 * Math.abs(plain), fn);
        else assert.equal(got, plain, fn);
      }
      calls += 1;
    }
  }
  assert.ok(calls > 100, `only ${calls} calls`);
  assert.equal(agn.memoryBlocks(), 0);
});

test("number forms: integers, a denominator of 0 and a value above the range of f32", () => {
  const f = agn.eddingtonAccretionRateMsunYrRatio;
  const plain = agn.eddingtonAccretionRateMsunYr(1e8);
  assert.equal(f(100000000n), plain);
  assert.equal(f({ num: 200000000n, den: 2n }), plain);
  assert.equal(A.eddingtonAccretionRateMsunYrRatio({ mass_msun: { num: 1n, den: 1n } }) > 0, true);
  // 2^53 + 1 is not a number of JavaScript: it must come as a bigint, a number is refused.
  assert.throws(() => f(/** @type {any} */ (2 ** 53 + 1)), (/** @type {any} */ e) => e.kind === "BadArgument");
  // The rounded ratio form refuses an integer that a double cannot hold exactly.
  assert.throws(() => f(2n ** 53n + 1n), (/** @type {any} */ e) => e instanceof agn.AgnError && e.kind === "OutOfRange");
  assert.equal(f(2n ** 53n), agn.eddingtonAccretionRateMsunYr(2 ** 53));
  assert.throws(() => f(2n ** 63n), (/** @type {any} */ e) => e.kind === "OutOfRange");
  assert.throws(() => f({ num: 1n, den: -(2n ** 63n) - 1n }), (/** @type {any} */ e) => e.kind === "OutOfRange");
  assert.throws(() => f({ num: 1n, den: 0n }), (/** @type {any} */ e) => e instanceof agn.AgnError);
  assert.throws(() => f({ num: 1, den: 1 }), (/** @type {any} */ e) => e.kind === "BadArgument");
  // A value above the range of f32 is an error or infinity at the f32 edge; it never changes to a finite number.
  const big = agn.eddingtonAccretionRateMsunYrF32(1e30);
  assert.equal(big, Math.fround(agn.eddingtonAccretionRateMsunYr(Math.fround(1e30))));
  let over;
  try { over = agn.eddingtonAccretionRateMsunYrF32(1e300); } catch (e) { over = e; }
  assert.ok(over instanceof agn.AgnError || over === Infinity || !Number.isFinite(over));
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
