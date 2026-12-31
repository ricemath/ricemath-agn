# npm package @ricemath/agn: build the files of the package, pack, install the archive, call init() with no argument.
step "npm: package @ricemath/agn from the archive (init with no argument, files of the archive)"
sh wasm/build-npm.sh
if [ -n "$(git ls-files '*.wasm')" ]; then
    echo "gate: a .wasm file is tracked in git" >&2
    exit 1
fi
npm_bits="$(mktemp)"
RM_AGN_BITS_OUT="$npm_bits" nice -n 10 cargo test --offline --locked -j 2 -p ricemath-agn-wasm
RICEMATH_AGN_RESULTS="$npm_bits" node --test wasm/tests/package.mjs
rm -f "$npm_bits"
