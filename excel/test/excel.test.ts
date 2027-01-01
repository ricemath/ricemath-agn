// Tests of the Excel (Office.js) package. Usage: node excel/test/excel.test.ts <ricemath_agn.wasm>
// The tests read the repository files (header, reference data, config cases); the package itself reads none.
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { ExcelError, SPECS, functions, invoke, register, start } from "../src/index.ts";
import * as agn from "../../wasm/js/index.js";
import { headerForms, missing } from "./coverage.ts";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");
const text = (p: string): string => fs.readFileSync(path.join(root, p), "utf8");
const wasmPath = process.argv[2];
if (!wasmPath) {
  console.error("usage: node excel.test.ts <ricemath_agn.wasm>");
  process.exit(2);
}
await start(fs.readFileSync(wasmPath));

const tests: Array<[string, () => void]> = [];
const test = (name: string, fn: () => void): number => tests.push([name, fn]);
const call = (id: string, ...args: unknown[]): unknown => {
  const fn = functions.get(id);
  assert.ok(fn, `no function ${id}`);
  return fn(...args);
};
const thrown = (fn: () => unknown): ExcelError => {
  let caught: unknown = null;
  try {
    fn();
  } catch (error) {
    caught = error;
  }
  assert.ok(caught instanceof ExcelError, "an ExcelError is expected");
  return caught;
};

const header = text("capi/include/ricemath_agn.h");
const readme = text("excel/README.md");
const ids = new Set(functions.keys());

test("coverage: each function of the header is in excel/ or named in the README with a reason", () => {
  const forms = headerForms(header);
  assert.ok(forms.size > 0, "no function found in the header");
  assert.deepEqual(missing(header, ids, readme), []);
});

test("coverage: a copy of excel/ without one function fails and names the function", () => {
  const without = new Set(ids);
  without.delete("EDDINGTON_RATIO");
  without.delete("EDDINGTON_RATIO_U");
  assert.deepEqual(missing(header, without, readme), ["EDDINGTON_RATIO", "EDDINGTON_RATIO_U"]);
  const noReason = readme.split("\n").filter((l) => !l.includes("_propagate`: ")).join("\n");
  assert.ok(missing(header, ids, noReason).some((n) => n.endsWith("_PROPAGATE")));
  const notYet = readme.replace(/^(- `\w+_propagate`: ).*$/m, "$1not written yet.");
  assert.ok(missing(header, ids, notYet).length > 0);
});

test("the generated files are in the namespace form: functions.json has each function", () => {
  const json = JSON.parse(text("excel/generated/functions.json")) as { functions: Array<{ id: string }> };
  const listed = new Set(json.functions.map((f) => f.id));
  for (const id of ids) assert.ok(listed.has(id), `functions.json lacks ${id}`);
  assert.equal(listed.size, ids.size);
  assert.ok(text("excel/generated/manifest.xml").includes('namespace="RICEMATH.AGN"'));
});

test("reference data: each result agrees with the generator value at 1e-12", () => {
  const byName = new Map(SPECS.map((s) => [s.name, s]));
  let rows = 0;
  for (const file of fs.readdirSync(path.join(root, "tests/data")).filter((f) => f.endsWith(".tsv"))) {
    const lines = text(`tests/data/${file}`).split("\n");
    const head = (lines[0] ?? "").split("\t");
    const col = (...names: string[]): number => head.findIndex((h) => names.includes(h));
    const [cName, cSet, cArgs, cValue] = [col("function"), col("set"), col("args", "arguments"), col("value")];
    if (cName < 0 || cArgs < 0 || cValue < 0) continue;
    for (const line of lines.slice(1)) {
      const f = line.split("\t");
      const spec = byName.get(f[cName] ?? "");
      if (!spec?.plain) continue;
      const hasSet = cSet >= 0 && f[cSet] !== "-";
      if (hasSet !== (spec.params[0]?.kind === "t") || f[cSet] === "custom") continue; // "custom" needs a settings object
      const set = hasSet ? [f[cSet] as string] : [];
      const args = (f[cArgs] ?? "").split(";").map((a) => (a === "" ? NaN : Number(a)));
      const all = [...set, ...args];
      if (all.length !== spec.params.length || args.some((a) => Number.isNaN(a))) continue;
      let got: number;
      try {
        got = call(spec.excel, ...all) as number;
      } catch (error) {
        throw new Error(`${spec.name} ${all.join(";")}: ${String(error)}`);
      }
      if (typeof got !== "number") continue;
      const want = Number(f[cValue]);
      assert.ok(Math.abs(got - want) <= 1e-12 * Math.abs(want), `${spec.name}: ${got} against ${want}`);
      rows += 1;
    }
  }
  assert.ok(rows > 100, `only ${rows} rows replayed`);
});

test("budget and batch forms replay every generated plain API fixture", () => {
  // Given oracle-generated cases, when each new form runs, then values and cell shapes agree.
  const seen = new Set<string>();
  const defaults = new Map(text("spec/settings.tsv").split("\n").map((l) => l.split("\t"))
    .filter((r) => r[1] === "set").map((r) => [r[0], r[2]]));
  const exports = agn as unknown as Record<string, Record<string, number>>;
  const argument = (raw: string): unknown => {
    const value = raw.trim();
    if (value.startsWith("&Settings::DEFAULT.")) {
      const key = value.slice("&Settings::DEFAULT.".length);
      return defaults.get(key);
    }
    if (value.includes("::")) {
      const [type = "", field = ""] = value.split("::");
      const names: Record<string, string> = { BroadLine: "Line", ContinuumBand: "Band" };
      const values = exports[names[type] ?? type] ?? {};
      const found = Object.keys(values).find((k) => k.toLowerCase() === field.replace("Angstrom", "").toLowerCase());
      return found === undefined ? undefined : values[found];
    }
    return Number(value.replaceAll("_", ""));
  };
  for (const line of text("tests/data/plain_api.tsv").trim().split("\n")) {
    const m = /^(\w+)\((.*)\)\tOk\((.*)\)$/.exec(line);
    if (!m) continue;
    const [, base = "", raw = "", expected = ""] = m;
    const args = raw.split(",").map(argument);
    if (args.some((a) => a === undefined || (typeof a === "number" && !Number.isFinite(a)))) continue;
    const classKey = Object.keys(exports.Class ?? {}).find((k) => k.toLowerCase() === expected.toLowerCase());
    const want = classKey ? exports.Class?.[classKey] : Number(expected);
    if (want === undefined || !Number.isFinite(want)) continue;
    for (const spec of SPECS.filter((s) => s.mode && s.name === `${base}_${s.mode}`)) {
      assert.equal(args.length, spec.params.length, spec.name);
      const close = (got: unknown, value: number): void => {
        assert.ok(typeof got === "number" && Math.abs(got - value) <= 1e-12 * Math.max(Math.abs(value), 1), spec.name);
      };
      if (spec.mode === "budget") {
        const sd = spec.params.filter((p) => p.measured).map(() => 0);
        const row = (call(spec.excel, ...args, ...sd) as unknown[][])[0];
        assert.ok(row && row.length === 6);
        close(row[0], want);
        assert.equal(row[1], 0);
        close(row[4], Math.hypot(row[1] as number, row[2] as number, row[3] as number));
        const uncertain = (call(`${base.toUpperCase()}_U`, ...args, ...sd) as unknown[][])[0];
        close(Math.hypot(row[1] as number, row[2] as number), uncertain?.[1] as number);
        const nonzero = spec.params.filter((p) => p.measured).map((p) => Math.abs(args[spec.params.indexOf(p)] as number) / 100);
        const changed = (call(spec.excel, ...args, ...nonzero) as unknown[][])[0];
        const u = (call(`${base.toUpperCase()}_U`, ...args, ...nonzero) as unknown[][])[0];
        assert.ok(changed);
        close(Math.hypot(changed[1] as number, changed[2] as number), u?.[1] as number);
        assert.equal(thrown(() => call(spec.excel, ...args, ...sd.map(() => -1))).code, "#NUM!");
      } else {
        const ranges = args.map((a, i) => spec.params[i]?.kind === "a" ? [[a], [a]] : a);
        const rows = call(spec.excel, ...ranges) as number[][];
        assert.equal(rows.length, 2);
        for (const row of rows) { assert.equal(row.length, 1); close(row[0], want); }
        const empty = args.map((a, i) => spec.params[i]?.kind === "a" ? [] : a);
        assert.deepEqual(call(spec.excel, ...empty), []);
        const first = spec.params.findIndex((p) => p.kind === "a");
        const blank = [...ranges]; blank[first] = [[null], [args[first]]];
        assert.equal(thrown(() => call(spec.excel, ...blank)).code, "#VALUE!");
        if (spec.params.filter((p) => p.kind === "a").length > 1) {
          const short = [...ranges]; short[first] = [];
          assert.equal(thrown(() => call(spec.excel, ...short)).code, "#VALUE!");
        }
      }
      seen.add(spec.name);
    }
  }
  assert.deepEqual([...seen].sort(), SPECS.filter((s) => s.mode).map((s) => s.name).sort());
});

test("an invalid input gives the error kind and the argument name, and the process goes on", () => {
  for (const spec of SPECS.filter((s) => s.plain && s.params.every((p) => p.kind === "d"))) {
    const bad = spec.params.map(() => Number.NaN);
    const e = thrown(() => invoke(spec, false, bad));
    assert.ok(e.code === "#NUM!" || e.code === "#VALUE!");
    assert.ok(e.message.includes(spec.params[0]?.name ?? "?"), `${spec.name}: ${e.message}`);
  }
  const range = thrown(() => call("EDDINGTON_RATIO", -1, 1e8));
  assert.equal(range.code, "#NUM!");
  assert.ok(range.message.includes("OutOfRange") && range.message.includes("luminosity_bol_erg_s"));
  assert.equal(thrown(() => call("EDDINGTON_RATIO", "x", 1e8)).code, "#VALUE!");
  assert.equal(thrown(() => call("EDDINGTON_RATIO", 1e45)).code, "#VALUE!");
  assert.equal(thrown(() => call("EDDINGTON_RATIO_U", 1e45, 1e8, -1, 0)).code, "#NUM!");
  assert.ok(typeof call("EDDINGTON_RATIO", 1e45, 1e8) === "number");
});

test("a function with the ending _U gives value, std_dev and note in one row", () => {
  const plain = call("EDDINGTON_RATIO", 1e45, 1e8) as number;
  const row = (call("EDDINGTON_RATIO_U", 1e45, 1e8, 1e44, 0) as unknown[][])[0];
  assert.ok(row && row.length === 3 && row[0] === plain && row[2] === "");
  assert.ok(Math.abs((row[1] as number) / plain - 0.1) < 1e-12);
  for (const spec of SPECS.filter((s) => s.u)) assert.ok(functions.has(`${spec.excel}_U`));
});

test("settings: the cases of spec/config_cases.tsv", () => {
  let count = 0;
  for (const line of text("spec/config_cases.tsv").split("\n")) {
    if (line === "" || line.startsWith("#")) continue;
    const [id, form, raw = "", expect = "", checks = ""] = line.split("\t");
    const config = raw.replace(/\\n/g, "\n").replace(/\\r/g, "\r").replace(/\\t/g, "\t");
    const fn = form === "yaml" ? "SETTINGS_FROM_YAML" : "SETTINGS_FROM_ENV";
    const words = expect.split(" ");
    if (words[0] === "ok") {
      call(fn, config);
      const rows = call("SETTINGS_DESCRIBE", config) as Array<[string, number, number]>;
      for (const pair of checks.split(";").filter((p) => p !== "")) {
        const [key = "", rest = ""] = pair.split("=");
        const [value = "", sd = ""] = rest.split(" ");
        const row = rows.find((r) => r[0] === key);
        if (row === undefined) continue;
        assert.equal(row[1], Number(value), `${id}: ${key}`);
        assert.equal(row[2], Number(sd), `${id}: ${key} sd`);
      }
    } else {
      const e = thrown(() => call(fn, config));
      assert.ok(e.message.includes(words[1] ?? "?"), `${id}: ${e.message}`);
    }
    count += 1;
  }
  assert.ok(count > 30);
});

test("settings: defaults, set the default, settings argument, YAML and describe", () => {
  const config = "agn:\n  constants.speed_of_light: 3e8\n";
  const base = call("EDDINGTON_RATIO", 1e45, 1e8) as number;
  const changed = call("EDDINGTON_RATIO", 1e45, 1e8, config) as number;
  assert.notEqual(base, changed);
  assert.ok(String(call("SETTINGS_DEFAULT")).startsWith("agn:"));
  assert.ok(String(call("SETTINGS_YAML", config)).includes("3e8") || String(call("SETTINGS_YAML", config)).includes("300000000"));
  call("SETTINGS_SET_DEFAULT", config);
  assert.equal(call("EDDINGTON_RATIO", 1e45, 1e8), changed);
  call("SETTINGS_SET_DEFAULT", "");
  assert.equal(call("EDDINGTON_RATIO", 1e45, 1e8), base);
  const rows = call("SETTINGS_DESCRIBE") as unknown[][];
  assert.ok(rows.length > 10 && rows.every((r) => r.length === 3));
  assert.equal(thrown(() => call("SETTINGS_FROM_YAML", "agn:\n  constants.gravity: 1\n")).code, "#VALUE!");
});

test("settings wrappers preserve cached inputs, exact fingerprints and config case values", () => {
  // Given shared config text, when a cell changes a setting, then other cells retain their settings.
  const initial = call("SETTINGS_DEFAULT") as string;
  const native = agn.Settings.fromYaml(initial);
  try { assert.equal(call("SETTINGS_FINGERPRINT", initial), native.fingerprint().toString()); }
  finally { native.free(); }
  const cases = text("spec/config_cases.tsv").split("\n");
  let replayed = 0;
  for (const line of cases) {
    if (!line || line.startsWith("#")) continue;
    const [, form, raw = "", expect = "", checks = ""] = line.split("\t");
    if (!expect.startsWith("ok")) continue;
    const config = raw.replace(/\\n/g, "\n").replace(/\\r/g, "\r").replace(/\\t/g, "\t");
    const configured = call(form === "yaml" ? "SETTINGS_FROM_YAML" : "SETTINGS_FROM_ENV", config);
    for (const pair of checks.split(";").filter(Boolean)) {
      const [key = "", rest = ""] = pair.split("=");
      const [value = "", sd = "0"] = rest.split(" ");
      if (!Number.isFinite(Number(value))) continue;
      const got = call("SETTINGS_GET", key, configured);
      assert.deepEqual(got, [[Number(value), Number(sd)]]);
      const changed = call("SETTINGS_SET", key, Number(value), Number(sd), initial);
      assert.deepEqual(call("SETTINGS_GET", key, changed), got);
      assert.equal(call("SETTINGS_DEFAULT"), initial);
      replayed += 1;
    }
  }
  assert.ok(replayed > 0);
  const [key, , set] = text("spec/settings.tsv").split("\n").map((l) => l.split("\t")).find((r) => r[1] === "set") ?? [];
  assert.ok(key && set);
  const named = call("SETTINGS_SET_NAMED", key, set, initial);
  assert.equal(call("SETTINGS_FINGERPRINT", named), call("SETTINGS_FINGERPRINT", initial));
  assert.equal(thrown(() => call("SETTINGS_GET", "unknown", initial)).code, "#VALUE!");
  assert.equal(thrown(() => call("SETTINGS_SET", "unknown", 0, 0, initial)).code, "#VALUE!");
  assert.equal(thrown(() => call("SETTINGS_SET_NAMED", key, "unknown", initial)).code, "#VALUE!");
  assert.equal(thrown(() => call("SETTINGS_SET", key, "text", 0, initial)).code, "#VALUE!");
  for (const spec of SPECS.filter((s) => s.mode)) {
    const copy = new Set(ids); copy.delete(spec.excel);
    assert.ok(missing(header, copy, readme).includes(spec.excel));
  }
});

test("register gives each function to the host, and an error becomes a host error", () => {
  const seen = new Map<string, (...a: unknown[]) => unknown>();
  class HostError {
    readonly code: string;
    readonly message: string;
    constructor(code: string, message: string) {
      this.code = code;
      this.message = message;
    }
  }
  register({ associate: (id, fn) => void seen.set(id, fn), Error: HostError });
  assert.equal(seen.size, functions.size);
  const wrapped = seen.get("EDDINGTON_RATIO");
  assert.ok(wrapped);
  let caught: unknown = null;
  try {
    wrapped(-1, 1e8);
  } catch (error) {
    caught = error;
  }
  assert.ok(caught instanceof HostError && caught.code === "invalidNumber");
});

let failed = 0;
for (const [name, fn] of tests) {
  try {
    fn();
    console.log(`ok   ${name}`);
  } catch (error) {
    failed += 1;
    console.log(`FAIL ${name}\n${error instanceof Error ? error.stack : String(error)}`);
  }
}
if (failed > 0) process.exit(1);
console.log(`${tests.length} tests passed`);
