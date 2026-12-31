# Build the Perl archive in scratch space and test the shipped files outside the repository.
set -eu
if command -v step >/dev/null 2>&1; then step "Perl: CPAN archive outside the repository"; fi
python3 -I tools/parts.py --write
python3 -I tools/gen_perl.py --check
cpan_target="${CARGO_TARGET_DIR:-target}"
case "$cpan_target" in /*) ;; *) cpan_target="$PWD/$cpan_target" ;; esac
cpan_library="$cpan_target/debug/libricemath_agn_capi.so"
test -s "$cpan_library"
cpan_scratch="$(mktemp -d)"
cp -R perl "$cpan_scratch/source"
(
    cd "$cpan_scratch/source"
    perl Makefile.PL
    distcheck_output="$(make distcheck 2>&1)"
    printf '%s\n' "$distcheck_output"
    if printf '%s\n' "$distcheck_output" | grep -E 'Not in MANIFEST|No such file|not found'; then
        echo "CPAN MANIFEST differs from distribution files" >&2
        exit 1
    fi
    make dist
)
mkdir -p "$cpan_scratch/unpacked"
tar -xzf "$cpan_scratch"/source/Math-RiceMath-Agn-*.tar.gz -C "$cpan_scratch/unpacked"
(
    cd "$cpan_scratch"/unpacked/Math-RiceMath-Agn-*
    perl Makefile.PL
    RICEMATH_CAPI_LIB="$cpan_library" make test
)
