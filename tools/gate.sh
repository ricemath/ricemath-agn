#!/bin/sh
# All checks are offline. Run from any directory.
set -eu
cd "$(dirname "$0")/.."
# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE sh -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
step() { printf '\n== %s\n' "$1"; }
export CARGO_NET_OFFLINE=true
export RUSTUP_AUTO_INSTALL=0
export RICEMATH_REPO_TESTS=1
export CLIPPY_CONF_DIR="$PWD/tools/lint"
export PATH="$HOME/.cargo/bin:$PATH"
python3 -I tools/check_core_snapshot.py --self-test
python3 -I tools/check_core_snapshot.py
python3 -I tools/check_spec_functions.py
python3 -I tools/check_exact_numbers.py --self-test
python3 -I tools/check_exact_numbers.py
python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "C library: generated header"
python3 -I tools/gen_capi.py --check
step "WebAssembly: generated JavaScript"
python3 -I tools/gen_wasm_js.py --check
step "Python: generated files"
python3 -I tools/gen_python.py --check
step "Python: generated user page"
python3 -I tools/gen_python_readme.py --check
step "R: generated files"
python3 -I tools/gen_r.py --check
step "Java: generated files"
python3 -I tools/gen_java.py --check
step "XLL: generated files"
python3 -I tools/gen_excel_xll.py --check
step "Fortran: generated files"
python3 -I tools/gen_fortran.py --check
step "Perl: generated files"
python3 -I tools/gen_perl.py --check
step "C#: generated files"
python3 -I tools/gen_csharp.py --check
step "Made files: notices"
python3 -I tools/third_party_notices.py --check
python3 -I tools/check_notice_copies.py

step "Excel: generated files"
python3 -I tools/gen_excel.py --check
step "COBOL: generated files"
python3 -I tools/gen_cobol.py --check
step "MATLAB: generated files"
python3 -I tools/gen_matlab.py --check
step "crate package: file list and size"
python3 -I - <<'EOF'
"""crates.io package: only the crate files, the required files, and a small archive."""
import os
import subprocess
import sys
import tarfile
import tempfile

ALLOWED = {"Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
           "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md",
           "CITATION.cff"}
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5000000
try:
    run = subprocess.run(["cargo", "package", "--list", "--allow-dirty", "--offline"],
                         capture_output=True, text=True)
except OSError as error:
    sys.exit(f"crates.io package: cargo package --list failed: {error}")
if run.returncode != 0:
    sys.exit("crates.io package: cargo package --list failed:\n" + run.stderr)
paths = [line.strip() for line in run.stdout.splitlines() if line.strip()]
bad = [p for p in paths if p not in ALLOWED and not p.startswith(("src/", "benches/", "tests/", "examples/"))]
if bad:
    sys.exit("crates.io package: path not allowed in the package: " + ", ".join(bad))
missing = [p for p in REQUIRED if p not in paths]
if missing:
    sys.exit("crates.io package: required file not in the package: " + ", ".join(missing))
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for p in paths:
            source = "Cargo.toml" if p == "Cargo.toml.orig" else p
            if os.path.isfile(source):
                tar.add(source, arcname=p)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
if size > LIMIT:
    sys.exit(f"crates.io package: archive is {size} bytes, more than {LIMIT}")
print(f"crates.io package: {len(paths)} files, {size} bytes")
EOF
step "crate package: cargo test in the unpacked package, with no python3, node or git"
python3 -I - <<'EOF'
"""Package test: unpack the one .crate file in a new folder and run its tests there."""
import glob
import os
import re
import shutil
import stat
import subprocess
import sys
import tarfile
import tempfile

root = os.getcwd()
patch = ["--config", 'patch.crates-io.ricemath-core.path="vendor/generated/num-core"']
run = subprocess.run(["cargo", "package", "--no-verify", "--allow-dirty", "--offline", *patch],
                     capture_output=True, text=True)
if run.returncode != 0:
    sys.exit("package test: cargo package failed:\n" + run.stderr)
crates = glob.glob(os.path.join(root, "target", "package", "ricemath-agn-*.crate"))
if len(crates) != 1:
    sys.exit(f"package test: expected exactly one .crate file, found {len(crates)}")
work = tempfile.mkdtemp(prefix="agn-package-test-")
try:
    unpacked = os.path.join(work, "unpacked")
    bin_dir = os.path.join(work, "bin")
    os.makedirs(unpacked)
    os.makedirs(bin_dir)
    with tarfile.open(crates[0], "r:gz") as tar:
        tar.extractall(unpacked, filter="data")
    folders = glob.glob(os.path.join(unpacked, "ricemath-agn-*"))
    if len(folders) != 1:
        sys.exit("package test: the .crate file has no single top folder")
    pkg = folders[0]
    shutil.copytree(os.path.join(root, "vendor", "generated", "num-core"),
                    os.path.join(pkg, "vendor", "generated", "num-core"))
    for name in ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar"):
        found = shutil.which(name)
        if found is None:
            sys.exit(f"package test: missing tool: {name}")
        os.symlink(found, os.path.join(bin_dir, name))
    for name in ("python3", "node", "git"):
        script = os.path.join(bin_dir, name)
        with open(script, "w") as handle:
            handle.write(f"#!/bin/sh\necho '{name} is not available in the package test' >&2\nexit 127\n")
        os.chmod(script, os.stat(script).st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)
    env = dict(os.environ)
    env["PATH"] = bin_dir
    env["CARGO_TARGET_DIR"] = os.path.join(root, "target", "package-test")
    # The unpacked folder is new each time and tests read it through env!; do not reuse old builds of the crate.
    subprocess.run(["cargo", "clean", "--offline", "-p", "ricemath-agn", *patch], cwd=pkg, env=env,
                   capture_output=True, text=True)
    test = subprocess.run(["cargo", "test", "--offline", "-j", "2", *patch], cwd=pkg, env=env,
                          capture_output=True, text=True)
    if test.returncode != 0:
        print(test.stdout)
        print(test.stderr)
        sys.exit("package test: cargo test failed in the unpacked package")
    total = sum(int(n) for n in re.findall(r"test result: ok\. (\d+) passed", test.stdout))
    print(f"package test: {total} tests passed in the unpacked package")
    if total == 0:
        sys.exit("package test: no test ran")
finally:
    shutil.rmtree(work, ignore_errors=True)
EOF
step "Format: cargo fmt"
nice -n 10 cargo fmt --all --check
step "Lint standard v1: tables, unsafe policy, exceptions, ruff"
python3 -I tools/lint/check_lints.py
if ! command -v ruff >/dev/null 2>&1; then
    echo "gate: missing tool: ruff" >&2
    exit 1
fi
ruff check --no-cache --config tools/lint/ruff-baseline.toml tools tests
step "cargo clippy: workspace and simd"
nice -n 10 cargo clippy --offline --locked -j 2 --workspace --all-targets -- -D warnings
nice -n 10 cargo clippy --offline --locked -j 2 -p ricemath-agn --all-targets --features simd -- -D warnings
step "Validation report: each public function is in the report or in the gaps, files current"
mkdir -p target
nice -n 10 cargo run -j 2 --offline --locked -q --example validation_diff > target/validation_diffs.txt
python3 -I tools/validation_report.py --diffs target/validation_diffs.txt --check
step "cargo test: workspace and simd"
nice -n 10 cargo test --offline --locked -j 2 --workspace
nice -n 10 cargo test --offline --locked -j 2 -p ricemath-agn --features simd
step "no_std: build without default features"
nice -n 10 cargo build --offline --locked -j 2 --no-default-features
step "Microcontroller: the library builds without the standard library"
if ! rustup target list --installed | grep -qx thumbv7em-none-eabihf; then
    echo "gate: missing Rust target: thumbv7em-none-eabihf" >&2
    exit 1
fi
nice -n 10 cargo build --offline --locked -j 2 -p ricemath-agn --no-default-features --target thumbv7em-none-eabihf
nice -n 10 cargo build --offline --locked -j 2 -p ricemath-agn --no-default-features --features simd --target thumbv7em-none-eabihf
step "ARM64 (NEON): tools, clippy and batch tests under the emulator"
qemu_bin=""
for candidate in qemu-aarch64 qemu-aarch64-static; do
    if command -v "$candidate" >/dev/null 2>&1; then
        qemu_bin="$candidate"
        break
    fi
done
if [ -z "$qemu_bin" ]; then
    echo "gate: missing tool: qemu-aarch64 (or qemu-aarch64-static)" >&2
    exit 1
fi
if ! command -v aarch64-linux-gnu-gcc >/dev/null 2>&1; then
    echo "gate: missing tool: aarch64-linux-gnu-gcc (the aarch64 cross compiler)" >&2
    exit 1
fi
if ! rustup target list --installed 2>/dev/null | grep -qx aarch64-unknown-linux-gnu; then
    echo "gate: missing Rust target: aarch64-unknown-linux-gnu (rustup target add aarch64-unknown-linux-gnu)" >&2
    exit 1
fi
nice -n 10 cargo clippy --offline --locked -j 2 -p ricemath-agn --all-targets --features simd \
    --target aarch64-unknown-linux-gnu -- -D warnings
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="$qemu_bin -L /usr/aarch64-linux-gnu" \
    nice -n 10 cargo test --offline --locked -j 2 -p ricemath-agn --features simd \
    --target aarch64-unknown-linux-gnu --release --test batch
step "cargo doc: workspace"
RUSTDOCFLAGS="-D warnings" nice -n 10 cargo doc --offline --locked -j 2 --workspace --no-deps
step "C library: smoke.c as C99"
nice -n 10 cargo build --offline --locked -j 2 -p ricemath-agn-capi
target_dir="${CARGO_TARGET_DIR:-target}"
smoke_dir="$(mktemp -d)"
trap 'rm -rf "$smoke_dir"' EXIT
cc -std=c99 -Wall -Wextra -Wpedantic -Werror -Icapi/include capi/tests/smoke.c \
    "$target_dir/debug/libricemath_agn_capi.a" -lm -ldl -lpthread -o "$smoke_dir/smoke"
"$smoke_dir/smoke"
step "C library: the example of docs/c-api.md, output compared"
cc -std=c99 -Wall -Wextra -Wpedantic -Werror -Icapi/include capi/examples/batch.c \
    "$target_dir/debug/libricemath_agn_capi.a" -lm -ldl -lpthread -o "$smoke_dir/batch_example"
"$smoke_dir/batch_example" > "$smoke_dir/batch_example.out"
diff "$smoke_dir/batch_example.out" capi/examples/batch.expected
step "Python: package pyrmathagn, the type of each public name is complete"
if ! command -v pyright >/dev/null 2>&1; then
    echo "gate stopped: pyright is not installed (needed for pyright --verifytypes pyrmathagn)" >&2
    exit 1
fi
PYTHONPATH=python pyright --verifytypes pyrmathagn --ignoreexternal
step "Python: package pyrmathagn, tests against the built C library"
cp "$target_dir/debug/libricemath_agn_capi.so" python/pyrmathagn/_lib/
python3 -I -m unittest discover -s python/tests
step "C library: feature simd gives the same bits"
nice -n 10 cargo test --offline --locked -j 2 -p ricemath-agn-capi --features simd --test batch
step "WebAssembly: build, host tests, Node replay with the bits of the Rust calls"
sh wasm/build.sh
if [ -n "$(git ls-files '*.wasm')" ]; then
    echo "gate: a .wasm file is tracked in git" >&2
    exit 1
fi
RM_AGN_BITS_OUT="$smoke_dir/rust_bits.tsv" \
    nice -n 10 cargo test --offline --locked -j 2 -p ricemath-agn-wasm
if ! command -v node >/dev/null 2>&1; then
    echo "gate: missing tool: node" >&2
    exit 1
fi
node wasm/tests/replay.mjs wasm/ricemath_agn.wasm "$smoke_dir/rust_bits.tsv"
step "R: package ricemathagn, install into a temporary library, testthat, replay with the Rust bits"
if ! command -v Rscript >/dev/null 2>&1; then
    echo "gate: missing tool: Rscript" >&2
    exit 1
fi
r_lib="$smoke_dir/rlib"
mkdir -p "$r_lib"
case "$target_dir" in /*) capi_dir="$target_dir/debug" ;; *) capi_dir="$PWD/$target_dir/debug" ;; esac
cp -R r "$smoke_dir/rsrc"
RMR_CAPI_DIR="$capi_dir" R CMD INSTALL --no-docs --library="$r_lib" "$smoke_dir/rsrc"
RMR_ROOT="$PWD" RMR_BITS_FILE="$smoke_dir/rust_bits.tsv" R_LIBS="$r_lib" Rscript -e \
    'library(testthat); library(ricemathagn); r <- as.data.frame(test_dir("r/tests/testthat", reporter = "summary", stop_on_failure = FALSE)); if (sum(r$failed) > 0 || any(r$error)) quit(status = 1)'
step "MATLAB: package ricemath.agn, build the MEX gateway, tests in GNU Octave, replay with the Rust bits"
if ! command -v octave >/dev/null 2>&1; then
    echo "gate: missing tool: octave" >&2
    exit 1
fi
if ! command -v mkoctfile >/dev/null 2>&1; then
    echo "gate: missing tool: mkoctfile" >&2
    exit 1
fi
mex_dir="$smoke_dir/mex"
mkdir -p "$mex_dir"
case "$target_dir" in /*) capi_abs="$target_dir/debug" ;; *) capi_abs="$PWD/$target_dir/debug" ;; esac
octave --no-gui --norc --eval "cd matlab; build_mex('$capi_abs', '$mex_dir')"
RMX_DIR="$mex_dir" RMR_BITS_FILE="$smoke_dir/rust_bits.tsv" octave --no-gui --norc --eval "cd matlab/tests; run_tests"
step "WebAssembly: JavaScript package @ricemath/agn, tsc strict, Node tests, example of the user page"
if ! command -v tsc >/dev/null 2>&1; then
    echo "gate: missing tool: tsc" >&2
    exit 1
fi
tsc -p wasm/js/tsconfig.json
node wasm/js/test/agn.test.mjs wasm/ricemath_agn.wasm
node wasm/js/test/readme.mjs wasm/ricemath_agn.wasm
step "Java: package com.ricemath.agn, strict javac, javadoc, replay, coverage, errors, threads, user page"
sh java/run_tests.sh "$capi_dir/libricemath_agn_capi.so"

step "XLL: host test with the reference data, example of the user page, Windows build, exports"
cc -std=c11 -Wall -Wextra -Wpedantic -Werror -D_POSIX_C_SOURCE=200809L -Icapi/include excel-xll/tests/host_test.c \
    excel-xll/src/core.c excel-xll/generated/dispatch.c "$target_dir/debug/libricemath_agn_capi.a" \
    -lm -ldl -lpthread -o "$smoke_dir/xll_host_test"
"$smoke_dir/xll_host_test" "$PWD"
"$smoke_dir/xll_host_test" readme excel-xll/README.md
sh excel-xll/build.sh
xll_exports="$(x86_64-w64-mingw32-objdump -p excel-xll/build/ricemath_agn.xll)"
for symbol in xlAutoOpen xlAutoClose xlAutoFree12 RMAGN_SETTINGS_DEFAULT RMAGN_SETTINGS_FROM_FILE RMAGN_SETTINGS_FROM_ENV \
    RMAGN_SETTINGS_SET_DEFAULT RMAGN_SETTINGS_YAML RMAGN_SETTINGS_DESCRIBE; do
    if ! printf '%s\n' "$xll_exports" | grep -qw "$symbol"; then
        echo "gate: the add-in does not export $symbol" >&2
        exit 1
    fi
done
tail -n +2 excel-xll/generated/registration.tsv | while IFS="$(printf '\t')" read -r proc types _args _name; do
    if ! printf '%s\n' "$xll_exports" | grep -qw "$proc"; then
        echo "gate: registration text names $proc, which the add-in does not export" >&2
        exit 1
    fi
    case "$types" in Q*) ;; *) echo "gate: bad registration type text for $proc" >&2; exit 1 ;; esac
done
step "Fortran: package ricemath_agn, fpm build (f2018, -Werror), replay tests, example of the user page"
for tool in gfortran fpm; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "gate: missing tool: $tool" >&2
        exit 1
    fi
done
case "$target_dir" in /*) fortran_capi="$target_dir/debug" ;; *) fortran_capi="$PWD/$target_dir/debug" ;; esac
fortran_flags="-std=f2018 -Wall -Wextra -Werror"
fortran_link="-L$fortran_capi -Wl,-rpath,$fortran_capi"
(cd fortran && RICEMATH_ROOT="$OLDPWD" fpm test --flag "$fortran_flags" --link-flag "$fortran_link")
(cd fortran && fpm run --example example --flag "$fortran_flags" --link-flag "$fortran_link" 2>/dev/null \
    | grep -v '^\[' > "$smoke_dir/fortran_example.out")
diff "$smoke_dir/fortran_example.out" fortran/examples/example.expected

step "Perl: distribution Math::RiceMath::Agn, perlcritic, perltidy, prove against the built C library"
if [ -d "$HOME/perl5/bin" ]; then
    PATH="$HOME/perl5/bin:$PATH"
    PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
    export PERL5LIB
fi
for tool in perl prove perlcritic perltidy; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "gate: missing tool: $tool" >&2
        exit 1
    fi
done
if ! perl -MFFI::Platypus -e 1 2>/dev/null; then
    echo "gate: missing Perl module: FFI::Platypus" >&2
    exit 1
fi
perl_files="perl/Makefile.PL perl/lib/Math/RiceMath/Agn.pm perl/lib/Math/RiceMath/Agn/Buffer.pm perl/lib/Math/RiceMath/Agn/Error.pm perl/lib/Math/RiceMath/Agn/Lib.pm perl/lib/Math/RiceMath/Agn/Settings.pm perl/lib/Math/RiceMath/Agn/Uncertain.pm perl/t/*.t perl/t/lib/Support.pm"
for f in $perl_files; do
    perltidy -pro=perl/.perltidyrc -st "$f" > "$smoke_dir/tidy.out"
    if ! diff -q "$smoke_dir/tidy.out" "$f" >/dev/null; then
        echo "gate: perltidy would change $f" >&2
        exit 1
    fi
done
perlcritic --profile perl/.perlcriticrc --quiet perl/lib perl/Makefile.PL
perlcritic --profile perl/.perlcriticrc --quiet --exclude Modules perl/t
case "$target_dir" in /*) capi_abs="$target_dir/debug" ;; *) capi_abs="$PWD/$target_dir/debug" ;; esac
(cd perl && RICEMATH_CAPI_LIB="$capi_abs/libricemath_agn_capi.so" prove -l t)

step "C#: assembly Ricemath.Agn, format, build with warnings as errors, replay, coverage, example of the user page"
if ! command -v dotnet >/dev/null 2>&1; then
    echo "gate: missing tool: dotnet" >&2
    exit 1
fi
(cd csharp && dotnet format Ricemath.Agn.csproj --verify-no-changes && dotnet format tests/Tests.csproj --verify-no-changes \
    && dotnet build tests/Tests.csproj --nologo -v q)
RICEMATH_AGN_CAPI_DIR="$capi_dir" dotnet csharp/tests/bin/Debug/net10.0/Ricemath.Agn.Tests.dll

step "Excel: (Office.js) package, tsc strict, Node tests, coverage of the header, example of the user page"
if ! command -v node >/dev/null 2>&1; then
    echo "gate: missing tool: node" >&2
    exit 1
fi
if ! command -v tsc >/dev/null 2>&1; then
    echo "gate: missing tool: tsc" >&2
    exit 1
fi
tsc -p excel/tsconfig.json
node excel/test/excel.test.ts wasm/ricemath_agn.wasm
node excel/test/readme.ts wasm/ricemath_agn.wasm
step "COBOL: package, GnuCOBOL tests (-Wall), replay, invalid inputs, settings cases, example of the user page"
if ! command -v cobc >/dev/null 2>&1; then
    echo "gate: missing tool: cobc (GnuCOBOL)" >&2
    exit 1
fi
cobol_dir="$smoke_dir/cobol"
mkdir -p "$cobol_dir"
cc -c -std=c99 -Wall -Wextra -Werror -Icapi/include cobol/support/rm_agn_cobol_support.c -o "$cobol_dir/support.o"
cc -c -std=c99 -Wall -Wextra -Werror -Icapi/include cobol/generated/rm_agn_cobol_shim.c -o "$cobol_dir/shim.o"
cobol_build() {
    cobc -x -free -Wall -fstatic-call -I cobol/copy -I cobol/generated "$1" \
        "$cobol_dir/support.o" "$cobol_dir/shim.o" "$target_dir/debug/libricemath_agn_capi.a" \
        -lm -ldl -lpthread -o "$2"
}
for cobol_test in replay invalid settings uncertain; do
    cobol_build "cobol/tests/$cobol_test.cob" "$cobol_dir/$cobol_test"
    "$cobol_dir/$cobol_test"
done
cobol_build cobol/examples/example.cob "$cobol_dir/example"
"$cobol_dir/example" > "$cobol_dir/example.out"
diff "$cobol_dir/example.out" cobol/examples/example.expected
step "Made files: register of sources and methods"
python3 -I tools/bibliography.py --check
step "Go: library, generated files agree with spec/, gofmt, go vet, golangci-lint, go test -race"
python3 -I tools/gen_go.py --check
python3 -I tools/gen_go_readme.py --check
for tool in go gofmt golangci-lint; do
    if ! command -v "$tool" >/dev/null 2>&1; then
        echo "gate: missing tool: $tool" >&2
        exit 1
    fi
done
unformatted="$(gofmt -l go)"
if [ -n "$unformatted" ]; then
    echo "gate: gofmt differs: $unformatted" >&2
    exit 1
fi
(cd go && go vet ./... && golangci-lint run --config .golangci.yml ./... && go test -race -count=1 ./... && go test -race -count=1 -run 'TestReadme|TestPagesNameGo|TestCoverage' .)
step "Ada: library, generated tables, build with warnings as errors, AUnit tests"
sh ada/gate.sh
step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi
step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi
step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi
step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi
# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
step "Made files: user pages, language line, footer, release notes"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py
printf '\nGATE GREEN\n'
