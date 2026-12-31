#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$HOME/.local/rlang/bin:$PATH"
[ -d "$HOME/.local/opt/gnatcheck/gate-bin" ] && export PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"
cd "$(dirname "$0")/.."
# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi
# All tools, checked first: a run fails in its first seconds and names every missing tool.
# shellcheck source=tools/gate_tools.sh
. tools/gate_tools.sh
require_tools cargo rustc rustup python3 node gcc cc cobc javac java javadoc dotnet go Rscript R \
  perl podchecker perlcritic perltidy prove ruff mypy tsc clang-tidy cppcheck gfortran fpm gprbuild \
  gnat gnatformat gnatcheck gnatprove wine mkoctfile octave mh_style mh_lint mh_metric pkg-config || exit 1
for target in wasm32-unknown-unknown thumbv7em-none-eabihf; do
  rustup target list --installed 2>/dev/null | grep -qx "$target" || { echo "MISSING TOOL: rust target $target" >&2; exit 1; }
done
PWD_GATE="$PWD"
export CARGO_NET_OFFLINE=true
export RICEMATH_REPO_TESTS=1
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "bibliography register"
python3 -I tools/bibliography.py --check

step "third-party notices: NOTICE has the licence texts of the compiled crates, and its copy in go/ is equal"
python3 -I tools/third_party_notices.py --check
cmp NOTICE go/NOTICE

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

have() { command -v "$1" >/dev/null 2>&1 || { echo "MISSING TOOL: $1" >&2; exit 1; }; }
step "Lint of the other languages (tools/lint.sh)"
sh tools/lint.sh --all
step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "C lint: no C files in this repository"
elif have gcc; then
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  python3 -I tools/gen_capi.py --check
  gcc -std=c99 $C_INC capi/tests/example.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/capi-example
  target/release/capi-example | python3 -I tools/gen_capi.py --example
  if have clang-tidy; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC; fi
  if have cppcheck; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES; fi
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "JavaScript lint: no JavaScript files in this repository"; fi
for f in $JS_FILES; do if have node; then node --check "$f"; fi; done
step "wasm package: build, JavaScript types, fixtures under Node"
if rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
  cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-spectral-core-wasm
  W=target/wasm32-unknown-unknown/release/ricemath_spectral_core_wasm.wasm
  cp "$W" wasm/js/spectral_core.wasm
  cp NOTICE wasm/js/NOTICE
  cmp NOTICE wasm/js/NOTICE
  if have node; then
    node wasm/js/test.mjs "$W"
    node --test wasm/tests/package.mjs
  fi
else
  echo "MISSING TOOL: rust target wasm32-unknown-unknown" >&2; exit 1
fi
step "COBOL binding: GnuCOBOL 3 or later, copybooks, fixtures and C results"
if ! command -v cobc >/dev/null 2>&1; then
  echo "ERROR: cobc (GnuCOBOL 3 or later) is required"
  exit 1
fi
cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
bash cobol/test.sh
step "Python package: build the C library, lint, run the tests"
if have python3; then
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  if have ruff; then ruff check python; fi
  if ! have mypy; then echo "FAILED: mypy is not installed; the Python type check is required"; exit 1; fi
  mypy --config-file python/pyproject.toml python/pyrmathspectralcore
  bash python/test.sh
  step "Python wheel: the licence files and NOTICE of the wheel equal the root files"
  if python3 -c 'import setuptools, wheel' >/dev/null 2>&1; then
    cp LICENSE-MIT LICENSE-APACHE NOTICE python/
    rm -rf target/notice-wheel
    python3 -m pip wheel --no-deps --no-build-isolation -q -w target/notice-wheel ./python
    python3 -I - target/notice-wheel LICENSE-MIT LICENSE-APACHE NOTICE <<'PYEOF'
import glob, sys, zipfile
from pathlib import Path
wheels = glob.glob(sys.argv[1] + "/*.whl")
if len(wheels) != 1:
    sys.exit("expected exactly one wheel, found %d" % len(wheels))
with zipfile.ZipFile(wheels[0]) as z:
    names = z.namelist()
    for name in sys.argv[2:]:
        found = [n for n in names if n.endswith("/licenses/" + name)]
        if len(found) != 1:
            sys.exit("the wheel has no licence file " + name)
        if z.read(found[0]) != Path(name).read_bytes():
            sys.exit("the wheel copy of " + name + " differs from the root file")
print("wheel licence files equal the root files")
PYEOF
  else
    echo "MISSING TOOL: python3 module setuptools or wheel" >&2; exit 1
  fi
fi
step "R package: build the C library, install the package, run the testthat tests"
if have Rscript && have R && Rscript -e 'quit(status = !requireNamespace("testthat", quietly = TRUE))' >/dev/null 2>&1; then
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  bash r/test.sh
else
  echo "MISSING TOOL: Rscript, R or R package testthat" >&2; exit 1
fi
step "Java package: javac -Xlint:all -Werror, tests, javadoc -Xdoclint:all"
if have javac && have java && have javadoc; then
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  bash java/test.sh
else
  echo "STOP: javac, java and javadoc (JDK 22 or later) are required for the Java package; install a JDK" >&2
  exit 1
fi
step "C# package: dotnet build, dotnet format, console tests"
if have dotnet; then
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  bash csharp/test.sh
else
  echo "STOP: dotnet (.NET SDK 10 or later) is required for the C# package; install the SDK" >&2
  exit 1
fi
step "C# package: dotnet pack, then the replay against the package only"
if have dotnet; then
  cargo build --offline --locked $J --release -p ricemath-spectral-core-capi
  bash csharp/pack-test.sh  # the wrapper runs bash csharp/pack.sh
else
  echo "MISSING TOOL: dotnet" >&2; exit 1
fi
step "Python lint v1"
if have ruff; then ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort); fi
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "package test: the crate package as a user gets it, with no python3, node or git"
pkgroot="$PWD"
pkgtmp="$(mktemp -d)"
pkgbin="$pkgtmp/bin"
mkdir -p "$pkgbin" "$pkgtmp/unpacked"
for tool in cargo rustc cc gcc ld as ar; do
  found="$(command -v "$tool" 2>/dev/null || true)"
  [ -n "$found" ] && ln -s "$found" "$pkgbin/$tool"
done
for tool in python3 node git; do
  printf '#!/bin/sh\necho "%s is not available in the package test" >&2\nexit 127\n' "$tool" >"$pkgbin/$tool"
  chmod +x "$pkgbin/$tool"
done
cargo package --no-verify --allow-dirty --offline --config "patch.crates-io.ricemath-core.path='$pkgroot/vendor/generated/num-core'"
python3 -I - "$pkgtmp/unpacked" <<'PY'
import glob, sys, tarfile
from pathlib import Path

# Stop workspace discovery before it can reach the checkout above TMPDIR.
Path(sys.argv[1], "Cargo.toml").write_text('[workspace]\nmembers = ["*"]\nresolver = "3"\n')
crates = glob.glob("target/package/ricemath-spectral-core-*.crate")
if len(crates) != 1:
    sys.exit("expected exactly one .crate file, found %d" % len(crates))
with tarfile.open(crates[0]) as t:
    t.extractall(sys.argv[1], filter="data")
PY
pkgdirs=("$pkgtmp"/unpacked/ricemath-spectral-core-*)
# Use a fresh target: archive timestamps can make a prior test binary look current.
if ! pkgout="$(cd "${pkgdirs[0]}" && PATH="$pkgbin" RICEMATH_REPO_TESTS=0 CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}" RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}" CARGO_TARGET_DIR="$pkgtmp/target" cargo test --offline --config "patch.crates-io.ricemath-core.path='$pkgroot/vendor/generated/num-core'" 2>&1)"; then
  printf '%s\n' "$pkgout"
  rm -rf "$pkgtmp"
  echo "package test failed" >&2
  exit 1
fi
pkgsum="$(printf '%s\n' "$pkgout" | python3 -I -c '
import re, sys
print(sum(int(n) for n in re.findall(r"test result: ok\. (\d+) passed", sys.stdin.read())))
')"
rm -rf "$pkgtmp"
echo "package test: $pkgsum tests passed"
if [ "$pkgsum" -eq 0 ]; then echo "package test ran 0 tests" >&2; exit 1; fi

step "validation report: made again and equal to docs/validation-report.json"
cargo run --offline --locked $J --quiet --example validation_report -- target/validation-report.json
cmp docs/validation-report.json target/validation-report.json

step "spec files: one for each public function (standard-library check)"
python3 -I tools/check_specs.py

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
if rustup target list --installed 2>/dev/null | grep -qx thumbv7em-none-eabihf; then
  cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf
else
  echo "MISSING TOOL: rust target thumbv7em-none-eabihf" >&2; exit 1
fi

JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"; PATH="$JS_TOOLS/node_modules/.bin:$PATH"
need() { command -v "$1" >/dev/null 2>&1 || { echo "STOP: $1 is required for the Excel add-in; install it under $JS_TOOLS" >&2; exit 1; }; }
step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then need node; node excel/tools/addin.mjs functions-json --check; else echo "Excel: no excel/tools/addin.mjs in this repository"; fi
step "Excel: tsc --strict --noEmit"
need tsc
tsc -p excel/tsconfig.json --noEmit
if [ -d "$JS_TOOLS/node_modules/@types/node" ]; then
  tsc --noEmit --target es2022 --module nodenext --moduleResolution nodenext --strict --erasableSyntaxOnly --allowImportingTsExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --skipLibCheck --types node --typeRoots "$JS_TOOLS/node_modules/@types" $(find excel/tests -name '*.ts' | sort)
fi
step "Excel: eslint (typescript-eslint strict) and prettier --check"
need eslint
need prettier
[ -d "$JS_TOOLS/node_modules/typescript-eslint" ] || { echo "STOP: typescript-eslint is required; install it under $JS_TOOLS" >&2; exit 1; }
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel
if grep -rnE 'eslint-disable' excel --include='*.ts' --include='*.mjs' | grep -vE 'eslint-disable-next-line [@a-z/-]+ -- .+'; then
  echo "FAIL: an eslint-disable comment needs a rule and ' -- <reason>'" >&2
  exit 1
fi
step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then need node; node excel/tools/addin.mjs check-manifest; else echo "Excel: no excel/manifest.xml in this repository"; fi
step "Excel: custom functions under Node over the wasm module"
need node
if [ -f target/wasm32-unknown-unknown/release/ricemath_spectral_core_wasm.wasm ]; then
  RICEMATH_SPECTRAL_CORE_WASM="$PWD/target/wasm32-unknown-unknown/release/ricemath_spectral_core_wasm.wasm" node --experimental-strip-types --test excel/tests/*.test.ts
else
  echo "STOP: the wasm file of the wasm step is missing; the Excel tests need it" >&2
  exit 1
fi
step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then need tsc; node excel/tools/addin.mjs build target/excel/dist; else echo "Excel: no excel/tools/addin.mjs in this repository"; fi

export PATH="$PATH:$HOME/.local/go/bin:$HOME/.local/bin:$HOME/go/bin"
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=
have_go() { command -v go >/dev/null 2>&1 || { echo "MISSING TOOL: go ($*)" >&2; exit 1; }; }

step "Go: build, vet, standard library only (go/)"
if have_go "no Go build or vet"; then
  test ! -e go/go.sum
  ! grep -q '^require' go/go.mod
  (cd go && go build ./... && go vet ./...)
fi
step "Go: tests with the race detector, benchmarks once"
if have_go "no Go tests"; then
  if command -v cc >/dev/null 2>&1; then
    (cd go && CGO_ENABLED=1 go test -race -count=1 ./... && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
  else
    echo "MISSING TOOL: cc (Go race detector and cgo package)" >&2; exit 1
  fi
fi
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
if have_go "no Go cross builds"; then
  for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
    goos=$(dirname "$pair"); goarch=$(basename "$pair")
    (cd go && CGO_ENABLED=0 GOOS="$goos" GOARCH="$goarch" go build ./...)
  done
  (cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
fi

step "Ada: required tools (gnat, gprbuild, gnatformat, gnatcheck, gnatprove, AUnit)"
for tool in gnat gprbuild gnatformat gnatcheck gnatprove; do
  command -v "$tool" >/dev/null 2>&1 || { echo "ERROR: $tool is required for the Ada steps and is not installed" >&2; exit 1; }
done
gprls -P ada/tests/ricemath_spectral_core_tests.gpr >/dev/null 2>&1 || { echo "ERROR: AUnit is required for the Ada steps and is not installed" >&2; exit 1; }
export RICEMATH_ADA_OBJ="$PWD/target/ada"
export GPR_PROJECT_PATH="${GPR_PROJECT_PATH:+$GPR_PROJECT_PATH:}/usr/share/gpr"
step "Ada: every public Rust function has a section or a reason"
python3 -I tools/check_ada_coverage.py
step "Ada: build with warnings as errors"
gprbuild -q -P ada/ricemath_spectral_core.gpr
step "Ada: gnatformat --check"
(cd ada && gnatformat --check -P ricemath_spectral_core.gpr && gnatformat --check -P tests/ricemath_spectral_core_tests.gpr)
step "Ada: gnatprove level 2 (silver) on the SPARK units"
(cd ada && gnatprove -P ricemath_spectral_core.gpr --level=2 -j2 --warnings=error)
step "Ada: AUnit tests for Float and Long_Float"
gprbuild -q -P ada/tests/ricemath_spectral_core_tests.gpr
"$RICEMATH_ADA_OBJ/test_runner" | tee "$RICEMATH_ADA_OBJ/test.out"
grep -q 'Failed Assertions: 0' "$RICEMATH_ADA_OBJ/test.out"
grep -q 'Unexpected Errors: 0' "$RICEMATH_ADA_OBJ/test.out"
step "Fortran binding: gfortran and fpm, fixtures and C results"
if ! command -v gfortran >/dev/null 2>&1 || ! command -v fpm >/dev/null 2>&1; then
  echo "ERROR: gfortran and fpm are required (in \$HOME/.local/rlang/bin or on PATH)"
  exit 1
fi
cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
bash fortran/test.sh

PATH="$PATH:$HOME/perl5/bin"; export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
perl_files=$(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name 'Makefile.PL' \) | sort)
perl_need() {
  command -v "$1" >/dev/null 2>&1 || { echo "FAILED: $1 is not installed" >&2; exit 1; }
}
step "Perl: perl -c and podchecker (perl/)"
perl_need perl; perl_need podchecker
for f in $perl_files; do perl -Iperl/lib -c "$f"; done
for f in $(find perl -type f -name '*.pm' | sort); do
  pc_out=$(podchecker -warnings -warnings "$f" 2>&1) || { echo "$pc_out" >&2; exit 1; }
  if printf '%s\n' "$pc_out" | grep -Eq '^\*\*\* (ERROR|WARNING)'; then echo "$pc_out" >&2; exit 1; fi
done
step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
perl_need perlcritic
# shellcheck disable=SC2086
perlcritic --profile perl/.perlcriticrc $perl_files
# shellcheck disable=SC2086
if grep -nE '##[[:space:]]*no[[:space:]]+critic' $perl_files | grep -vE '## no critic \([A-Za-z:]+\) -- .+'; then
  echo "a ## no critic line needs a named policy and a reason after ' -- '" >&2; exit 1
fi
step "Perl: perltidy -st shows no change"
perl_need perltidy
for f in $perl_files; do perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -; done
step "Perl: tests under prove"
perl_need prove
perl -MFFI::Platypus=2.00 -e1 2>/dev/null || { echo "FAILED: FFI::Platypus 2.00 is not installed" >&2; exit 1; }
perl -MTest2::V0 -e1 2>/dev/null || { echo "FAILED: Test2::V0 is not installed" >&2; exit 1; }
cargo build --offline --locked $J --release -p ricemath-spectral-core-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-spectral-core-wasm --example fixture_results > target/perl/fixture_results.tsv
RICEMATH_SPECTRAL_CORE_LIB="$PWD/target/release/libricemath_spectral_core_capi.so" RICEMATH_SPECTRAL_CORE_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t

# XLL steps (excel-xll/). The tools are required: a missing tool fails the step and names the tool.
XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
need() { command -v "$1" >/dev/null 2>&1 || { echo "ERROR: $1 is required for the XLL steps and is not installed"; exit 1; }; }
need_target() { rustup target list --installed 2>/dev/null | grep -qx "$1" || { echo "ERROR: rust target $1 is required for the XLL steps and is not installed"; exit 1; }; }
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -Werror -Icapi/include -Iexcel-xll/src"
XLL_LIB="target/$XLL_TARGET/release/libricemath_spectral_core_capi.a"
step "XLL: capi static library (windows-gnu)"
need "$XLL_CC"; need_target "$XLL_TARGET"
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-spectral-core-capi
step "XLL: cross build with -Werror"
mkdir -p target/xll
XLL_NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-spectral-core-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p' | tail -n 1)
[ -n "$XLL_NATIVE" ] || XLL_NATIVE="-lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt -ldbghelp -lsynchronization"
# shellcheck disable=SC2086
$XLL_CC $XLL_FLAGS -shared -static-libgcc excel-xll/src/xll.c "$XLL_LIB" $XLL_NATIVE -o target/xll/ricemath_spectralcore.xll
# shellcheck disable=SC2086
$XLL_CC $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c "$XLL_LIB" $XLL_NATIVE -o target/xll/harness.exe
step "XLL: clang-tidy and cppcheck"
need clang-tidy; need cppcheck
XLL_SYS=""
for d in $(echo | $XLL_CC -E -Wp,-v -x c - 2>&1 >/dev/null | sed -n 's/^ \(\/.*\)$/\1/p' | grep -v /gcc/); do XLL_SYS="$XLL_SYS -isystem $d"; done
# shellcheck disable=SC2086
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- -std=c11 --target=x86_64-w64-mingw32 $XLL_SYS -Icapi/include -Iexcel-xll/src
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
step "XLL: UDF harness under wine"
need wine
cargo run --offline --locked $J --quiet -p ricemath-spectral-core-wasm --example fixture_results > target/xll/fixture_results.tsv
mkdir -p target/xll/run target/xll/tmp
chmod 700 target/xll/run
XDG_RUNTIME_DIR="$PWD/target/xll/run" TMPDIR="$PWD/target/xll/tmp" WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" \
  wine target/xll/harness.exe target/xll/ricemath_spectralcore.xll target/xll/fixture_results.tsv tests/fixtures

# MATLAB/Octave steps (matlab/). A missing tool stops the gate.
step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
if grep -rnE 'mh:ignore_style *$|mh:ignore_style *--? *$|pragma Justify\( *[a-z_]+ *, *"[a-z_]+" *\) *;' matlab --include='*.m' --include='*.cfg' 2>/dev/null; then
  echo "FAILED: a lint exception in matlab/ has no reason" >&2; exit 1
fi
for t in mh_style mh_lint mh_metric; do
  if have "$t"; then
    if [ "$t" = mh_metric ]; then "$t" --ci matlab; else "$t" matlab; fi
  fi
done
step "MATLAB: MEX gateway C lint"
if have mkoctfile; then
  M_INC="-Icapi/include -Imatlab/src -Imatlab/generated -isystem $(mkoctfile -p OCTINCLUDEDIR)"
  M_W="-Wall -Wextra -Wpedantic -Werror"
  # shellcheck disable=SC2086
  gcc -std=c99 $M_W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $M_INC -c matlab/src/mex_core.c -o /dev/null
  # shellcheck disable=SC2086
  if have clang-tidy; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $M_INC; fi
  # shellcheck disable=SC2086
  if have cppcheck; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c; fi
fi
step "MATLAB: mkoctfile --mex build and Octave tests"
if have octave && have mkoctfile; then
  M_START=$SECONDS
  cargo build --offline --locked $J --release -p ricemath-spectral-core-capi
  mkdir -p target/matlab
  CFLAGS="-std=c99 -O2 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_spectral_core_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_spectralcore_mex.mex
  cargo run --offline --locked $J --quiet -p ricemath-spectral-core-wasm --example fixture_results > target/matlab/fixture_results.tsv
  RICEMATH_SPECTRAL_CORE_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
  echo "MATLAB steps: $((SECONDS - M_START)) s"
fi

step "PyO3 binding: build the package and run its surface and fixture replays (no publish)"
if have python3; then
  cargo test --offline --locked $J --manifest-path python/pyo3/Cargo.toml
fi

step "User pages: mark, language line, footer, release notes"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

step "Languages: each language folder has each function of the C header"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py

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
printf '\nGATE GREEN\n'
