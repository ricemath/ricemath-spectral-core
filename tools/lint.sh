#!/bin/sh
# Lint of the languages other than Rust and Python: tools/lint.sh [--all | --list | LANGUAGE ...]
# With no argument it takes the languages whose folder has a change that no shared branch has. It builds nothing.
# A missing tool is an error. The gate runs it with --all.
set -u
cd "$(dirname "$0")/.." || exit 1
for place in "$HOME/.local/bin" "$HOME/.local/opt/gnatcheck/gate-bin" "$HOME/.local/rlang/bin" "$HOME/perl5/bin"; do
    PATH="$PATH:$place"
done
JS_TOOLS=${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}
PATH="$PATH:$JS_TOOLS/node_modules/.bin"
export PATH LC_ALL=C.UTF-8
JS=$JS_TOOLS/node_modules
OUT=$(mktemp -d) || exit 1
trap 'rm -rf "$OUT"' EXIT
COBOL_FORM=-free
LANGUAGES="capi wasm go ada r java csharp fortran cobol perl matlab excel"

# The files with a change: commits that only this branch and its own task branch have, and the working tree.
changed() {
    git log --format= --name-only HEAD --not --exclude='origin/task/*' --remotes=origin
    git diff --name-only HEAD
    git ls-files --others --exclude-standard
}

files() { # files FOLDER PATTERN...: the files of the repository below the folder
    folder=$1; shift
    for pattern in "$@"; do git ls-files -- "$folder/$pattern"; done | sort -u
}

need() { # need TOOL...: a missing tool is an error
    for tool in "$@"; do
        command -v "$tool" >/dev/null 2>&1 || { echo "lint: the tool $tool is not installed" >&2; return 1; }
    done
}

C_WARN="-Wall -Wextra -Wpedantic -Werror"
C_EXTRA="-Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla"

lint_capi() {
    need gcc g++ || return 1
    for c in $(files capi '*.c'); do
        # shellcheck disable=SC2086
        gcc -std=c99 $C_WARN $C_EXTRA -fanalyzer -I capi/include -c "$c" -o "$OUT/c.o" || return 1
    done
    for h in $(files capi 'include/*.h'); do
        # shellcheck disable=SC2086
        echo "#include \"$h\"" | gcc -std=c11 $C_WARN -fsyntax-only -I . -x c - || return 1
        # shellcheck disable=SC2086
        echo "#include \"$h\"" | g++ -std=c++11 $C_WARN -fsyntax-only -I . -x c++ - || return 1
    done
}

lint_wasm() {
    need node tsc || return 1
    for f in $(files wasm '*.js' '*.mjs'); do node --check "$f" || return 1; done
    if [ -n "$(files wasm 'js/*.js')" ]; then tsc -p tools/lint/tsconfig.lint.json || return 1; fi
}

lint_go() {
    need gofmt gofumpt goimports go staticcheck golangci-lint || return 1
    test -z "$(gofmt -l go | tee /dev/stderr)" || return 1
    for tool in gofumpt goimports; do
        test -z "$("$tool" -l go | tee /dev/stderr)" || return 1
    done
    export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=
    (cd go && staticcheck ./... && golangci-lint run ./...)
}

lint_ada() {
    need gnatcheck || return 1
    (cd ada && gnatcheck -P ricemath_spectral_core.gpr -rules -from=gnatcheck.rules)
}

lint_r() {
    need Rscript || return 1
    Rscript -e 'for (f in list.files("r", "[.]R$", recursive = TRUE, full.names = TRUE)) parse(f)' >/dev/null || return 1
    Rscript -e 'e <- new.env(); for (f in list.files("r/R", full.names = TRUE)) sys.source(f, e)
        x <- character(); codetools::checkUsageEnv(e, report = function(m) x <<- c(x, m), suppressLocalUnused = FALSE)
        x <- grep("no visible|C_", x, value = TRUE, invert = TRUE); cat(x, sep = ""); quit(status = length(x) > 0)'
}

lint_java() {
    need javac || return 1
    # shellcheck disable=SC2046
    javac --release 22 -proc:none -Xlint:all -Werror -d "$OUT/java" $(files java 'src/main/*.java') || return 1
    # shellcheck disable=SC2046
    javac --release 22 -proc:none -Xlint:all -Werror -cp "$OUT/java" -d "$OUT/java-test" $(files java 'src/test/*.java')
}

lint_csharp() {
    need dotnet || return 1
    DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 dotnet format whitespace csharp --folder --verify-no-changes
}

lint_fortran() { # a file waits until the modules that it uses exist
    need gfortran || return 1
    todo=$(files fortran 'src/*.f90')
    while [ -n "$todo" ]; do
        wait=
        for f in $todo; do
            gfortran -std=f2018 -ffree-line-length-none -Wall -Wextra -Werror -fsyntax-only -J "$OUT" -I "$OUT" "$f" 2>"$OUT/log" || wait="$wait $f"
        done
        [ "$wait" != " $todo" ] && [ "$(echo $wait)" != "$(echo $todo)" ] || { cat "$OUT/log" >&2; return 1; }
        todo=$wait
    done
}

lint_cobol() {
    need cobc || return 1
    books=$(files cobol '*.cpy' | sed 's|/[^/]*$||; s|^|-I |' | sort -u)
    for f in $(files cobol '*.cbl' '*.cob'); do
        # shellcheck disable=SC2086
        cobc -fsyntax-only -Wall $COBOL_FORM $books "$f" || return 1
    done
}

lint_perl() {
    need perl perlcritic podchecker || return 1
    PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"; export PERL5LIB
    perl_files=$(files perl '*.pm' '*.t' '*.pl' 'Makefile.PL')
    for f in $perl_files; do perl -Iperl/lib -c "$f" || return 1; done
    for f in $(files perl '*.pm'); do
        pc_out=$(podchecker -warnings -warnings "$f" 2>&1) || { echo "$pc_out" >&2; return 1; }
        if printf '%s\n' "$pc_out" | grep -Eq '^\*\*\* (ERROR|WARNING)'; then echo "$pc_out" >&2; return 1; fi
    done
    # shellcheck disable=SC2086
    perlcritic --profile perl/.perlcriticrc $perl_files
}

lint_matlab() {
    need mh_style mh_lint mh_metric || return 1
    mh_style matlab || return 1
    mh_lint matlab || return 1
    mh_metric --ci matlab
}

lint_excel() {
    need tsc eslint prettier || return 1
    tsc -p excel/tsconfig.json --noEmit || return 1
    [ -d "$JS/typescript-eslint" ] || { echo "lint: typescript-eslint is not installed under $JS_TOOLS" >&2; return 1; }
    eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests || return 1
    prettier --config excel/package.json --check excel
}

case "${1-}" in
    --all | --list) selected=$LANGUAGES ;;
    "") selected=$(changed | cut -d/ -f1 | sort -u) ;;
    *) selected=$* ;;
esac
for language in $LANGUAGES; do
    [ -d "$language" ] && printf '%s\n' $selected | grep -qx "$language" || continue
    if [ "${1-}" = --list ]; then echo "$language"; continue; fi
    (lint_"$language") >"$OUT/$language.txt" 2>&1 || { cat "$OUT/$language.txt"; echo "lint: $language has findings"; touch "$OUT/red"; }
    echo "lint: $language is done"
done
test ! -e "$OUT/red"
