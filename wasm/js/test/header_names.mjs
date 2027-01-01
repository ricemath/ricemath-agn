// Shared by JavaScript export coverage and its Rust regression test.
// @ts-check

/** Names that the current JavaScript binding must expose from the C header.
 * @param {string} header
 * @returns {Set<string>}
 */
export function bindingNames(header) {
  const names = new Set([...header.matchAll(/int32_t rm_agn_(\w+)\(/g)].map((m) => /** @type {string} */ (m[1])));
  const bases = new Set();
  for (const name of names) {
    // The forms of this language come with its own task; only paired forms are deferred.
    if (["_f32", "_ratio", "_i64"].some((suffix) =>
      name.endsWith(suffix) && names.has(name.slice(0, -suffix.length)))) continue;
    if (name.startsWith("settings_") || name.startsWith("wasm_") || name.endsWith("_propagate")) continue;
    bases.add(name.replace(/_(with|u|budget|batch)$/, ""));
  }
  return bases;
}
