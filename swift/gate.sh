#!/usr/bin/env bash
# Gate of the Swift package: builds the C library, runs the XCTest tests with warnings as errors,
# then runs the example and compares its output with the page. Only a missing swift gives SKIPPED.
set -euo pipefail
cd "$(dirname "$0")/.."
command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }

cargo build --release --offline --locked -p ricemath-spectral-core-capi
LIBDIR="$PWD/target/release"
[ -f "$LIBDIR/libricemath_spectral_core_capi.so" ] || { echo "STOP: $LIBDIR/libricemath_spectral_core_capi.so is missing" >&2; exit 1; }
SCRATCH="$PWD/target/swift"
mkdir -p "$SCRATCH"

# The Float functions are made from the Double functions; the made file must be current.
cp swift/Sources/RiceMathSpectralCore/CoreFloat.swift "$SCRATCH/CoreFloat.before"
bash swift/make_float.sh
cmp -s swift/Sources/RiceMathSpectralCore/CoreFloat.swift "$SCRATCH/CoreFloat.before" || {
  echo "STOP: CoreFloat.swift was not current; it is made again, commit it" >&2; exit 1; }

# The replay data is tests/fixtures/values.tsv, the file that the Java replay reads. It is in the repository.
[ -f tests/fixtures/values.tsv ] || { echo "STOP: tests/fixtures/values.tsv is missing" >&2; exit 1; }

FLAGS=(-Xswiftc -warnings-as-errors -Xlinker -L -Xlinker "$LIBDIR" -Xlinker -rpath -Xlinker "$LIBDIR")
LOG="$SCRATCH/test.log"
swift test --package-path swift --scratch-path "$SCRATCH" "${FLAGS[@]}" 2>&1 | tee "$LOG"
if grep -Eiq '(^|[^a-z])(skipped|warning:)' "$LOG"; then
  echo "STOP: the Swift test log has a skipped test or a warning" >&2; exit 1
fi
N=$(grep -E 'Executed [0-9]+ tests?' "$LOG" | tail -1 | sed -E 's/.*Executed ([0-9]+) tests?.*/\1/')
if [ -z "${N:-}" ] || [ "$N" -lt 1 ]; then echo "STOP: no XCTest test was executed" >&2; exit 1; fi
echo "Swift: $N XCTest tests executed"

# The example and its output are on the page: the program must be the example, and print the output.
swift build --package-path swift --scratch-path "$SCRATCH" "${FLAGS[@]}" --product RiceMathSpectralCoreExample
BIN="$(swift build --package-path swift --scratch-path "$SCRATCH" --show-bin-path)/RiceMathSpectralCoreExample"
python3 -I - "$SCRATCH" <<'PY'
import pathlib
import re
import sys

out = pathlib.Path(sys.argv[1])
page = pathlib.Path("swift/README.md").read_text(encoding="utf-8")
part = page.split("\n## Example\n", 1)[1].split("\n## ", 1)[0]
code = re.search(r"```swift\n(.*?)```", part, re.S)
text = re.search(r"Output:\n\n```text\n(.*?)```", part, re.S)
assert code and text, "swift/README.md: the example or its output is missing"
main = pathlib.Path("swift/Sources/RiceMathSpectralCoreExample/main.swift").read_text(encoding="utf-8")
assert code.group(1) == main, "the example on the page is not swift/Sources/RiceMathSpectralCoreExample/main.swift"
(out / "page-output.txt").write_text(text.group(1), encoding="utf-8")
PY
"$BIN" > "$SCRATCH/example-output.txt"
diff "$SCRATCH/page-output.txt" "$SCRATCH/example-output.txt" || { echo "STOP: the example output differs from the page" >&2; exit 1; }
echo "Swift: the example ran and its output is the output of the page"
