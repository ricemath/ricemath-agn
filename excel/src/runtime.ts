// The Excel (Office.js) layer over the JavaScript package of wasm/js/. It reads no file and no environment.
import * as agn from "../../wasm/js/index.js";
import { SPECS } from "../generated/functions.ts";
import type { Cell, Param, Result, Spec } from "./types.ts";

/** The error of an Excel function: `code` is the cell error, the message has the argument name. */
export class ExcelError extends Error {
  readonly code: "#VALUE!" | "#NUM!";
  constructor(code: "#VALUE!" | "#NUM!", message: string) {
    super(message);
    this.name = "ExcelError";
    this.code = code;
  }
}

type Fn = (...args: unknown[]) => unknown;
const library = agn as unknown as Record<string, Fn>;
const NUM_KINDS = new Set(["OutOfRange", "NotFinite", "BadStdDev", "BadCorrelation", "NegativeStdDev", "BadNumber"]);

function fail(error: unknown): never {
  if (error instanceof ExcelError) throw error;
  if (error instanceof agn.AgnError) {
    throw new ExcelError(NUM_KINDS.has(error.kind) ? "#NUM!" : "#VALUE!", error.message + (error.index === undefined ? "" : `; row ${error.index}`));
  }
  throw error;
}

function num(value: unknown, name: string): number {
  if (typeof value !== "number") throw new ExcelError("#VALUE!", `${name}: a number is needed`);
  if (!Number.isFinite(value)) throw new ExcelError("#NUM!", `${name}: the number is not finite`);
  return value;
}

function range(value: unknown, name: string): number[] {
  const cells = Array.isArray(value) ? (value as unknown[]).flat() : [value];
  return cells.filter((c) => c !== null && c !== "").map((c) => num(c, name));
}

/** Starts the library with the bytes of ricemath_agn.wasm. */
export async function start(source: agn.WasmSource): Promise<void> {
  await agn.init(source);
}

let defaultSettings: agn.Settings | null = null;
const cache = new Map<string, agn.Settings>();

function settingsFrom(text: unknown, name = "settings"): agn.Settings | null {
  if (text === undefined || text === null || text === "") return defaultSettings;
  if (typeof text !== "string") throw new ExcelError("#VALUE!", `${name}: config text is needed`);
  const known = cache.get(text);
  if (known) return known;
  try {
    // A text with a colon is YAML; lines NAME=value are the environment form (RICEMATH_AGN_*).
    const made = text.includes(":") ? agn.Settings.fromYaml(text) : agn.Settings.fromEnvText(text);
    cache.set(text, made);
    return made;
  } catch (error) {
    return fail(error);
  }
}

function note(warning: { kind: string; input: string | null } | null): string {
  return warning === null ? "" : `${warning.kind}${warning.input ? `: ${warning.input}` : ""}`;
}

function convert(param: Param, value: unknown): unknown {
  if (value === undefined || value === null || value === "") {
    throw new ExcelError("#VALUE!", `${param.name}: the argument is not given`);
  }
  if (param.kind === "t") {
    if (typeof value !== "string") throw new ExcelError("#VALUE!", `${param.name}: text is needed`);
    return value;
  }
  if (param.kind === "a") return range(value, param.name);
  return num(value, param.name);
}

function shape(out: unknown): Result {
  if (typeof out === "number") return out;
  if (ArrayBuffer.isView(out)) return Array.from(out as Float64Array | Int32Array, (v) => [v]);
  if (Array.isArray(out)) return out.map((v) => [v as Cell]);
  const o = out as Record<string, unknown>;
  if ("fromInputs" in o) return [[o.value as number, o.fromInputs as number,
    o.fromSettings as number, o.scatter as number, o.total as number, note(o.warning as never)]];
  if ("stdDev" in o) return [[o.value as number, o.stdDev as number, note(o.warning as never)]];
  return [Object.values(o).map((v) => v as Cell)];
}

/** Calls one library function (`uncertain`: the `_U` form, with a standard deviation for each measured input). */
export function invoke(spec: Spec, uncertain: boolean, args: unknown[]): Result {
  try {
    const n = spec.params.length;
    const values = spec.params.map((p, i) => {
      if (spec.mode === "batch" && p.kind === "a") {
        const cells = Array.isArray(args[i]) ? (args[i] as unknown[]).flat() : [args[i]];
        return cells.map((v) => num(v, p.name));
      }
      return convert(p, args[i]);
    });
    const withErrors = uncertain || spec.mode === "budget";
    const measured = withErrors ? spec.params.filter((p) => p.measured) : [];
    const sds = measured.map((p, i) => num(args[n + i], `${p.name}_sd`));
    const settings = settingsFrom(args[n + measured.length]);
    let k = 0;
    const inputs = spec.params.map((p, i) => (withErrors && p.measured
      ? { value: values[i], stdDev: sds[k++] } : values[i]));
    const fn = library[spec.js];
    if (fn === undefined) throw new ExcelError("#VALUE!", `${spec.name}: no such function`);
    return shape(fn(...inputs, ...(settings ? [settings] : [])));
  } catch (error) {
    return fail(error);
  }
}

function describeRows(settings: agn.Settings | null): Cell[][] {
  const rows: Cell[][] = [];
  const sds = new Map<string, number>();
  const lines = (settings ?? new agn.Settings()).yaml().split("\n");
  for (const line of lines) {
    const m = /^\s*([A-Za-z0-9_.]+):\s+(\S+)/.exec(line);
    if (m?.[1] === undefined || m[2] === undefined) continue;
    if (m[1].endsWith("_sd")) sds.set(m[1].slice(0, -3), Number(m[2]));
    else rows.push([m[1], Number.isNaN(Number(m[2])) ? m[2] : Number(m[2]), 0]);
  }
  for (const row of rows) row[2] = sds.get(String(row[0])) ?? 0;
  return rows;
}

/** The Excel functions by id (the name without the namespace `RICEMATH.AGN`). */
export function buildFunctions(): Map<string, Fn> {
  const map = new Map<string, Fn>();
  for (const spec of SPECS) {
    if (spec.plain) map.set(spec.excel, (...args) => invoke(spec, false, args));
    if (spec.u) map.set(`${spec.excel}_U`, (...args) => invoke(spec, true, args));
  }
  const yaml = (s: agn.Settings | null): string => (s ?? new agn.Settings()).yaml();
  const guard = <T>(fn: () => T): T => {
    try {
      return fn();
    } catch (error) {
      return fail(error);
    }
  };
  const text = (v: unknown, name: string): string => {
    if (typeof v !== "string") throw new ExcelError("#VALUE!", `${name}: text is needed`);
    return v;
  };
  // Setters copy the settings: cached objects and the default are never mutated by a cell.
  const copy = (t: unknown): agn.Settings => agn.Settings.fromYaml(yaml(settingsFrom(t)));
  map.set("SETTINGS_FINGERPRINT", (t) => guard(() => {
    const s = copy(t);
    try { return s.fingerprint().toString(); } finally { s.free(); }
  }));
  map.set("SETTINGS_GET", (key, t) => guard(() => {
    const s = copy(t);
    try {
      const m = s.get(text(key, "key"));
      return [[m.value, m.stdDev]];
    } finally { s.free(); }
  }));
  map.set("SETTINGS_SET", (key, value, sd = 0, t) => guard(() => {
    const s = copy(t);
    try { return s.set(text(key, "key"), num(value, "value"), num(sd, "std_dev")).yaml(); }
    finally { s.free(); }
  }));
  map.set("SETTINGS_SET_NAMED", (key, setKey, t) => guard(() => {
    const s = copy(t);
    try { return s.setNamed(text(key, "key"), text(setKey, "set_key")).yaml(); }
    finally { s.free(); }
  }));
  map.set("SETTINGS_DEFAULT", () => guard(() => yaml(null)));
  map.set("SETTINGS_FROM_YAML", (t) => guard(() => yaml(agn.Settings.fromYaml(String(t)))));
  map.set("SETTINGS_FROM_ENV", (t) => guard(() => yaml(agn.Settings.fromEnvText(String(t)))));
  map.set("SETTINGS_SET_DEFAULT", (t) => guard(() => {
    const made = typeof t === "string" && t !== "" ? settingsFrom(t, "config_text") : null;
    defaultSettings = made;
    return yaml(made);
  }));
  map.set("SETTINGS_YAML", (t) => guard(() => yaml(settingsFrom(t, "config_text"))));
  map.set("SETTINGS_DESCRIBE", (t) => guard(() => describeRows(settingsFrom(t, "config_text"))));
  return map;
}

/** The functions of the package, ready to call after `start`. */
export const functions = buildFunctions();

/** The host of Office.js: `CustomFunctions` of the add-in runtime. */
export interface Host {
  associate(id: string, fn: Fn): void;
  Error: new (code: string, message: string) => unknown;
}

/** Gives each function to Excel; an error of a function becomes the cell error with its message. */
export function register(host: Host): void {
  for (const [id, fn] of functions) {
    host.associate(id, (...args: unknown[]) => {
      try {
        return fn(...args);
      } catch (error) {
        if (error instanceof ExcelError) {
          throw new host.Error(error.code === "#NUM!" ? "invalidNumber" : "invalidValue", error.message);
        }
        throw error;
      }
    });
  }
}

export { SPECS };
