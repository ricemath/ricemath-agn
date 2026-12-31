#!/bin/sh
# Lint of the languages other than Rust and Python: tools/lint.sh [--all | --list | LANGUAGE ...]
# With no argument it takes the languages whose folder has a change that no shared branch has. It builds nothing.
# A missing tool is an error. The gate runs it with --all.
set -u
cd "$(dirname "$0")/.." || exit 1
for place in "$HOME/.local/bin" "$HOME/.local/opt/gnatcheck/gate-bin" "$HOME/.local/rlang/bin" "$HOME/perl5/bin"; do
    PATH="$PATH:$place"
done
export PATH LC_ALL=C.UTF-8
JS=${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}/node_modules
OUT=$(mktemp -d) || exit 1
trap 'rm -rf "$OUT"' EXIT
COBOL_FORM=-free
LANGUAGES="capi wasm go ada r java csharp fortran cobol perl matlab excel excel-xll kotlin php swift vb"

# The files with a change: commits that only this branch and its own task branch have, and the working tree.
changed() {
    git log --format= --name-only HEAD --not --exclude='origin/task/*' --remotes=origin
    git diff --name-only HEAD
    git ls-files --others --exclude-standard
}

files() { # files FOLDER PATTERN...: tracked and new files below the folder
    folder=$1; shift
    for pattern in "$@"; do git ls-files --cached --others --exclude-standard -- "$folder/$pattern"; done | sort -u
}

lint_capi() {
    for c in $(files capi '*.c'); do
        cc -std=c11 -c -o "$OUT/c.o" -Wall -Wextra -Wpedantic -Werror -Wshadow -Wstrict-prototypes -Wvla -Icapi/include -Icapi/tests "$c" || return 1
    done
    for h in $(files capi 'include/*.h'); do
        cc -std=c11 -fsyntax-only -Wall -Wextra -Wpedantic -Werror -x c "$h" || return 1
        c++ -std=c++11 -fsyntax-only -Wall -Wextra -Wpedantic -Werror -x c++ "$h" || return 1
    done
}

type_check() { # each TypeScript project below the folder
    for p in $(files "$1" 'tsconfig*.json' '*/tsconfig*.json'); do tsc -p "$p" || return 1; done
}

lint_wasm() {
    for f in $(files wasm '*.js' '*.mjs'); do node --check "$f" || return 1; done
    type_check wasm
}

lint_go() {
    unformatted=$(gofmt -l go) || return 1
    if [ -n "$unformatted" ]; then
        echo "gate: gofmt differs: $unformatted" >&2
        return 1
    fi
    (cd go && go vet ./... && golangci-lint run --config .golangci.yml ./...)
}

lint_ada() {
    # Alire's project config is generated only during a build. Lint sources directly
    # in a temporary project so this check also works before the first build.
    cat > "$OUT/lint.gpr" <<RULES
with "aunit";
project Lint is
    for Source_Dirs use ("$PWD/ada/src", "$PWD/ada/examples", "$PWD/ada/tests", "$PWD/ada/tests/src");
    for Object_Dir use "$OUT";
end Lint;
RULES
    GPR_PROJECT_PATH="/usr/share/gpr${GPR_PROJECT_PATH:+:$GPR_PROJECT_PATH}" gnatcheck -P "$OUT/lint.gpr" -U -j2 -rules -from="$PWD/ada/gnatcheck.rules"
}

lint_r() {
    Rscript -e 'for (f in list.files("r", "[.]R$", recursive = TRUE, full.names = TRUE)) parse(f)' >/dev/null || return 1
    Rscript -e 'e <- new.env(); for (f in list.files("r/R", full.names = TRUE)) sys.source(f, e)
        x <- character(); codetools::checkUsageEnv(e, report = function(m) x <<- c(x, m), suppressLocalUnused = FALSE)
        x <- grep("no visible|C_", x, value = TRUE, invert = TRUE); cat(x, sep = ""); quit(status = length(x) > 0)'
}

lint_java() {
    # shellcheck disable=SC2046
    javac --release 22 -Xlint:all -Werror -d "$OUT/java" $(files java 'src/*.java' 'generated/*.java') || return 1
    javadoc -quiet -Xdoclint:all -Werror -d "$OUT/java-doc" -sourcepath java/src:java/generated com.ricemath.agn || return 1
    # shellcheck disable=SC2046
    javac --release 22 -Xlint:all,-processing -Werror -cp "$OUT/java" -d "$OUT/java-test" $(files java 'test/*.java')
}

lint_csharp() {
    (cd csharp && dotnet format Ricemath.Agn.csproj --verify-no-changes && dotnet format tests/Tests.csproj --verify-no-changes)
}

lint_fortran() { # a file waits until the modules that it uses exist
    todo=$(files fortran 'src/*.f90')
    while [ -n "$todo" ]; do
        wait=
        for f in $todo; do
            gfortran -std=f2018 -ffree-line-length-none -Wall -Wextra -Werror -fsyntax-only -J "$OUT" -I "$OUT" "$f" 2>"$OUT/diagnostics" || wait="$wait $f"
        done
        [ "$wait" != " $todo" ] && [ "$(echo $wait)" != "$(echo $todo)" ] || { cat "$OUT/diagnostics" >&2; return 1; }
        todo=$wait
    done
}

lint_cobol() {
    books=$(files cobol '*.cpy' | sed 's|/[^/]*$||; s|^|-I |' | sort -u)
    for f in $(files cobol '*.cbl' '*.cob'); do
        cobc -fsyntax-only -Wall $COBOL_FORM $books "$f" || return 1
    done
}

lint_perl() {
    if [ -d "$HOME/perl5/bin" ]; then
        PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
        export PERL5LIB
    fi
perl_files="perl/Makefile.PL perl/lib/Math/RiceMath/Agn.pm perl/lib/Math/RiceMath/Agn/Buffer.pm perl/lib/Math/RiceMath/Agn/Error.pm perl/lib/Math/RiceMath/Agn/Lib.pm perl/lib/Math/RiceMath/Agn/Settings.pm perl/lib/Math/RiceMath/Agn/Uncertain.pm perl/t/*.t perl/t/lib/Support.pm"
for f in $perl_files; do
    perltidy -pro=perl/.perltidyrc -st "$f" > "$OUT/tidy.out" || return 1
    if ! diff -q "$OUT/tidy.out" "$f" >/dev/null; then
        echo "gate: perltidy would change $f" >&2
        exit 1
    fi
done
perlcritic --profile perl/.perlcriticrc --quiet perl/lib perl/Makefile.PL || return 1
perlcritic --profile perl/.perlcriticrc --quiet --exclude Modules perl/t || return 1
    # shellcheck disable=SC2046
    podchecker $(files perl 'lib/*.pm')
}

lint_matlab() {
    mh_lint --brief matlab || return 1
    [ ! -e matlab/miss_hit.cfg ] || mh_style --brief matlab
}

lint_excel() {
    type_check excel || return 1
    if [ -f excel/.eslintrc.json ]; then
        ESLINT_USE_FLAT_CONFIG=false node "$JS/eslint/bin/eslint.js" --no-eslintrc -c excel/.eslintrc.json 'excel/tests/*.mjs'
    elif [ -f excel/eslint.config.js ]; then
        (cd excel && node "$JS/eslint/bin/eslint.js" .)
    elif [ -f excel/eslint.config.mjs ]; then
        (cd excel && node "$JS/eslint/bin/eslint.js" .)
    fi
}

lint_xll() {
    for c in $(files excel-xll 'src/core.c' 'generated/dispatch.c' 'tests/*.c'); do
        cc -std=c11 -fsyntax-only -Wall -Wextra -Wpedantic -Werror -D_POSIX_C_SOURCE=200809L -Icapi/include "$c" || return 1
    done
    for c in $(files excel-xll 'src/*.c' 'generated/*.c'); do
        x86_64-w64-mingw32-gcc -std=c11 -O2 -Wall -Wextra -Werror -fsyntax-only -Icapi/include "$c" || return 1
    done
}

lint_kotlin() {
    # In --all, Java has already checked these sources and produced these classes.
    [ -d "$OUT/java" ] || lint_java || return 1
    kotlinc -Werror -jvm-target 22 -cp "$OUT/java" -d "$OUT/kotlin" kotlin/src/main/kotlin/com/ricemath/agn/kotlin/*.kt || return 1
    kotlinc -Werror -jvm-target 22 -cp "$OUT/java:$OUT/kotlin" -d "$OUT/kotlin-test" kotlin/src/test/kotlin/*.kt
}

lint_php() {
    for f in $(files php '*.php'); do php -l "$f" >/dev/null || return 1; done
}

lint_swift() {
    for f in $(files swift '*.swift'); do swiftc -frontend -parse "$f" || return 1; done
}

lint_vb() {
    dotnet format whitespace vb --folder --verify-no-changes
}

case "${1-}" in
    --all | --list) selected=$LANGUAGES ;;
    "") selected=$(changed | cut -d/ -f1 | sort -u) ;;
    *) selected=$* ;;
esac
for language in $LANGUAGES; do
    [ -d "$language" ] && printf '%s\n' $selected | grep -qx "$language" || continue
    if [ "${1-}" = --list ]; then echo "$language"; continue; fi
    check=$language
    [ "$language" != excel-xll ] || check=xll
    (lint_"$check") >"$OUT/$language.txt" 2>&1 || { cat "$OUT/$language.txt"; echo "lint: $language has findings"; touch "$OUT/red"; }
    echo "lint: $language is done"
done
test ! -e "$OUT/red"
