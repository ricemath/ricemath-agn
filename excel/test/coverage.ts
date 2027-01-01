// The coverage rule: each function of the C header is in excel/ or is named in excel/README.md with a reason.

/** The base names of the header and their forms (plain, with, u, propagate, budget, batch). */
export function headerForms(header: string): Map<string, Set<string>> {
  const forms = new Map<string, Set<string>>();
  const names = new Set([...header.matchAll(/int32_t rm_agn_(\w+)\(/g)].map((m) => m[1] ?? ""));
  for (const full of names) {
    // The number forms of this language come with their own task.
    if (["_f32", "_ratio", "_i64"].some((suffix) =>
      full.endsWith(suffix) && names.has(full.slice(0, -suffix.length)))) continue;
    if (full.startsWith("settings_") || full.startsWith("wasm_")) continue;
    const found = /^(.*)_(with|u|propagate|budget|batch)$/.exec(full);
    const base = found?.[1] ?? full;
    const form = found?.[2] ?? "plain";
    if (!forms.has(base)) forms.set(base, new Set());
    forms.get(base)?.add(form);
  }
  return forms;
}

/** The functions of the header that excel/ lacks and the README does not name with a reason. */
export function missing(header: string, ids: ReadonlySet<string>, readme: string): string[] {
  const out: string[] = [];
  const reasonOf = (name: string): boolean => {
    const line = readme.split("\n").find((l) => l.startsWith(`- \`${name}\`: `));
    return line !== undefined && !/not written yet/i.test(line) && line.length > name.length + 8;
  };
  for (const [base, forms] of headerForms(header)) {
    const id = base.toUpperCase();
    if ((forms.has("plain") || forms.has("with")) && !ids.has(id) && !reasonOf(base)) out.push(id);
    if (forms.has("u") && !ids.has(`${id}_U`) && !reasonOf(base)) out.push(`${id}_U`);
    for (const form of ["budget", "batch"]) {
      if (forms.has(form) && !ids.has(`${id}_${form.toUpperCase()}`) && !reasonOf(`${base}_${form}`)) {
        out.push(`${id}_${form.toUpperCase()}`);
      }
    }
    if (forms.has("propagate") && !reasonOf(`${base}_propagate`)) out.push(`${id}_PROPAGATE`);
  }
  return out;
}
