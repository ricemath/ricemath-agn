// Replays the reference files tests/data/*.tsv and spec/config_cases.tsv through the WebAssembly file and
// compares the bits with the Rust calls (the file that `cargo test -p ricemath-agn-wasm` writes when
// RM_AGN_BITS_OUT is set). Usage: node wasm/tests/replay.mjs <file.wasm> <rust_bits.tsv>
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const [wasmPath, bitsPath] = process.argv.slice(2);
if (!wasmPath || !bitsPath) {
  console.error("usage: node replay.mjs <file.wasm> <rust_bits.tsv>");
  process.exit(2);
}
const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");
const read = (p) => fs.readFileSync(path.join(root, p), "utf8");

const { instance } = await WebAssembly.instantiate(fs.readFileSync(wasmPath), {});
const x = instance.exports;
let checks = 0;
function same(label, got, want) {
  checks += 1;
  if (got !== want) {
    console.error(`FAIL ${label}\n  wasm: ${got}\n  rust: ${want}`);
    process.exit(1);
  }
}

// Memory of the caller.
const view = () => new DataView(x.memory.buffer);
const enc = new TextEncoder();
const blocks = [];
function alloc(len) {
  const p = x.rm_agn_wasm_alloc(len);
  if (p === 0) throw new Error(`no block of ${len} bytes`);
  blocks.push([p, len]);
  return p;
}
function putText(text) {
  const bytes = enc.encode(text);
  const p = alloc(Math.max(bytes.length, 1));
  new Uint8Array(x.memory.buffer, p, bytes.length).set(bytes);
  return [p, bytes.length];
}
const DETAIL = 32; // rm_agn_detail on wasm32: line is the u32 at offset 20.
const hex = (f) => view().getBigUint64(f, true).toString(16).padStart(16, "0");

// 1. Each call of the C header is a named export; no import is needed.
const header = read("capi/include/ricemath_agn.h");
const headerNames = [...header.matchAll(/int32_t (rm_agn_\w+)\(/g)].map((m) => m[1]);
// The forms of this language come with its own task; only defer forms whose plain call exists.
const names = headerNames.filter((name) => !["_f32", "_ratio", "_i64"].some(
  (suffix) => name.endsWith(suffix) && headerNames.includes(name.slice(0, -suffix.length)),
));
const missing = names.filter((n) => typeof x[n] !== "function");
same("exports missing from the module", missing.join(","), "");
same("count of calls in the header", names.length > 200, true);
same("no import", WebAssembly.Module.imports(new WebAssembly.Module(fs.readFileSync(wasmPath))).length, 0);

// 2. Memory of the caller: a wrong length is a status and not a trap.
same("alloc zero", x.rm_agn_wasm_alloc(0), 0);
const probe = x.rm_agn_wasm_alloc(48);
same("free wrong length", x.rm_agn_wasm_free(probe, 47), 6);
same("free unknown block", x.rm_agn_wasm_free(probe + 1, 48), 1);
same("free", x.rm_agn_wasm_free(probe, 48), 0);
same("free twice", x.rm_agn_wasm_free(probe, 48), 1);

// 3. Rust bits of the reference rows.
const rust = new Map();
for (const line of fs.readFileSync(bitsPath, "utf8").split("\n").filter(Boolean)) {
  const f = line.split("\t");
  rust.set(f[0], f.slice(1));
}
const sizeOut = alloc(16);
same("settings size", x.rm_agn_settings_size(sizeOut, 0), 0);
const settingsSize = view().getUint32(sizeOut, true);
same("settings align", x.rm_agn_settings_align(sizeOut, 0), 0);
same("settings align fits the block", view().getUint32(sizeOut, true) <= 16, true);
const settings = alloc(settingsSize);
same("settings default", x.rm_agn_settings_default(settings, 0), 0);
const out = alloc(64);
const detail = alloc(DETAIL);

let rows = 0;
for (const file of ["bolometric", "virial", "xray_radio"]) {
  const lines = read(`tests/data/${file}.tsv`).split("\n");
  for (let n = 1; n < lines.length; n++) {
    const f = lines[n].split("\t");
    const want = rust.get(`${file}:${n + 1}`);
    if (f.length < 3 || f[1] !== "-" || !want) continue;
    const args = f[2].split(";").map(Number);
    same(`${file}:${n + 1} name`, f[0], want[0]);
    same(`${file}:${n + 1} ${f[0]} status`, x[`rm_agn_${f[0]}`](...args, out, detail), 0);
    same(`${file}:${n + 1} ${f[0]} bits`, hex(out), want[1]);
    const withCall = x[`rm_agn_${f[0]}_with`];
    if (withCall) {
      same(`${file}:${n + 1} ${f[0]}_with status`, withCall(settings, ...args, out, detail), 0);
      same(`${file}:${n + 1} ${f[0]}_with bits`, hex(out), want[1]);
    }
    rows += 1;
  }
}
same("reference rows replayed", rows, [...rust.keys()].filter((k) => !k.startsWith("config:")).length);

// 4. Config text: the cases of spec/config_cases.tsv.
const KINDS = {
  30: "UnknownKey", 31: "UnknownSet", 32: "BadNumber", 33: "OutOfRange", 34: "NegativeStdDev",
  35: "BadSyntax", 36: "TooDeep", 37: "DuplicateKey", 38: "DuplicateSection", 39: "NotSupported",
};
const unescape = (t) => t.replaceAll("\\n", "\n").replaceAll("\\r", "\r").replaceAll("\\t", "\t");
let cases = 0;
for (const line of read("spec/config_cases.tsv").split("\n").filter((l) => l && !l.startsWith("#"))) {
  const f = line.split("\t");
  const [id, form, textRaw, expect] = f;
  same(`config ${id} default`, x.rm_agn_settings_default(settings, 0), 0);
  const [tp, tl] = putText(unescape(textRaw));
  const apply = form === "yaml" ? x.rm_agn_settings_apply_yaml : x.rm_agn_settings_apply_env_text;
  const status = apply(settings, tp, tl, out, detail);
  let got;
  if (status === 0) got = `ok ${view().getUint32(out, true)}`;
  else got = `error ${KINDS[status] ?? status} ${view().getUint32(detail + 20, true)}`;
  for (const c of (f[4] ?? "").split(";").filter(Boolean)) {
    const key = c.split("=")[0];
    const [kp, kl] = putText(key);
    same(`config ${id} get ${key}`, x.rm_agn_settings_get(settings, kp, kl, out, detail), 0);
    got += ` ${key}=${hex(out)} ${hex(out + 8)}`;
  }
  same(`config ${id}`, got, rust.get(`config:${id}`)[0]);
  same(`config ${id} expect`, got.startsWith(expect), true);
  cases += 1;
}
same("config cases", cases, 41);

// 5. Written text: a small buffer is a status and the needed size.
same("yaml default", x.rm_agn_settings_default(settings, 0), 0);
same("yaml small buffer", x.rm_agn_settings_yaml(settings, out, 1, out + 8, detail), 5);
const need = view().getUint32(out + 8, true);
const buf = alloc(need);
same("yaml", x.rm_agn_settings_yaml(settings, buf, need, out + 8, detail), 0);
const text = new TextDecoder().decode(new Uint8Array(x.memory.buffer, buf, need - 1));
same("yaml text starts with the section", text.startsWith("agn:"), true);

// 6. All blocks come back.
for (const [p, l] of blocks) same("free block", x.rm_agn_wasm_free(p, l), 0);
same("no block left", x.rm_agn_wasm_blocks(), 0);
console.log(`replay ok: ${checks} checks, ${rows} rows, ${cases} config cases`);
