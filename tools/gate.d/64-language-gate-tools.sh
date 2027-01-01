set -eu
tools_target="$PWD/target/language-gate-tools/bin"
mkdir -p "$tools_target"
for name in bash dirname readlink; do
    ln -sf "$(command -v "$name")" "$tools_target/$name"
done
failed=0
for entry in 'kotlin kotlinc' 'php php' 'swift swift' 'vb dotnet'; do
    set -- $entry
    script="$1/gate.sh"
    tool="$2"
    status=0
    output="$(PATH="$tools_target" bash "$script" 2>&1)" || status=$?
    if [ "$status" -ne 1 ] || ! printf '%s\n' "$output" | grep -Fx "MISSING TOOL: $tool" >/dev/null; then
        printf 'language gate tool check failed: %s (status %s)\n%s\n' "$script" "$status" "$output" >&2
        failed=1
    fi
done
if grep -nE 'S[K]IPPED' kotlin/gate.sh php/gate.sh swift/gate.sh vb/gate.sh; then
    echo 'language gate tool check found skipped behavior' >&2
    failed=1
fi
pipe_word='pipe''fail'
if grep -nE "^[[:space:]]*set[[:space:]].*${pipe_word}" tools/gate.d/[0-9][0-9]-*.sh; then
    echo 'language gate tool check found unsupported shell option' >&2
    failed=1
fi
if [ "$failed" -ne 0 ]; then exit 1; fi
echo 'language gate tools: missing-tool behavior verified'
