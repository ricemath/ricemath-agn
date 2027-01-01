// The runtime of @ricemath/agn: memory of the caller, the marshalling of a call and the classes
// `Settings` and `AgnError`. The package reads no environment. `init(bytes)` takes the bytes of the
// WebAssembly module; `init()` with no argument loads ricemath_agn.wasm that is next to this package.
import { CALLS } from "./calls.js";

const KINDS = {
  1: "NullPointer", 2: "Internal", 3: "BadUtf8", 4: "Misaligned", 5: "BufferTooSmall", 6: "Length",
  10: "OutOfRange", 11: "NotFinite", 20: "BadStdDev", 21: "BadCorrelation", 22: "Unavailable",
  30: "UnknownKey", 31: "UnknownSet", 32: "BadNumber", 33: "OutOfRange", 34: "NegativeStdDev",
  35: "BadSyntax", 36: "TooDeep", 37: "DuplicateKey", 38: "DuplicateSection", 39: "NotSupported",
};
const WARNINGS = { 1: "nearLimit", 2: "outsideCalibration" };
const DETAIL = 32;
const SIZES = { D: 0, I: 0, d: 8, f: 8, r: 16, i: 4, u: 32, b: 56, v: 72, p: 24 };
const enc = new TextEncoder();
const dec = new TextDecoder("utf-8", { fatal: false });

/** The error of a call, with the kind, the name of the argument and the reason. */
export class AgnError extends Error {
  constructor(kind, status, argument, reason, line = 0) {
    super(`${kind}${argument ? ` (${argument})` : ""}${reason ? `: ${reason}` : ""}`);
    this.name = "AgnError";
    this.kind = kind;
    this.status = status;
    this.argument = argument;
    this.reason = reason;
    this.line = line;
  }
}

let X = null;

/** Reads ricemath_agn.wasm from the folder of the package (Node: node:fs/promises; browser: fetch). */
async function loadDefault() {
  const url = new URL("./ricemath_agn.wasm", import.meta.url);
  if (url.protocol === "file:") {
    const { readFile } = await import("node:fs/promises");
    return readFile(url);
  }
  const response = await fetch(url);
  if (!response.ok) throw new AgnError("Unavailable", 0, null, `cannot fetch ${url}: ${response.status}`);
  return response.arrayBuffer();
}

/**
 * Starts the package with the bytes (or the compiled module) of ricemath_agn.wasm. With no argument
 * it loads the file next to the package.
 */
export async function init(source) {
  const given = source === undefined ? await loadDefault() : source;
  const module = given instanceof WebAssembly.Module ? given : await WebAssembly.compile(given);
  X = (await WebAssembly.instantiate(module, {})).exports;
}

function ready() {
  if (X === null) throw new AgnError("NotStarted", 0, null, "call init(bytes) first");
  return X;
}

/** The number of blocks of memory that are not given back. */
export function memoryBlocks() {
  return ready().rm_agn_wasm_blocks();
}

class Arena {
  constructor() {
    this.blocks = [];
  }
  alloc(len) {
    const n = Math.max(len, 8);
    const p = X.rm_agn_wasm_alloc(n);
    if (p === 0) throw new AgnError("OutOfMemory", 0, null, `no block of ${n} bytes`);
    this.blocks.push([p, n]);
    return p;
  }
  text(s) {
    const bytes = enc.encode(s);
    const p = this.alloc(bytes.length);
    new Uint8Array(X.memory.buffer, p, bytes.length).set(bytes);
    return [p, bytes.length];
  }
  free() {
    for (const [p, n] of this.blocks) X.rm_agn_wasm_free(p, n);
    this.blocks = [];
  }
}

const view = () => new DataView(X.memory.buffer);
const read = (p, n) => (p === 0 ? null : dec.decode(new Uint8Array(X.memory.buffer, p, n)));

function failure(detail, status) {
  const v = view();
  return new AgnError(
    KINDS[v.getInt32(detail, true)] ?? KINDS[status] ?? `Status${status}`,
    status,
    read(v.getUint32(detail + 4, true), v.getUint32(detail + 8, true)),
    read(v.getUint32(detail + 12, true), v.getUint32(detail + 16, true)),
    v.getUint32(detail + 20, true),
  );
}

const camel = (n) => n.replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase());
const isMeasured = (v) => v !== null && typeof v === "object" && !Array.isArray(v) && "value" in v;
const isRatio = (v) => v !== null && typeof v === "object" && "num" in v && "den" in v;
const isPlain = (v) =>
  v !== null && typeof v === "object" && !Array.isArray(v) && !ArrayBuffer.isView(v) &&
  !(v instanceof Settings) && !isMeasured(v) && !isRatio(v);

const I64_MIN = -(2n ** 63n);
const I64_MAX = 2n ** 63n - 1n;

/** A 64-bit integer part of a ratio: a bigint in the range of a 64-bit integer. */
function integer(v, name) {
  if (typeof v !== "bigint") throw new AgnError("BadArgument", 0, name, "a bigint is needed");
  if (v < I64_MIN || v > I64_MAX) throw new AgnError("OutOfRange", 0, name, "the integer is not in the range of a 64-bit integer");
  return v;
}

/** A real argument of a ratio form: a bigint or `{ num, den }` with bigint parts. */
function ratio(v, name) {
  if (typeof v === "bigint") return { num: integer(v, name), den: 1n };
  if (isRatio(v)) return { num: integer(v.num, name), den: integer(v.den, name) };
  throw new AgnError("BadArgument", 0, name, "a bigint or { num, den } with bigint parts is needed");
}

function number(v, name) {
  if (typeof v !== "number") throw new AgnError("BadArgument", 0, name, "a number is needed");
  return v;
}

function warning(v, p) {
  const kind = WARNINGS[v.getInt32(p, true)];
  return kind ? { kind, input: read(v.getUint32(p + 4, true), v.getUint32(p + 8, true)) } : null;
}

function result(kind, p) {
  const v = view();
  const f = (o) => v.getFloat64(p + o, true);
  switch (kind) {
    case "d": return f(0);
    case "i": return v.getInt32(p, true);
    case "f": return v.getFloat32(p, true);
    case "r": return { num: v.getBigInt64(p, true), den: v.getBigInt64(p + 8, true) };
    case "u": return { value: f(0), stdDev: f(8), warning: warning(v, p + 16) };
    case "b":
      return {
        value: f(0), fromInputs: f(8), fromSettings: f(16), scatter: f(24), total: f(32),
        warning: warning(v, p + 40),
      };
    case "v":
      return {
        v05KmS: f(0), v10KmS: f(8), v50KmS: f(16), v90KmS: f(24), v95KmS: f(32), w80KmS: f(40),
        w90KmS: f(48), offsetKmS: f(56), asymmetry: f(64),
      };
    default: return { phiStarPerMag: f(0), alpha: f(8), beta: f(16) };
  }
}

function defaultBlock(arena) {
  const out = arena.alloc(16);
  const detail = arena.alloc(DETAIL);
  const status = X.rm_agn_settings_size(out, detail);
  if (status !== 0) throw failure(detail, status);
  const size = view().getUint32(out, true);
  const p = arena.alloc(size);
  const s = X.rm_agn_settings_default(p, detail);
  if (s !== 0) throw failure(detail, s);
  return p;
}

/** One call of the generated functions: `name` is the C name without prefix and suffix. */
export function call(name, mode, args) {
  ready();
  const forms = CALLS[name];
  const budget = mode === "budget";
  const batch = mode === "batch";
  const numberForm = mode === "f32" || mode === "ratio";
  const base = batch ? forms.batch : numberForm ? forms[mode] ?? forms[`${mode}_with`]
    : forms.plain ?? forms.with ?? forms.u;
  const names = base.p.filter((p) => p[1] !== "s").map((p) => p[0]);
  let settings = null;
  let values;
  if (args.length === 1 && isPlain(args[0])) {
    const o = args[0];
    settings = o.settings ?? null;
    values = names.map((n) => {
      const v = o[n] ?? o[camel(n)];
      if (v === undefined) throw new AgnError("MissingArgument", 0, n, "the argument is not given");
      return v;
    });
  } else {
    values = args.slice(0, names.length);
    if (values.length < names.length) {
      throw new AgnError("MissingArgument", 0, names[values.length], "the argument is not given");
    }
    settings = args[names.length] ?? null;
  }
  if (settings !== null && !(settings instanceof Settings)) {
    throw new AgnError("BadArgument", 0, "settings", "a Settings object is needed");
  }
  const uncertain = budget || (!batch && !numberForm && values.some(isMeasured));
  let form;
  if (batch) form = forms.batch;
  else if (numberForm) form = settings ? forms[`${mode}_with`] ?? forms[mode] : forms[mode] ?? forms[`${mode}_with`];
  else if (budget) form = forms.budget;
  else if (uncertain) form = forms.u;
  else if (settings) form = forms.with ?? forms.plain ?? forms.u;
  else form = forms.plain ?? forms.with ?? forms.u;
  if (!form) throw new AgnError("BadArgument", 0, name, "this function has no form with an uncertain input");
  const byName = new Map(names.map((n, i) => [n, values[i]]));
  const arena = new Arena();
  try {
    const wasm = [];
    let count = null;
    for (const [pname, kind] of form.p) {
      const v = byName.get(pname);
      if (kind === "s") {
        wasm.push(settings ? settings.pointer() : defaultBlock(arena));
      } else if (kind === "d") {
        wasm.push(number(v, pname));
      } else if (kind === "f") {
        wasm.push(Math.fround(number(v, pname)));
      } else if (kind === "r") {
        const r = ratio(v, pname);
        const p = arena.alloc(16);
        view().setBigInt64(p, r.num, true);
        view().setBigInt64(p + 8, r.den, true);
        wasm.push(p);
      } else if (kind === "i") {
        wasm.push(number(v, pname) | 0);
      } else if (kind === "q") {
        wasm.push(BigInt(v));
      } else if (kind === "m") {
        const p = arena.alloc(16);
        const m = isMeasured(v) ? v : { value: v, stdDev: 0 };
        const dv = view();
        dv.setFloat64(p, number(m.value, pname), true);
        dv.setFloat64(p + 8, number(m.stdDev ?? 0, pname), true);
        wasm.push(p);
      } else if (kind === "t") {
        if (typeof v !== "string") throw new AgnError("BadArgument", 0, pname, "text is needed");
        wasm.push(...arena.text(v));
      } else if (kind === "A") {
        // A batch input: all arrays have the same length (the count n follows the arrays).
        const a = Float64Array.from(v);
        if (count !== null && a.length !== count) {
          throw new AgnError("BadArgument", 0, pname, "the arrays have different lengths");
        }
        count = a.length;
        const p = arena.alloc(a.length * 8);
        new Float64Array(X.memory.buffer, p, a.length).set(a);
        wasm.push(p);
      } else if (kind === "a") {
        const a = Float64Array.from(v);
        const p = arena.alloc(a.length * 8);
        new Float64Array(X.memory.buffer, p, a.length).set(a);
        wasm.push(p, a.length);
      } else {
        const p = arena.alloc(v.length * 24);
        const dv = view();
        v.forEach((c, i) => {
          dv.setFloat64(p + i * 24, c.flux, true);
          dv.setFloat64(p + i * 24 + 8, c.velocity_km_s ?? c.velocityKmS, true);
          dv.setFloat64(p + i * 24 + 16, c.sigma_km_s ?? c.sigmaKmS, true);
        });
        wasm.push(p, v.length);
      }
    }
    const n = count ?? 0;
    if (batch) wasm.push(n);
    const out = arena.alloc(batch ? n * (form.o === "D" ? 8 : 4) : SIZES[form.o]);
    const failed = arena.alloc(8);
    const detail = arena.alloc(DETAIL);
    const suffix = numberForm ? (form === forms[mode] ? "" : "_with") + `_${mode}`
      : form === forms.budget ? "_budget" : form === forms.u ? "_u" : form === forms.with ? "_with"
      : form === forms.batch ? "_batch" : "";
    const status = X[`rm_agn_${name}${suffix}`](...wasm, out, ...(batch ? [failed] : []), detail);
    if (status !== 0) {
      const error = failure(detail, status);
      if (batch) error.index = view().getUint32(failed, true);
      throw error;
    }
    if (batch) {
      const copy = form.o === "D" ? new Float64Array(n) : new Int32Array(n);
      copy.set(new copy.constructor(X.memory.buffer, out, n));
      return copy;
    }
    return result(form.o, out);
  } finally {
    arena.free();
  }
}

const registry = new FinalizationRegistry(([p, n]) => {
  if (X !== null) X.rm_agn_wasm_free(p, n);
});

/** A set of settings in the memory of the module. */
export class Settings {
  constructor() {
    ready();
    const arena = new Arena();
    try {
      const out = arena.alloc(16);
      const detail = arena.alloc(DETAIL);
      const status = X.rm_agn_settings_size(out, detail);
      if (status !== 0) throw failure(detail, status);
      this.size = view().getUint32(out, true);
      this.ptr = X.rm_agn_wasm_alloc(this.size);
      if (this.ptr === 0) throw new AgnError("OutOfMemory", 0, null, "no block for the settings");
      registry.register(this, [this.ptr, this.size], this);
      const s = X.rm_agn_settings_default(this.ptr, detail);
      if (s !== 0) throw failure(detail, s);
    } catch (e) {
      this.free();
      throw e;
    } finally {
      arena.free();
    }
  }

  pointer() {
    if (!this.ptr) throw new AgnError("Freed", 0, "settings", "the Settings object is freed");
    return this.ptr;
  }

  /** Runs a call with the settings, a scratch area and the detail; gives the memory back. */
  run(outSize, fn) {
    this.pointer();
    const arena = new Arena();
    try {
      const out = arena.alloc(outSize);
      const detail = arena.alloc(DETAIL);
      const status = fn(arena, out, detail);
      if (status !== 0) throw failure(detail, status);
      return out;
    } finally {
      arena.free();
    }
  }

  static #apply(text, name) {
    const s = new Settings();
    try {
      s.run(16, (a, out, detail) => X[name](s.ptr, ...a.text(text), out, detail));
    } catch (e) {
      s.free();
      throw e;
    }
    return s;
  }

  /** The default settings changed by config text in YAML. */
  static fromYaml(text) {
    return Settings.#apply(text, "rm_agn_settings_apply_yaml");
  }

  /** The default settings changed by environment lines (`NAME=value`) that the caller gives as text. */
  static fromEnvText(text) {
    return Settings.#apply(text, "rm_agn_settings_apply_env_text");
  }

  get(key) {
    let m;
    this.run(16, (a, out, detail) => {
      const status = X.rm_agn_settings_get(this.ptr, ...a.text(key), out, detail);
      if (status === 0) m = { value: view().getFloat64(out, true), stdDev: view().getFloat64(out + 8, true) };
      return status;
    });
    return m;
  }

  set(key, value, stdDev = 0) {
    this.run(8, (a, out, detail) => X.rm_agn_settings_set(this.ptr, ...a.text(key), value, stdDev, detail));
    return this;
  }

  setNamed(key, setKey) {
    this.run(8, (a, out, detail) =>
      X.rm_agn_settings_set_named(this.ptr, ...a.text(key), ...a.text(setKey), detail));
    return this;
  }

  yaml() {
    let need = 0;
    this.run(16, (a, out, detail) => {
      const status = X.rm_agn_settings_yaml(this.ptr, out, 1, out + 8, detail);
      need = view().getUint32(out + 8, true);
      return status === 5 ? 0 : status;
    });
    let text = "";
    this.run(16, (a, out, detail) => {
      const buf = a.alloc(need);
      const status = X.rm_agn_settings_yaml(this.ptr, buf, need, out + 8, detail);
      if (status === 0) text = read(buf, need - 1);
      return status;
    });
    return text;
  }

  fingerprint() {
    let f = 0n;
    this.run(8, (a, out, detail) => {
      const status = X.rm_agn_settings_fingerprint(this.ptr, out, detail);
      if (status === 0) f = view().getBigUint64(out, true);
      return status;
    });
    return f;
  }

  free() {
    if (this.ptr) {
      registry.unregister(this);
      X.rm_agn_wasm_free(this.ptr, this.size);
      this.ptr = 0;
    }
  }
}
