//! Shared-index coverage of the C number forms and their generated example calls.
use std::{collections::BTreeMap, fs, path::Path};

#[test]
fn every_index_form_has_a_c_export_and_example_or_a_page_reason() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    check_number_forms(root);
}

fn check_number_forms(root: &Path) {
    if !root.join("capi").exists() && !root.join("tools").exists() {
        return;
    }
    let read =
        |p: &str| fs::read_to_string(root.join(p)).unwrap_or_else(|error| panic!("{p}: {error}"));
    let index = read("docs/number-forms.tsv");
    let manifest = read("docs/c-number-forms.tsv");
    let header = read("capi/include/ricemath_agn.h");
    let examples = read("capi/tests/number_forms_generated.rs");
    let page = read("docs/c-api.md");
    let rows: BTreeMap<_, _> = manifest
        .lines()
        .skip(1)
        .map(|line| {
            let cells: Vec<_> = line.split('\t').collect();
            ((cells[0], cells[1]), cells)
        })
        .collect();
    for line in index.lines().skip(1) {
        let source: Vec<_> = line.split('\t').collect();
        let row = rows.get(&(source[0], source[1])).expect("C coverage row");
        for (index_column, c_column, suffix) in [(3, 2, "f32"), (5, 3, "ratio"), (6, 4, "i64")] {
            let name = format!("rm_agn_{}_{}", source[1], suffix);
            if source[index_column] == "-" {
                assert_eq!(row[c_column], "-", "{name}");
                assert!(!header.contains(&format!(" {name}(")), "{name}");
            } else if row[c_column] == "-" {
                assert!(!row[5].is_empty(), "{name}: no reason");
                assert!(
                    page.contains(&format!("`{}`", source[1])),
                    "{name}: no page reason"
                );
            } else {
                assert_eq!(row[c_column], name);
                assert!(header.contains(&format!(" {name}(")), "{name}: no export");
                assert!(
                    examples.contains(&format!("fn {}_{}_example()", source[1], suffix)),
                    "{name}: no example"
                );
            }
        }
    }
}

// Given an unpacked Rust package, when C coverage runs, then absent repository files are not required.
#[test]
fn unpacked_crate_does_not_require_c_binding_files() {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("c-number-forms-package");
    fs::create_dir_all(&root).unwrap();
    assert!(!root.join("capi").exists());
    assert!(!root.join("tools").exists());
    check_number_forms(&root);
}

// Given a checkout, when coverage inputs are missing, then the coverage test still fails.
#[test]
#[should_panic(expected = "docs/number-forms.tsv:")]
fn checkout_still_requires_coverage_inputs() {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("c-number-forms-incomplete-checkout");
    fs::create_dir_all(root.join("tools")).unwrap();
    check_number_forms(&root);
}

// Given C number forms, Python defers paired forms and still reports orphan or unknown names.
#[test]
fn python_generator_defers_only_number_forms_with_plain_exports() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools/gen_python.py").is_file() {
        return;
    }
    let output = std::process::Command::new("python3")
        .args([
            "-I",
            "-c",
            r"
import ast
import runpy
m = runpy.run_path('tools/gen_python.py')
items = m['parse'](m['HEADER'].read_text(encoding='utf-8'))
names = {n for n, _, _ in items}
generated = ast.parse(m['build']())
wrapped = set()
for node in generated.body:
    if isinstance(node, ast.AnnAssign) and isinstance(node.target, ast.Name):
        if node.target.id in ('PUBLIC', 'SPECIAL'):
            wrapped.update(ast.literal_eval(node.value))
forms = {n for n in names if m['number_form'](n, names)}
assert forms, 'the header must contain paired C number forms'
assert not forms & wrapped, sorted(forms & wrapped)
orphans = [('orphan' + suffix, '', []) for suffix in ('_f32', '_ratio', '_i64')]
unknown = [('eddington_ratio_unknown', '', [])]
_, special = m['collect'](items + orphans + unknown)
assert {n for n, _, _ in orphans + unknown} <= set(special)
",
        ])
        .current_dir(root)
        .output()
        .expect("run the Python binding generator coverage regression");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

// Given C-only forms, JavaScript coverage defers paired names but retains orphan and unknown names.
#[test]
fn javascript_coverage_defers_only_number_forms_with_plain_exports() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("wasm/js/test").is_dir() {
        return;
    }
    let output = std::process::Command::new("node")
        .args([
            "--input-type=module",
            "-e",
            r"
import assert from 'node:assert/strict';
import fs from 'node:fs';
import { bindingNames, numberForm } from './wasm/js/test/header_names.mjs';
const header = fs.readFileSync('capi/include/ricemath_agn.h', 'utf8');
const specs = new Set(fs.readdirSync('spec/functions').filter(n => n.endsWith('.yaml'))
    .map(n => n.slice(0, -5)));
assert(numberForm('bolometric_luminosity_constant_erg_s_f32', specs));
for (const suffix of ['_f32', '_ratio', '_i64']) {
    assert(numberForm('plain' + suffix, new Set(['plain'])));
    assert(!numberForm('orphan' + suffix, specs));
}
assert(!numberForm('plain_unknown', new Set(['plain'])));
const names = bindingNames(header);
assert(names.has('eddington_ratio'));
for (const suffix of ['_f32', '_ratio', '_i64']) {
    assert(!names.has('eddington_ratio' + suffix));
    assert(!names.has('eddington_ratio_with' + suffix));
    const orphan = 'orphan' + suffix;
    assert(bindingNames(`int32_t rm_agn_${orphan}(void);`).has(orphan));
}
assert(bindingNames('int32_t rm_agn_unknown(void);').has('unknown'));
assert(bindingNames('int32_t rm_agn_eddington_ratio_unknown(void);')
    .has('eddington_ratio_unknown'));
",
        ])
        .current_dir(root)
        .output()
        .expect("run JavaScript header coverage regression");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

// Given C-only forms, Excel defers paired names while orphan and unknown names remain errors.
#[test]
fn excel_coverage_defers_only_number_forms_with_plain_exports() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("excel/test/coverage.ts").is_file() {
        return;
    }
    let output = std::process::Command::new("node")
        .args([
            "--input-type=module",
            "-e",
            r"
import assert from 'node:assert/strict';
import { missing } from './excel/test/coverage.ts';
const declaration = name => `int32_t rm_agn_${name}(void);`;
for (const base of ['plain', 'plain_with']) {
    for (const suffix of ['_f32', '_ratio', '_i64']) {
        const form = base + suffix;
        const header = declaration(base) + declaration(form);
        assert.deepEqual(missing(header, new Set(['PLAIN']), ''), []);
        assert.deepEqual(missing(header, new Set(), ''), ['PLAIN']);
        assert.deepEqual(missing(declaration(form), new Set(['PLAIN']), ''),
            [form.toUpperCase()]);
    }
}
assert.deepEqual(missing(declaration('plain_unknown'), new Set(['PLAIN']), ''),
    ['PLAIN_UNKNOWN']);
",
        ])
        .current_dir(root)
        .output()
        .expect("run Excel header coverage regression");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
