#!/usr/bin/env bash
# Kotlin package: compile the Java classes and the Kotlin layer, run the tests and the example of the page.
set -euo pipefail
cd "$(dirname "$0")/.."
command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
command -v javac >/dev/null 2>&1 || { echo "ERROR: Kotlin: javac is not installed"; exit 1; }
command -v java >/dev/null 2>&1 || { echo "ERROR: Kotlin: java is not installed"; exit 1; }
KOTLINC_REAL="$(readlink -f "$(command -v kotlinc)")"
STDLIB="$(dirname "$KOTLINC_REAL")/../lib/kotlin-stdlib.jar"
[ -f "$STDLIB" ] || { echo "ERROR: Kotlin: kotlin-stdlib.jar is not in ../lib beside $KOTLINC_REAL"; exit 1; }
cargo build --release --offline --locked -p ricemath-spectral-core-capi
LIB="$PWD/target/release/libricemath_spectral_core_capi.so"
[ -f "$LIB" ] || { echo "ERROR: Kotlin: $LIB was not built"; exit 1; }
OUT=target/kotlin
rm -rf "$OUT"
mkdir -p "$OUT/java" "$OUT/classes" "$OUT/test" "$OUT/example"
# The replay data is the fixture file of the repository, the same file that the Java step reads.
[ -f tests/fixtures/values.tsv ] || { echo "ERROR: Kotlin: tests/fixtures/values.tsv is missing"; exit 1; }
javac --release 22 -d "$OUT/java" $(find java/src/main/java -name '*.java' | sort)
kotlinc -Werror -jvm-target 22 -cp "$OUT/java" -d "$OUT/classes" kotlin/src/main/kotlin
kotlinc -Werror -jvm-target 22 -cp "$OUT/java:$OUT/classes" -d "$OUT/test" kotlin/src/test/kotlin
CP="$OUT/test:$OUT/classes:$OUT/java:$STDLIB"
RUN=(java --enable-native-access=ALL-UNNAMED "-Dricemath.spectral-core.lib=$LIB" -cp "$CP")
for t in coverage replay errors page; do
  "${RUN[@]}" TestMainKt "$t" .
done
# The example and its output come from the page.
python3 -I - "$OUT/example" <<'PY'
import pathlib
import re
import sys
text = pathlib.Path("kotlin/README.md").read_text()
sec = text.split("\n## Example", 1)[1].split("\n## ", 1)[0]
code = re.search(r"```kotlin\n(.*?)```", sec, re.S)
out = re.search(r"```text\n(.*?)```", sec, re.S)
assert code and out, "kotlin/README.md: the Example section needs a kotlin block and a text block"
pathlib.Path(sys.argv[1], "Example.kt").write_text(code.group(1))
pathlib.Path(sys.argv[1], "expected.txt").write_text(out.group(1))
PY
kotlinc -Werror -jvm-target 22 -cp "$OUT/java:$OUT/classes" -d "$OUT/example/classes" "$OUT/example/Example.kt"
java --enable-native-access=ALL-UNNAMED "-Dricemath.spectral-core.lib=$LIB" -cp "$CP:$OUT/example/classes" ExampleKt > "$OUT/example/actual.txt"
diff "$OUT/example/expected.txt" "$OUT/example/actual.txt" || { echo "ERROR: Kotlin: the example output differs from the page"; exit 1; }
echo "Kotlin package: tests and example ok"
