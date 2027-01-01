#!/bin/sh
# Ada library ricemath_agn: the generated tables agree with spec/, the library builds with all
# warnings as errors, and the AUnit tests run. A missing required tool is an error, never a skip.
set -eu
for tool in alr gnat python3; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "gate: missing tool: $tool" >&2
        exit 1
    fi
done
cd "$(dirname "$0")/.."
sh ada/tests/missing_tool.sh
tmp_dir="$(mktemp -d)"
trap 'rm -rf "$tmp_dir"' EXIT
echo "== Ada: the generator writes the same tables twice, and they agree with ada/src"
python3 -I tools/gen_ada.py --out "$tmp_dir/first.ads"
python3 -I tools/gen_ada.py --out "$tmp_dir/second.ads"
cmp "$tmp_dir/first.ads" "$tmp_dir/second.ads"
python3 -I tools/gen_ada.py --check
python3 -I tools/gen_ada_forms.py --check
echo "== Ada: build ricemath_agn (warnings are errors)"
(cd ada && nice -n 10 alr -n --no-tty build)
echo "== Ada: AUnit tests"
(cd ada/tests && nice -n 10 alr -n --no-tty build && ./bin/test_settings && ./bin/test_replay && ./bin/test_replay_forms && ./bin/test_replay_lf_outflow && ./bin/test_replay_rest && ./bin/test_replay_virial && ./bin/test_coverage && ./bin/test_replay_batch)
echo "== Ada: the example of ada/README.md gives the output on the page"
mkdir -p "$tmp_dir/example"
nice -n 10 gnatmake -q -D "$tmp_dir/example" -o "$tmp_dir/example/example" -gnat2022 -Iada/src ada/examples/example.adb
"$tmp_dir/example/example" > "$tmp_dir/example/actual.txt"
awk '/^Output:$/ {o=1; next} o && /^```text$/ {r=1; next} r && /^```$/ {exit} r {print}' ada/README.md > "$tmp_dir/example/expected.txt"
test -s "$tmp_dir/example/expected.txt"
cmp "$tmp_dir/example/actual.txt" "$tmp_dir/example/expected.txt"
grep -q '<!-- user-page -->' ada/README.md
for h in Install Example Errors Uncertainty Settings Functions "Release notes"; do
    grep -q "^## $h\$" ada/README.md || { echo "ada/README.md: missing section $h" >&2; exit 1; }
done
if grep -Ei 'crates\.io|alire index|in the registry|available on alire|task AGN|open work' ada/README.md; then
    echo "ada/README.md: forbidden text" >&2
    exit 1
fi
