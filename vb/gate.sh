#!/usr/bin/env bash
# The Visual Basic package: build the tests and the example over the C# assembly, run both with the built C library.
set -euo pipefail
cd "${BASH_SOURCE[0]%/*}/.."

command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }

cargo build --release --offline --locked -p ricemath-spectral-core-capi
LIB="$PWD/target/release/libricemath_spectral_core_capi.so"
[ -f "$LIB" ] || LIB="$PWD/target/release/libricemath_spectral_core_capi.dylib"
[ -f "$LIB" ] || { echo "ERROR: Visual Basic: the C library was not built" >&2; exit 1; }

# The replay data is tests/fixtures/values.tsv, the file that the C# step reads. No command writes it.
FIXTURES="$PWD/tests/fixtures/values.tsv"
[ -f "$FIXTURES" ] || { echo "ERROR: Visual Basic: $FIXTURES is missing" >&2; exit 1; }

mkdir -p target/vb/nosrc
for p in vb/tests/RiceMath.SpectralCore.Vb.Tests.vbproj vb/example/Example.vbproj; do
  dotnet build "$p" -c Release --nologo -v q -warnaserror "-p:RestoreSources=$PWD/target/vb/nosrc"
done

export RICEMATH_SPECTRAL_CORE_LIB="$LIB"
dotnet run --no-build -c Release --project vb/tests/RiceMath.SpectralCore.Vb.Tests.vbproj -- "$FIXTURES" vb/README.md

# The example and its output come from the page.
python3 -I - target/vb/page <<'PY'
import pathlib
import re
import sys
text = pathlib.Path("vb/README.md").read_text()
sec = text.split("\n## Example", 1)[1].split("\n## ", 1)[0]
code = re.search(r"```vb\n(.*?)```", sec, re.S)
out = re.search(r"```text\n(.*?)```", sec, re.S)
assert code and out, "vb/README.md: the Example section needs a vb block and a text block"
d = pathlib.Path(sys.argv[1])
d.mkdir(parents=True, exist_ok=True)
(d / "page.vb").write_text(code.group(1))
(d / "expected.txt").write_text(out.group(1))
PY
cmp -s target/vb/page/page.vb vb/example/Program.vb || { echo "ERROR: Visual Basic: vb/example/Program.vb differs from the example of the page" >&2; exit 1; }
dotnet run --no-build -c Release --project vb/example/Example.vbproj > target/vb/page/actual.txt
diff target/vb/page/expected.txt target/vb/page/actual.txt || { echo "ERROR: Visual Basic: the example output differs from the page" >&2; exit 1; }
echo "Visual Basic package: tests and example ok"
