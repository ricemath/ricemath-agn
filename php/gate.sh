#!/usr/bin/env bash
# Gate of the PHP package: generated files, the C library, php -l, the test programs and the example of the page.
# Usage: bash php/gate.sh   (from any folder; it works alone in a new clone)
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/.."

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || { echo "php: PHP 8.2 or later is needed, found $(php -r 'echo PHP_VERSION;')" >&2; exit 1; }
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || { echo "php: the extension ffi is not loaded" >&2; exit 1; }

python3 -I tools/gen_php.py --check

nice -n 10 cargo build --release --offline --locked -j 2 -p ricemath-agn-capi
lib="$PWD/target/release/libricemath_agn_capi.so"
test -f "$lib" || { echo "php: $lib was not built" >&2; exit 1; }

# The replay data is tests/data, read in place: the Java step of tools/gate.sh writes no data either.
mkdir -p target/php

while IFS= read -r file; do
    php -l "$file" >/dev/null
done < <(find php -name '*.php' | sort)

for test in coverage replay errors loader page; do
    RICEMATH_AGN_LIB="$lib" php -d ffi.enable=1 -d error_reporting=E_ALL -d display_errors=stderr "php/tests/$test.php"
done
echo "php: gate ok"
